//! CPU input-to-surface timing. Run the release build on a quiet machine.
//! No window, OS event dispatch or compositor is involved.
use forma_studio::{id::KEY, Studio};
use std::time::Instant;

const DT: f32 = 1. / 60.;
const WARM: usize = 24;
const SAMPLES: usize = 180;

fn benchmark(library: bool, liquid: bool, width: u32, scale: u32) {
    let mut scene = Studio::default();
    if liquid {
        scene.set_liquid(true);
    }
    let (page, first, count) = if library {
        scene.show_library(0);
        ("Selection", 1000, 3)
    } else {
        scene.show_keyboard(true);
        ("Keyboard", KEY, 4)
    };
    scene.resize(width as f32, scale as f32);
    scene.render(2.);
    let mut samples = Vec::with_capacity(SAMPLES);
    // Keep an identical active workload on both materials. Move, press, glide
    // inside the hit area, release, then advance to the next control.
    for i in 0..WARM + SAMPLES {
        let target = first + ((i / 12) % count) as u32;
        let b = scene.ui.hit(target).expect("missing profile control").rect;
        let phase = match i % 12 {
            2 => 1,
            8 => 2,
            _ => 0,
        };
        let x = b.cx() + b.w * ((i % 12) as f32 - 5.5) / 22.;
        let start = Instant::now();
        scene.pointer(phase, x, b.cy());
        scene.render(DT);
        let elapsed = start.elapsed().as_secs_f64() * 1000.;
        assert_eq!(scene.ui.hover, Some(target));
        if i >= WARM {
            samples.push(elapsed);
        }
    }
    scene.pointer(0, -1., -1.);
    let rest = (1..=240)
        .find(|_| !scene.render(DT) && scene.timeout() == 0.)
        .expect("still animating after four seconds");
    assert!(!scene.render(DT), "unexpected frame after rest");
    samples.sort_unstable_by(f64::total_cmp);
    let p = |pct: usize| samples[(SAMPLES * pct).div_ceil(100) - 1];
    let material = if liquid { "Liquid" } else { "Solid" };
    let frame = &scene.image;
    println!("| {page} | {material} | {width} @ {scale}× | {} × {} | {:.2} | {:.2} | {:.2} | {:.2} | {} |",frame.width(),frame.height(),2.*frame.data().len() as f64/1048576.,p(50),p(95),p(99),rest);
}
fn main() {
    println!("| Screen | Finish | Width and scale | Bitmap px | Pair MiB | p50 ms | p95 ms | p99 ms | Rest frames |");
    println!("| --- | --- | --- | --- | ---: | ---: | ---: | ---: | ---: |");
    for library in [false, true] {
        for width in [390, 1280] {
            for scale in [1, 2] {
                for liquid in [false, true] {
                    benchmark(library, liquid, width, scale);
                }
            }
        }
    }
}
