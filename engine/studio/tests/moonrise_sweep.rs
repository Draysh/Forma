//! Exercise one real pointer path per Moonrise example. Keep the table in
//! catalog order so a missing example fails instead of silently being skipped.
#![cfg(not(target_arch = "wasm32"))] // Uses the same catalog index as the native website exporter.

use forma_engine::{Hit, Id, Role};
use forma_studio::{library, Studio};
use tiny_skia::IntRect;

const TARGETS: [&[Id]; library::COUNT] = [
    &[1002, 1101, 1202, 1304, 1400, 1500],       // Selection
    &[1601, 1701, 1800, 1900, 2001, 2101],       // Actions
    &[2290, 2390, 2490, 2590, 2690, 2790],       // Inputs
    &[2800, 2900, 3000, 3100, 3200, 3300],       // Sliders
    &[3407, 3507, 3607, 3701],                   // Pickers
    &[4002, 4101, 4201, 4302, 4402, 4503],       // Navigation
    &[4600, 4700, 4800, 4900, 5000, 5100],       // Overlays
    &[5200, 5300, 5400, 5500, 5601, 5700],       // Feedback
    &[5801, 5901, 6000, 6100, 6200, 6301],       // Data
    &[6401, 6501, 6601, 6701, 6801, 6901],       // Charts
    &[7004, 7100, 7201, 7301, 7401, 7500],       // Planning
    &[7690, 7790, 7801, 7901, 8000, 8100],       // Media
    &[8200, 8300, 8403, 8501, 8602, 8700],       // Motion
    &[8800, 8900, 9000, 9102, 9201, 9300],       // Assistant
    &[9400, 9500, 9600, 9702, 9801, 9900],       // Developer
    &[10000, 10100, 10200, 10300, 10401, 10500], // Instruments
    &[10600, 10700, 10800, 10901, 11000, 11100], // Basics
];

fn hit(s: &Studio, id: Id) -> &Hit {
    s.ui.hit(id)
        .unwrap_or_else(|| panic!("missing target {id} at width {}", s.layout.width))
}

fn gesture(s: &mut Studio, id: Id) {
    let h = hit(s, id);
    let role = h.role;
    let r = h.rect;
    let (mut x, mut y) = (r.cx(), r.cy());
    if let Role::Toggle(_) = role {
        x = r.right() - 15.;
    }
    s.pointer(1, x, y);
    assert!(
        s.ui.dragging(id),
        "missed {id} at width {}, got {:?}",
        s.layout.width,
        s.ui.hover
    );
    s.render(0.06);
    match role {
        Role::Slider { .. } => x = r.x + r.w * 0.2,
        Role::Wheel { .. } => y -= r.h / 3.,
        _ => {}
    }
    if matches!(role, Role::Slider { .. } | Role::Wheel { .. }) {
        s.pointer(0, x, y);
        s.render(0.05);
    }
    s.pointer(2, x, y);
    assert!(!s.ui.dragging(id) && !s.ui.pressed(id), "stuck press {id}");
    s.render(0.1);
    match role {
        Role::Button => {}
        Role::Choice(_) if id == 2103 => assert!(hit(s, 2100).label.contains("SVG")),
        Role::Text => assert_eq!(s.ui.focus, Some(id)),
        Role::Slider { .. } => {
            assert_eq!(s.ui.focus, Some(id));
            let changed = hit(s, id).role;
            assert_ne!(changed, role, "drag {id}");
            let next = s.ui.step(id, 1).unwrap();
            s.apply(next);
            s.render(0.05);
            assert_ne!(hit(s, id).role, changed, "arrow after release {id}");
        }
        _ => assert_ne!(hit(s, id).role, role, "state did not change for {id}"),
    }
}

