//! Isolated workloads. Each process includes Studio's base data, images and caches.
//! Add --couture to exercise Moonrise on the same scenes.
use forma_engine::Action::Activate;
use forma_studio::{id, postcards, reel, system, Studio};
use std::time::Instant;

fn memory(key: &str) -> String {
    std::fs::read_to_string("/proc/self/status")
        .ok()
        .and_then(|s| {
            s.lines()
                .find(|line| line.starts_with(key))?
                .split_whitespace()
                .nth(1)?
                .parse::<f64>()
                .ok()
        })
        .map_or_else(|| "n/a".into(), |kb| format!("{:.1}", kb / 1024.))
}
fn main() {
    let mut args: Vec<_> = std::env::args().skip(1).collect();
    let couture = args.iter().any(|arg| arg == "--couture");
    args.retain(|arg| arg != "--couture");
    let skin = if couture { "Couture" } else { "Liquid" };
    if args.is_empty() {
        println!("| {skin} | Width @ scale | p50 ms | p95 ms | p99 ms | Glass MiB | RSS MiB | Peak MiB | Rest frames |");
        println!("| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |");
        for name in ["Keyboard", "Selection", "Postcards", "System", "Reel"] {
            for (width, scale) in [("390", "2"), ("1280", "1"), ("1280", "2")] {
                assert!(std::process::Command::new(std::env::current_exe().unwrap())
                    .args([name, width, scale])
                    .args(couture.then_some("--couture"))
                    .status()
                    .unwrap()
                    .success());
            }
        }
        return;
    }
    let mut s = Studio::default();
    if couture {
        s.ui.set_couture(true);
        s.set_glass(false);
    } else {
        s.set_liquid(true);
    }
    let name = args[0].as_str();
    let w = args[1].parse::<f32>().unwrap();
    let scale = args[2].parse::<f32>().unwrap();
    let target = match name {
        "Keyboard" => {
            s.show_keyboard(true);
            id::KEY
        }
        "Selection" => {
            s.show_library(0);
            1000
        }
        "System" => {
            s.show_system();
            system::TUNE
        }
        "Postcards" => {
            s.show_postcards();
            postcards::POSITION
        }
        "Reel" => {
            s.show_reel();
            reel::SEEK
        }
        _ => panic!("unknown scene"),
    };
    s.resize_viewport(w, if w < 500. { 844. } else { 800. }, scale);
    s.render(3.);
    assert_eq!(s.ui.couture(), couture);
    let dt = 1. / 60.;
    let playback = name == "Reel";
    if playback {
        s.apply(Activate(reel::PLAY));
        assert!(!s.reel.pcm().is_empty());
    }
    let mut times = Vec::new();
    for i in 0..204 {
        let r = s.ui.hit(target).expect("profile target").rect;
        let x = r.cx() + r.w * 0.39 * (i as f32 * 0.08).sin();
        let phase = match i % 12 {
            1 => 1,
            9 => 2,
            _ => 0,
        };
        let now = Instant::now();
        if !playback {
            s.pointer(phase, x, r.cy());
        }
        s.render(dt);
        if i >= 24 {
            times.push(now.elapsed().as_secs_f64() * 1000.)
        }
    }
    if playback {
        assert!(s.reel.transport.playing);
        s.reel.pause()
    }
    s.pointer(0, -1., -1.);
    let rest = (1..=240)
        .find(|_| !s.render(dt) && s.timeout() == 0.)
        .expect("continuous frames at rest");
    assert!(!s.render(dt));
    times.sort_by(f64::total_cmp);
    let cache = s.cached_material_bytes();
    assert!(cache <= 8 * 1024 * 1024);
    println!(
        "| {name} | {w} @ {scale}× | {:.2} | {:.2} | {:.2} | {:.2} | {} | {} | {rest} |",
        times[89],
        times[170],
        times[178],
        cache as f64 / 1048576.,
        memory("VmRSS:"),
        memory("VmHWM:")
    );
}
