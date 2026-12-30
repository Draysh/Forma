//! A thread tensioned between fixed ends. The light crosses it, drawing the
//! two folds apart and exposing the host's waveform underneath.
use super::*;

fn smooth(u: f32) -> f32 {
    let v = u.clamp(0., 1.);
    v * v * (3. - 2. * v)
}

impl Canvas<'_> {
    /// Pass None before starting, Some(0..1) while loading and Some(1.) at
    /// completion. Supply the actual normalized samples by the last fifth
    /// of the transition. The caller owns status text and measured progress.
    pub fn moonrise_wave_preview(
        &mut self,
        r: Rect,
        samples: &[f32],
        progress: Option<f32>,
        reduced: bool,
        t: Theme,
    ) {
        if r.w < 1. || r.h < 2. {
            return;
        }
        let f = progress.unwrap_or_default().clamp(0., 1.);
        let reveal = if reduced {
            f.floor()
        } else {
            smooth((f - 0.8) * 5.)
        };
        if reveal > 0. && !samples.is_empty() {
            self.waveform(r, samples, 1., t);
        }
        if f == 1. {
            return;
        }
        let running = progress.is_some();
        let time = if reduced { 0. } else { f };
        let pull = if running {
            1. - smooth((time - 0.64) / 0.18)
        } else {
            0.
        };
        let head = if running && !reduced {
            (0.8 * time + 0.63 * time.powi(3)).min(1.)
        } else {
            0.5
        };
        let contrast = if running { 1. } else { 0.45 };
        let accent = mix(t.paper, t.accent, contrast);
        let width = self.pixels.width() as usize;
        let height = self.pixels.height() as usize;
        let scale = self.scale;
        let px = self.pixels.data_mut();
        let bottom = ((r.bottom() * scale).floor() as usize).min(height);
        let right = ((r.right() * scale).floor() as usize).min(width);
        let top = (r.y * scale).ceil() as usize;
        let half = r.h * 0.5;
        let soft = 0.6 / scale;

        for x in (r.x * scale).ceil() as usize..right {
            let u = ((x as f32 + 0.5) / scale - r.x) / r.w;
            let envelope = 4. * u * (1. - u);
            let open = smooth((1.45 * reveal - u) / 0.45);
            if open == 1. {
                continue;
            }
            let beat = TAU * (1.24 * u - 2.25 * time);
            let bend = beat.sin() + 0.32 * (1.72 * beat + 17. * time).sin();
            let axis = r.cy()
                + envelope * half * (0.46 * pull * bend + 0.09 * (TAU * u).sin() * (1. - pull));
            let glint = 1. / (1. + ((u - head) * r.w / 13.).powi(2));
            let edge = mix(accent, t.ink, glint * 0.93);
            let shoulder = 2. + half * (0.22 + 0.14 * beat.cos()) * envelope;
            let lift = half * open * 1.2;
            for y in top..bottom {
                let offset = (y as f32 + 0.5) / scale - axis;
                let d = offset.abs() - lift;
                if d < -soft {
                    continue;
                }
                let spread = if offset < 0. {
                    shoulder
                } else {
                    half * 0.5 + 2. - shoulder * 0.4
                };
                let fold = (1. - d / spread).clamp(0., 1.);
                let sheen = fold * fold * (0.43 + 0.35 * glint);
                let mut color = mix(t.paper, accent, sheen);
                let weight = 0.61 + 0.28 * glint + 0.24 * envelope * beat.cos();
                color = mix(color, edge, smooth((weight + soft - d) / (2. * soft)));
                let alpha = smooth((d + soft) / (2. * soft)).max(1. - smooth(open * 4.));
                let at = (x + y * width) * 4;
                let dst = &mut px[at..at + 4];
                let [_, red, green, blue] = color.to_be_bytes();
                for (value, src) in dst.iter_mut().zip([red, green, blue, 255]) {
                    *value = (*value as f32 * (1. - alpha) + src as f32 * alpha).round() as u8;
                }
            }
        }
    }
}

#[test]
fn reduced_thread_holds_still_then_resolves_to_the_same_waveform() {
    let fonts = crate::Fonts::default();
    let r = rect(2., 2., 165., 36.);
    let samples = [0.2, 0.35, 0.8, 0.5, 0.21, 0.18];
    for t in [Theme::default(), Theme::new(true, 0x5640c0)] {
        let render = |progress, reduced| {
            let mut pixels = crate::Surface::new(220, 60).unwrap();
            let mut canvas = Canvas {
                pixels: &mut pixels,
                scale: 1.25,
                fonts: &fonts,
            };
            canvas.moonrise_wave_preview(r, &samples, progress, reduced, t);
            pixels
        };
        let held = render(Some(0.), true);
        assert!(held.data() != render(None, true).data());
        assert!(held.data() == render(Some(0.95), true).data());
        let running = render(Some(0.45), false);
        assert!(running.data() != render(Some(0.65), false).data());
        let mut expected = crate::Surface::new(220, 60).unwrap();
        Canvas {
            pixels: &mut expected,
            scale: 1.25,
            fonts: &fonts,
        }
        .waveform(r, &samples, 1., t);
        for reduced in [false, true] {
            assert!(render(Some(1.), reduced).data() == expected.data());
        }
    }
}
