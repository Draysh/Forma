//! Native output adapter. The editor owns the mixed samples and source position.
use cpal::{
    traits::{DeviceTrait, HostTrait, StreamTrait},
    FromSample, SampleFormat, SizedSample, Stream, StreamConfig,
};
use forma_studio::reel::{Reel, RATE};
use std::sync::{Arc, Mutex};

struct Buffer {
    pcm: Arc<Vec<f32>>,
    at: f64,
    repeat: bool,
}
impl Buffer {
    fn render<T: SizedSample + FromSample<f32>>(
        &mut self,
        out: &mut [T],
        channels: usize,
        rate: u32,
    ) {
        let size = self.pcm.len();
        let stride = RATE as f64 / rate as f64;
        for frame in out.chunks_exact_mut(channels) {
            if self.at >= size as f64 && self.repeat {
                self.at %= size as f64
            }
            let i = self.at as usize;
            let a = self.pcm.get(i).copied().unwrap_or(0.);
            let b = self.pcm.get(i + 1).copied().unwrap_or(a);
            let value = a + (b - a) * self.at.fract() as f32;
            for channel in frame {
                *channel = T::from_sample(value)
            }
            self.at += stride
        }
    }
}
type Shared = Arc<Mutex<Buffer>>;
fn stream<T: SizedSample + FromSample<f32>>(
    device: &cpal::Device,
    config: StreamConfig,
    data: Shared,
) -> Option<Stream> {
    let channels = config.channels as usize;
    let rate = config.sample_rate;
    let stream = device
        .build_output_stream(
            config,
            move |dst: &mut [T], _| {
                if let Ok(mut b) = data.try_lock() {
                    b.render(dst, channels, rate)
                } else {
                    dst.fill(T::from_sample(0.))
                }
            },
            |err| eprintln!("Audio output error {err}"),
            None,
        )
        .ok()?;
    stream.play().ok()?;
    Some(stream)
}
fn connect(data: Shared) -> Option<Stream> {
    let device = cpal::default_host().default_output_device()?;
    let config = device.default_output_config().ok()?;
    match config.sample_format() {
        SampleFormat::F32 => stream::<f32>(&device, config.config(), data),
        SampleFormat::I16 => stream::<i16>(&device, config.config(), data),
        SampleFormat::U16 => stream::<u16>(&device, config.config(), data),
        _ => None,
    }
}
#[derive(Default)]
pub struct Output {
    revision: u32,
    active: Option<(Stream, Shared)>,
}
impl Output {
    pub fn sync(&mut self, editor: &mut Reel) {
        if !editor.visible || !editor.transport.playing {
            self.active = None;
            return;
        }
        if self.revision == editor.revision {
            return;
        }
        self.revision = editor.revision;
        let next = Buffer {
            pcm: editor.pcm(),
            at: editor.position() as f64,
            repeat: editor.transport.looping,
        };
        if let Some((_, shared)) = &self.active {
            if let Ok(mut lock) = shared.lock() {
                *lock = next
            }
            return;
        }
        let shared = Arc::new(Mutex::new(next));
        if let Some(s) = connect(shared.clone()) {
            self.active = Some((s, shared))
        } else {
            editor.notify("Audio output unavailable")
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stereo_resample_and_loop() {
        let mut b = Buffer {
            pcm: Arc::new(vec![0., 0.4, -0.2]),
            at: 0.,
            repeat: true,
        };
        let mut out = [0f32; 16];
        b.render(&mut out, 2, 48000);
        for (frame, v) in out.chunks(2).zip([0., 0.2, 0.4, 0.1, -0.2, -0.2, 0., 0.2]) {
            assert!((frame[0] - v).abs() < 0.0001);
            assert_eq!(frame[0], frame[1])
        }
    }
}
