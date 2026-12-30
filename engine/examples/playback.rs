//! Generate a standalone, offline Qt Quick playback mark from the Rust masters.
use forma_engine::{Glyph, Motion, MotionTokens};
use std::fmt::Write;
use std::path::Path;

fn component() -> String {
    // Precompute the two columns of the spring's transition matrix. Integrate
    // fixed, short steps so a reversal preserves velocity at any frame rate.
    let mut x = Motion::at(1.);
    let mut v = Motion {
        value: 0.,
        velocity: 1.,
    };
    for state in [&mut x, &mut v] {
        state.advance(0., MotionTokens::PLAY_PAUSE, 1. / 240., false);
    }
    let mut sizes = String::new();
    for [(a, x), (b, y)] in Glyph::PLAYBACK_SIZES.windows(2).map(|p| [p[0], p[1]]) {
        writeln!(
            sizes,
            "        if (d <= {b}) return {x} + {} * (d - {a}) / {}",
            y - x,
            b - a
        )
        .unwrap();
    }
    let (b, y) = Glyph::PLAYBACK_SIZES.last().unwrap();
    write!(sizes, "        return d * {y} / {b}").unwrap();
    let paths = (0..=48)
        .map(|step| format!("        \"{}\"", Glyph::playback_path(step as f32 / 48.)))
        .collect::<Vec<_>>()
        .join(",\n");
    include_str!("playback/component.qml.in")
        .replace("@sizes@", &sizes)
        .replace("@xx@", &x.value.to_string())
        .replace("@xv@", &v.value.to_string())
        .replace("@vx@", &x.velocity.to_string())
        .replace("@vv@", &v.velocity.to_string())
        .replace("@paths@", &paths)
}

fn main() {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("examples/playback/FormaPlayback.qml");
    let source = component();
    if std::env::args().nth(1).as_deref() == Some("--check") {
        assert!(
            std::fs::read_to_string(path).is_ok_and(|s| s == source),
            "Stale playback component. Run cargo run --example playback"
        );
    } else {
        std::fs::write(path, source).unwrap();
    }
}
