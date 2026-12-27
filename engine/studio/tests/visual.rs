//! Capture default and dense themes through genuine pointer sequences.
//! Updating the reference images is an explicit, ignored test.
use forma_engine::{Action::Activate, Surface};
use forma_studio::{id, postcards, reel, system, Studio};
use std::path::Path;

fn compare(s: &Studio, name: &str, write: bool) {
    let file = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden")
        .join(format!("{name}.png"));
    if write {
        s.image.save_png(file).unwrap();
        return;
    }
    let reference = Surface::load_png(file).unwrap();
    assert_eq!(
        (s.image.width(), s.image.height()),
        (reference.width(), reference.height()),
        "{name}"
    );
    let drift = reference
        .data()
        .iter()
        .zip(s.image.data())
        .filter(|(a, b)| a.abs_diff(**b) > 5)
        .count();
    // Allow sparse rasterizer rounding differences across CPU architectures.
    if drift > reference.data().len() / 5000 {
        let path = std::env::temp_dir().join(format!("forma-{name}-actual.png"));
        s.image.save_png(&path).unwrap();
        panic!(
            "{name} changed {drift} channels, actual image at {}",
            path.display()
        );
    }
}
fn run(write: bool) {
    let mut s = Studio::default();
    s.set_liquid(true);
    s.show_system();
    s.resize_viewport(390., 844., 1.);
    s.render(3.);
    let r = s.ui.hit(system::SCAN).unwrap().rect;
    s.pointer(1, r.cx(), r.cy());
    s.pointer(2, r.cx(), r.cy());
    s.render(0.14);
    compare(&s, "signal-phone", write);
    s.show_keyboard(true);
    s.resize_viewport(900., 720., 1.25);
    s.render(3.);
    let key = s.ui.hit(id::KEY + 1).unwrap().rect;
    s.pointer(1, key.cx(), key.cy());
    s.pointer(2, key.cx(), key.cy());
    s.render(0.04);
    compare(&s, "quick-key", write);
    s.show_postcards();
    s.resize_viewport(1280., 800., 2.);
    s.render(3.);
    let r = s.ui.hit(postcards::POSITION).unwrap().rect;
    s.pointer(1, r.cx(), r.cy());
    s.render(0.03);
    s.pointer(2, r.cx() + r.w * 0.15, r.cy());
    s.render(0.08);
    compare(&s, "postcards-2x", write);
    s.set_ink(0x7ae7d2);
    s.set_design_choice(0, 0);
    s.set_design_choice(2, 0);
    s.show_reel();
    s.resize_viewport(900., 600., 1.);
    s.render(3.);
    let r = s.ui.hit(reel::IN).unwrap().rect;
    s.pointer(1, r.cx(), r.cy());
    s.pointer(2, r.cx() + 85., r.cy());
    s.apply(Activate(reel::NEXT));
    s.render(0.05);
    compare(&s, "trim-desktop", write);
}
#[test]
fn shared_controls_match_reviewed_images() {
    run(false)
}
#[test]
#[ignore = "explicitly review before accepting new reference frames"]
fn refresh_visual_references() {
    run(true)
}