fn exercise(s: &mut Studio, id: Id) {
    let prior = hit(s, id).clone();
    let description = s.ui.description(id).map(str::to_owned);
    // Inspect the output, outside the button hover region. Replays animate
    // with regular motion. Loading status must change even in reduced mode.
    let r = prior.rect;
    let sample = match id {
        5500 | 8300 => IntRect::from_xywh(r.x as i32, r.y as i32 - 56, r.w as u32, 44),
        8700 => IntRect::from_xywh(r.x as i32, r.y as i32, r.w as u32, r.h as u32),
        8200 => IntRect::from_xywh(r.x as i32 - 240, r.y as i32, 220, r.h as u32),
        10000 => IntRect::from_xywh(r.x as i32, r.y as i32 - 72, r.w as u32, 64),
        _ => None,
    };
    let before = sample.map(|rect| s.image.clone_rect(rect).unwrap());
    gesture(s, id);
    if let (Some(rect), Some(before)) = (sample, before) {
        let after = s.image.clone_rect(rect).unwrap();
        let static_replay = s.ui.reduced && id == 8700;
        assert_eq!(
            before.data() == after.data(),
            static_replay,
            "output for {id}"
        );
    }
    if prior.role == Role::Text {
        let input = match id {
            2390 => "47",
            2590 => "543210",
            2690 => "Tok",
            2790 => "7429",
            _ => "Dusk",
        };
        let field = s.components.field(id).unwrap();
        field.select(0, usize::MAX);
        field.replace(input);
        assert_eq!(field.value(), input);
        s.render(0.05);
    }
    match id {
        1500 => gesture(s, 1501),
        2101 => {
            gesture(s, 2103);
            assert!(s.ui.hit(2103).is_none());
        }
        2490 | 7690 | 7790 => {
            gesture(s, id - 90);
            assert_eq!(s.components.field(id).unwrap().value(), "");
            if id == 2490 {
                assert!(hit(s, 2403).label.contains("Dusk"))
            } else {
                assert!(s.ui.description(id - 90).unwrap().contains("Dusk"))
            }
        }
        2690 => {
            assert!(s.ui.hit(2600).is_none());
            gesture(s, 2602);
            assert_eq!(s.components.field(id).unwrap().value(), "Tokyo");
        }
        3507 => gesture(s, 3518),
        4600 | 4700 => {
            assert_eq!(s.components.library.overlay, Some(id));
            assert_eq!(s.ui.hits.len(), 2);
            gesture(s, id + 1);
            assert_eq!(s.components.library.overlay, None);
            assert_eq!(s.ui.focus, Some(id));
        }
        4800 | 5100 => {
            gesture(s, id + 2);
            assert!(s.ui.hit(id + 2).is_none());
        }
        4900 | 5000 => {
            s.cancel();
            s.render(0.1);
        }
        5200 => {
            gesture(s, 5201);
            assert!(s.ui.hit(5201).is_none());
        }
        4201 | 6100 | 7201 | 7801 | 7901 | 10401 | 10901 | 11000 => {
            assert_ne!(
                s.ui.description(id),
                description.as_deref(),
                "unchanged value {id}"
            );
        }
        1800 | 1900 | 5300 | 5700 | 6200 | 7100 | 7500 | 8000 | 9600 | 9900 | 10500 | 10700
        | 10800 => {
            assert_ne!(hit(s, id).label, prior.label, "unchanged action {id}");
        }
        9400 => {
            assert!(s.copy.take().is_some_and(|code| code.contains("Spring")));
            s.copied(true);
        }
        _ => {}
    }
}

