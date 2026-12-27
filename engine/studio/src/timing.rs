//! Optional native probe. Time from synthetic pointer dispatch through the
//! return of softbuffer's present. This cannot measure display scanout.
use forma_studio::Studio;
use std::time::{Duration, Instant};
use winit::{
    event_loop::{ActiveEventLoop, ControlFlow},
    window::Window,
};

#[derive(Default)]
pub struct Timing {
    input: Option<Instant>,
    samples: Vec<u128>,
    settled_frames: u32,
    idle: Option<(Instant, Option<u64>)>,
}
fn ticks() -> Option<u64> {
    let stat = std::fs::read_to_string("/proc/self/stat").ok()?;
    let mut fields = stat.rsplit_once(") ")?.1.split_whitespace().skip(11);
    Some(fields.next()?.parse::<u64>().ok()? + fields.next()?.parse::<u64>().ok()?)
}
impl Timing {
    pub fn presented(
        &mut self,
        s: &mut Studio,
        w: &Window,
        el: &ActiveEventLoop,
        moving: bool,
    ) -> bool {
        if let Some(start) = self.input.take() {
            self.samples.push(start.elapsed().as_micros())
        }
        let n = self.samples.len();
        if n < 200 {
            let b = s.ui.hit(1001).expect("profile the Selection scene").rect;
            let x = b.x + b.w * (0.5 + 0.45 * (n as f32 * 0.16).sin());
            self.input = Some(Instant::now());
            s.pointer(0, x, b.cy());
            w.request_redraw();
            return true;
        }
        if n == 200 && self.settled_frames == 0 {
            let results = &mut self.samples[20..];
            results.sort_unstable();
            let size = w.inner_size();
            println!(
                "{}x{} @ {}x • 180 pointer-to-present samples • p50 {} µs, p95 {} µs, p99 {} µs",
                size.width,
                size.height,
                w.scale_factor(),
                results[89],
                results[170],
                results[178]
            );
            self.settled_frames = 1;
            s.pointer(0, -1., -1.);
            w.request_redraw();
            return true;
        }
        if moving {
            return false;
        }
        self.settled_frames += 1;
        let (start, cpu) = *self.idle.get_or_insert_with(|| (Instant::now(), ticks()));
        let deadline = start + Duration::from_secs(3);
        if Instant::now() >= deadline {
            if let (Some(a), Some(b)) = (cpu, ticks()) {
                println!(
                    "Idle process CPU ticks over {:.2}s: {}",
                    start.elapsed().as_secs_f32(),
                    b - a
                );
            }
            println!("Presentations during idle: {}", self.settled_frames - 2);
            el.exit();
        } else {
            el.set_control_flow(ControlFlow::WaitUntil(deadline));
        }
        true
    }
}
