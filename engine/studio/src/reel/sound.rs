//! Synthetic, non-musical environmental sounds, generated only for the open clip.
use super::{Edit, FRAMES, TRACKS};
use forma_engine::media::{mix_pcm, peaks};
use std::sync::Arc;
pub const RATE: u32 = 24000;
pub const BLOCK: usize = RATE as usize / super::FPS as usize;
pub const NAMES: [&str; TRACKS] = [
    "Surf", "Wind", "Gulls", "Rain", "Rigging", "Deck", "Foam", "Harbor",
];
pub struct Sound {
    sources: Vec<Vec<f32>>,
    pub envelopes: Vec<Vec<f32>>,
    mix: Option<Arc<Vec<f32>>>,
}
impl Sound {
    pub fn new(seed: u32) -> Self {
        let mut state = seed.wrapping_mul(37).wrapping_add(77);
        let mut random = || {
            state = state.wrapping_mul(1664525).wrapping_add(1013904223);
            ((state >> 8) as f32 / 8388608.) - 1.
        };
        let mut sources = vec![vec![0.; FRAMES as usize * BLOCK]; TRACKS];
        let (mut surf, mut breeze, mut thump, mut drip, mut bird, mut rope) =
            (0., 0., 0., 0., 0f32, 0f32);
        for i in 0..sources[0].len() {
            let t = i as f32 / RATE as f32 + (seed % 71) as f32 * 0.137;
            let phase = |period: f32| (t / period).fract();
            let gust = |speed: f32| 0.5 + 0.5 * (t * speed).sin();
            let wave = (0.06 + gust(1.59) * 0.84 + gust(4.7) * 0.1).powi(2);
            let white = random();
            surf += 0.18 * (white - surf);
            breeze += 0.018 * (random() - breeze);
            thump += 0.04 * (white - thump);
            drip *= 0.93;
            if random() > 0.998 {
                drip = random()
            }
            bird += (0.29 + 0.101 * gust(10.2) + 0.04 * gust(31.3)) % std::f32::consts::TAU;
            rope += 0.062 + 0.02 * gust(52.);
            if bird > std::f32::consts::TAU {
                bird -= std::f32::consts::TAU
            }
            if rope > std::f32::consts::TAU {
                rope -= std::f32::consts::TAU
            }
            let chirp = |d: f32| (1. - d.abs()).max(0.).powi(2);
            let fade = (i.min(sources[0].len() - 1 - i) as f32 / 256.).min(1.);
            let s = [
                (surf * 0.34 + white * 0.037) * wave,
                breeze * 0.72 * (0.14 + gust(2.35) * 0.54 + gust(6.7) * 0.32),
                bird.sin()
                    * 0.04
                    * (chirp((phase(4.5) - 0.25) * 15.) + chirp((phase(4.5) - 0.37) * 18.)),
                (drip * 0.19 + random() * 0.014) * gust(1.39),
                rope.sin() * 0.024 * chirp((phase(3.1) - 0.4) * 7.),
                thump * 0.52 * (-phase(1.63) * 32.).exp(),
                (white - surf) * wave * gust(5.) * 0.025,
                thump * 0.28 * gust(0.8),
            ];
            for (dst, sample) in sources.iter_mut().zip(s) {
                dst[i] = sample * fade
            }
        }
        let envelopes = sources
            .iter()
            .map(|s| {
                let mut env = peaks(s, BLOCK / 5);
                let peak = env.iter().copied().fold(0.001, f32::max);
                for x in &mut env {
                    *x /= peak
                }
                env
            })
            .collect();
        Self {
            sources,
            envelopes,
            mix: None,
        }
    }
    pub fn peak(&self, edit: &Edit, frame: u32) -> f32 {
        let mut block = [0.; BLOCK];
        forma_engine::media::mix_block(&mut block, frame, BLOCK, &edit.tracks, &self.sources);
        block.iter().fold(0f32, |peak, v| peak.max(v.abs()))
    }
    pub fn invalidate(&mut self) {
        self.mix = None
    }
    pub fn pcm(&mut self, edit: &Edit) -> Arc<Vec<f32>> {
        self.mix
            .get_or_insert_with(|| Arc::new(mix_pcm(&edit.seq, BLOCK, &edit.tracks, &self.sources)))
            .clone()
    }
}
pub fn wav(samples: &[f32], bits: u16, target_db: Option<f32>) -> Option<Vec<u8>> {
    let scale = if let Some(db) = target_db {
        let peak = samples.iter().fold(0_f32, |peak, v| peak.max(v.abs()));
        if peak == 0. {
            return None;
        }
        10_f32.powf(db / 20.) / peak
    } else {
        1.
    };
    let stride = bits / 8;
    let bytes = samples.len() as u32 * u32::from(stride);
    let mut out = b"RIFF".to_vec();
    out.extend((36 + bytes).to_le_bytes());
    out.extend(b"WAVEfmt \x10\0\0\0\x01\0\x01\0");
    out.extend(RATE.to_le_bytes());
    out.extend((RATE * u32::from(stride)).to_le_bytes());
    out.extend(stride.to_le_bytes());
    out.extend(bits.to_le_bytes());
    out.extend(b"data");
    out.extend(bytes.to_le_bytes());
    let max = ((1u32 << (bits - 1)) - 1) as f32;
    for &s in samples {
        let sample = ((s * scale).clamp(-1., 1.) * max).round() as i32;
        out.extend_from_slice(&sample.to_le_bytes()[..stride as usize])
    }
    Some(out)
}
