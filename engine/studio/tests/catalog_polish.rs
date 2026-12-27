use forma_engine::{Action, Role};
use forma_studio::{library::*, Studio};

#[test]
fn reference_covers_all_examples_with_keyboard_and_copy() {
    let mut scene = Studio::default();
    scene.set_liquid(true);
    scene.set_os_reduce(true);
    for width in [300., 960., 1280.] {
        scene.show_library(0);
        scene.resize(width, 1.);
        scene.render(1.);
        scene.key(REFERENCE, true);
        scene.key(REFERENCE, false);
        let mut examples = 0;
        for section in 0..COUNT {
            scene.show_library(section);
            assert!(!scene.render(1.));
            assert_eq!(scene.ui.hit(REFERENCE).unwrap().label, "Examples");
            let buttons = scene
                .ui
                .hits
                .iter()
                .filter(|h| (RECIPE..RECIPE + 6).contains(&h.id))
                .cloned()
                .collect::<Vec<_>>();
            assert_eq!(buttons.len(), if section == 4 { 4 } else { 6 });
            for button in buttons {
                examples += 1;
                let b = button.rect;
                assert_eq!(button.role, Role::Button);
                assert!(b.right() <= width + 0.01 && b.bottom() <= scene.layout.height);
                assert!(scene
                    .ui
                    .hits
                    .iter()
                    .all(|other| other.id == button.id || !other.rect.contains(b.cx(), b.cy())));
                scene.pointer(1, b.cx(), b.cy());
                scene.pointer(2, b.cx(), b.cy());
                let code = scene.copy.take().unwrap();
                assert!(code.starts_with("use forma_engine::*;"));
                assert!(code.contains("fn draw_"));
            }
        }
        assert_eq!(examples, 100);
        scene.apply(Action::Activate(REFERENCE));
    }
}

#[test]
fn method_search_preserves_the_reference_view() {
    let mut scene = Studio::default();
    scene.show_library(0);
    scene.resize(390., 1.);
    scene.apply(Action::Activate(REFERENCE));
    scene.apply(Action::Activate(BROWSE));
    scene
        .components
        .field(SEARCH)
        .unwrap()
        .replace("Canvas::progress_ring");
    scene.render(1.);
    assert_eq!(scene.ui.hit(NAV + 7).unwrap().label, "Progress & meter");
    scene.submit_field(SEARCH);
    scene.render(1.);
    assert!(scene
        .ui
        .hit(RECIPE + 2)
        .unwrap()
        .label
        .contains("Canvas::progress_ring"));
    scene.apply(Action::Activate(REFERENCE));
    scene.render(1.);
    assert!(scene.ui.hit(5400).is_some());
}

#[test]
fn one_shot_responses_settle_and_respect_reduced_motion() {
    for reduced in [true, false] {
        let mut scene = Studio::default();
        scene.set_os_reduce(reduced);
        for (section, id) in [
            (1, 1702),
            (7, 5700),
            (9, 6401),
            (11, 7901),
            (12, 8404),
            (16, 10700),
        ] {
            scene.show_library(section);
            scene.resize(390., 1.);
            scene.render(2.);
            assert!(scene.ui.hit(id).is_some());
            scene.apply(Action::Activate(id));
            assert_eq!(scene.render(0.06), !reduced);
            let image = scene.image.clone();
            assert!(!scene.render(2.));
            assert_eq!(image.data() == scene.image.data(), reduced);
        }
    }
}