#[test]
fn every_moonrise_example_accepts_input_and_returns_to_rest() {
    sweep(false);
}
#[test]
fn every_couture_example_accepts_input_and_returns_to_rest() {
    sweep(true);
}
fn sweep(couture: bool) {
    let index = library::website_index();
    for (width, reduced) in [(1280., false), (320., true)] {
        let mut s = Studio::default();
        s.set_os_reduce(reduced);
        if couture {
            s.show_couture_library(0);
        } else {
            s.show_moonrise_library(0);
        }
        s.resize_viewport(width, 800., 1.);
        let mut visited = 0;
        for (section, targets) in TARGETS.iter().enumerate() {
            s.show_library(section);
            s.render(1.);
            assert_eq!(
                targets.len(),
                index[section]["items"].as_array().unwrap().len()
            );
            for (slot, &id) in targets.iter().enumerate() {
                assert_eq!(id / 100, 10 + 6 * section as Id + slot as Id);
                exercise(&mut s, id);
                visited += 1;
            }
            s.pointer(0, 0., 0.);
            s.render(32.);
            assert!(!s.render(2.), "section {section} did not settle");
            assert_eq!(s.ui.couture(), couture);
            assert!(s.ui.moonrise() && s.ui.reduced == reduced);
        }
        assert_eq!(visited, 100);
    }
}

#[test]
fn interrupted_drags_and_key_presses_do_not_leak_into_the_next_gesture() {
    let mut scene = Studio::default();
    scene.show_moonrise_library(3);
    scene.resize_viewport(390., 844., 1.);
    scene.render(1.);
    let r = hit(&scene, 3200).rect;
    scene.pointer(1, r.cx(), r.cy());
    scene.pointer(0, r.x + 10., r.cy());
    scene.render(0.06);
    let at_cancel = hit(&scene, 3200).role;
    scene.focus_lost();
    scene.pointer(2, r.right(), r.cy());
    scene.render(0.1);
    assert!(!scene.ui.dragging(3200));
    assert_eq!(hit(&scene, 3200).role, at_cancel);
    gesture(&mut scene, 3200);

    scene.show_library(0);
    scene.render(1.);
    let before = hit(&scene, 1501).role;
    scene.key(1501, true);
    assert!(scene.ui.pressed(1501));
    scene.focus_lost();
    scene.key(1501, false);
    scene.render(0.1);
    assert!(!scene.ui.pressed(1501));
    assert_eq!(hit(&scene, 1501).role, before);
    gesture(&mut scene, 1501);
}

#[test]
fn grab_the_histogram_bars_and_the_comparison_image_above_the_rail() {
    for width in [390., 1280.] {
        let mut s = Studio::default();
        s.show_moonrise_library(3);
        s.resize_viewport(width, 800., 1.);
        for (section, id, above_bottom, max) in [(3, 3200, 52., 15.), (11, 8100, 84., 100.)] {
            s.show_library(section);
            s.render(1.);
            let r = hit(&s, id).rect;
            let x = |v| r.x + 13. + (r.w - 26.) * v / max;
            let y = r.bottom() - above_bottom;
            let Role::Slider { value, .. } = hit(&s, id).role else {
                panic!()
            };
            s.pointer(1, x(value), y);
            assert!(s.ui.dragging(id));
            s.pointer(0, x(3.), y);
            s.render(1. / 60.);
            assert!(matches!(hit(&s, id).role, Role::Slider { value: 3., .. }));
            s.pointer(2, r.right() + 16., r.bottom() + 50.);
            s.render(1. / 60.);
            assert!(matches!(hit(&s, id).role, Role::Slider {value, ..} if value == max));
            assert!(!s.ui.dragging(id));
        }
    }
}

#[test]
fn one_press_dismisses_the_dropdown_and_starts_a_visible_amplitude_drag() {
    let mut scene = Studio::default();
    scene.show_moonrise_library(0);
    scene.show_components();
    scene.resize_viewport(390., 844., 1.);
    scene.render(1.);
    let speed = hit(&scene, 206).rect;
    scene.pointer(1, speed.cx(), speed.cy());
    scene.pointer(2, speed.cx(), speed.cy());
    scene.render(1.);
    assert!(scene.ui.hit(230).is_some());
    let r = hit(&scene, 210).rect;
    scene.pointer(1, r.cx(), r.cy());
    assert!(scene.ui.dragging(210));
    scene.pointer(2, r.cx(), r.cy());
    scene.render(1.);
    assert!(scene.ui.hit(230).is_none());
    assert!(matches!(
        hit(&scene, 210).role,
        Role::Slider { value: 50., .. }
    ));
}
