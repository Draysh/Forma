//! Replay deterministic Cutroom workloads with a 60 Hz simulation step.
//! --soak repeats the full-library traversal in the same player instance.
use forma_engine::Action::Activate;
use forma_studio::{
    reel::{self, cutroom::*},
    Studio,
};
use std::time::Instant;

const DT: f32 = 1. / 60.;
const FIRST: u32 = 21000;
const TABLE: u32 = 802;

fn resident_kib() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    status
        .lines()
        .find(|line| line.starts_with("VmRSS:"))?
        .split_whitespace()
        .nth(1)?
        .parse()
        .ok()
}

fn run(name: &str, player: bool, busy: bool, passes: u32) {
    let mut s = Studio::default();
    s.set_liquid(true);
    if player {
        s.show_player()
    } else {
        s.show_cutroom()
    }
    s.resize_viewport(1280., if player { 840. } else { 800. }, 1.);
    s.render(1.);
    s.apply(Activate(INDEX));
    s.render(1.);
    s.apply(Activate(TABLE));
    if !s.reel.transport.looping {
        s.apply(Activate(reel::LOOP))
    }
    s.apply(Activate(reel::PLAY));
    s.render(DT);
    let r = s.ui.hit(FIRST + 1).unwrap().rect;
    if player {
        assert!(r.x > 960.);
    }
    for pass in 1..=passes {
        let mut times = Vec::with_capacity(900);
        let mut max_rows = 0;
        let mut last = 0;
        let mut peak_cache = 0;
        let mut seen = [false; reel::COUNT as usize];
        let delta = if pass % 2 == 1 { 180. } else { -180. };
        for n in 0..960 {
            let start = Instant::now();
            if player {
                // Step just under a page so the whole 4096-row collection
                // crosses the viewport. Let the spring settle before reversing.
                if (1..825).contains(&n) {
                    s.scroll_layers(r.cx(), r.cy(), delta);
                }
            } else if busy {
                s.scroll_layers(r.cx(), r.cy(), 4.);
                if n % 60 == 0 {
                    s.apply(Activate(ASPECT + (n / 60) % 3))
                }
                if n % 45 == 0 {
                    s.apply(Activate(GUIDES))
                }
                if n % 30 == 0 {
                    s.apply(Activate(CLOCK))
                }
            }
            s.render(DT);
            let ms = start.elapsed().as_secs_f64() * 1000.;
            assert!(s.reel.transport.playing);
            if n >= 60 {
                times.push(ms);
            }
            peak_cache = peak_cache.max(s.cached_material_bytes());
            let mut rows = 0;
            for h in &s.ui.hits {
                if (FIRST..FIRST + reel::COUNT).contains(&h.id) {
                    seen[(h.id - FIRST) as usize] = true;
                    last = last.max(h.id);
                    rows += 1;
                }
            }
            assert!(rows > 0 && rows <= 12);
            max_rows = max_rows.max(rows);
        }
        let visited = seen.iter().filter(|&&b| b).count();
        assert!(!busy || last > FIRST + 100);
        if player {
            assert_eq!(visited, seen.len())
        }
        assert!(peak_cache <= 8 * 1024 * 1024);
        times.sort_by(f64::total_cmp);
        let percentile = |p: usize| times[times.len() * p / 100 - 1];
        let late = times.iter().filter(|&&ms| ms > 1000. / 60.).count();
        let rss = resident_kib().map_or_else(
            || "n/a".to_string(),
            |kib| format!("{:.1} MiB", kib as f64 / 1024.),
        );
        println!("{name} pass {pass}: {} frames, p50 {:.2} ms, p95 {:.2} ms, p99 {:.2} ms, over 16.67 ms: {late}, max rows: {max_rows}, visited: {visited}, peak glass: {} KiB, RSS: {rss}",times.len(),percentile(50),percentile(95),percentile(99),peak_cache/1024);
    }
    s.apply(Activate(reel::PLAY));
    let idle = (1..=120)
        .find(|_| !s.render(DT))
        .expect("still animating two seconds after pause");
    assert!(!s.render(DT));
    println!("{name} idle after {idle} frame(s)");
}

fn main() {
    let soak = std::env::args().any(|arg| arg == "--soak");
    if !soak {
        run("playback", false, false, 1);
        run("active", false, true, 1);
    }
    run("player", true, true, if soak { 5 } else { 1 });
}
