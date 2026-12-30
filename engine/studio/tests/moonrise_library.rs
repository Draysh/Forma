use forma_engine::{Action, Id};
use forma_studio::{id, library, Studio};
use std::collections::HashSet;

fn activate(s: &mut Studio, id: Id) {
    let r = s.ui.hit(id).unwrap_or_else(|| panic!("missing {id}")).rect;
    s.pointer(1, r.cx(), r.cy());
    s.pointer(2, r.cx(), r.cy());
    s.render(0.5);
}

fn bounds(s: &Studio) {
    let mut ids = HashSet::new();
    for h in &s.ui.hits {
        let r = h.rect;
        assert!(ids.insert(h.id), "duplicate {} {}", h.id, h.label);
        assert!(
            r.x >= -0.1
                && r.y >= -0.1
                && r.right() <= s.image.width() as f32 + 0.1
                && r.bottom() <= s.image.height() as f32 + 0.1,
            "{}x{} section {} hit {h:?}",
            s.image.width(),
            s.image.height(),
            s.components.library.section
        );
    }
}

#[test]
fn catalog_and_recipes_have_reachable_targets() {
    let mut s = Studio::default();
    assert!(!s.ui.moonrise());
    s.show_moonrise_library(0);
    for width in [300., 390., 560., 792., 950., 1160., 1280.] {
        s.resize_viewport(width, 800., 1.);
        s.render(0.5);
        for section in 0..library::COUNT {
            assert_eq!(s.components.library.section, section);
            bounds(&s);
            activate(&mut s, library::REFERENCE);
            assert!(s.ui.hit(library::RECIPE).is_some());
            bounds(&s);
            activate(&mut s, library::REFERENCE);
            activate(&mut s, library::NEXT);
        }
        activate(&mut s, library::BROWSE);
        bounds(&s);
        assert!(s.ui.hit(id::PANEL).is_some() && s.ui.hit(library::EDITOR).is_some());
        activate(&mut s, library::NAV);
    }
}

#[test]
fn directory_keyboard_editor_and_palette_share_the_same_controls() {
    let mut s = Studio::default();
    s.set_os_reduce(true);
    s.show_moonrise_library(0);
    s.resize_viewport(1280., 800., 1.);
    s.render(0.5);
    activate(&mut s, library::BROWSE);
    s.components
        .field(library::SEARCH)
        .unwrap()
        .replace("time picker");
    s.submit_field(library::SEARCH);
    s.render(0.5);
    assert_eq!(s.components.library.section, 4);
    let crimson = s.ui.theme.accent;
    activate(&mut s, 3607);
    let iris = s.ui.theme.accent;
    assert_ne!(crimson, iris);
    activate(&mut s, library::EDITOR);
    bounds(&s);
    activate(&mut s, id::PANEL);
    bounds(&s);
    assert!(s.keyboard);
    activate(&mut s, id::PANEL);
    assert_eq!(s.components.library.section, 4);
    assert_eq!(s.ui.theme.accent, iris);
    assert!(s.ui.moonrise() && s.ui.reduced);
    s.apply(Action::Activate(id::THEME));
    s.render(0.5);
    assert!(!s.ui.theme.dark());
}

#[test]
fn disclosures_make_room_on_phone_and_recipe_matches_moonrise() {
    let mut s = Studio::default();
    s.show_moonrise_library(13);
    s.resize_viewport(390., 844., 1.);
    s.render(0.5);
    let initial = s.layout.height;
    let top = s.ui.hit(8900).unwrap().rect.y;
    activate(&mut s, 8800);
    assert!(s.layout.height > initial && s.ui.hit(8900).unwrap().rect.y > top);
    activate(&mut s, 8800);
    assert_eq!(s.layout.height, initial);
    activate(&mut s, library::REFERENCE);
    assert!(s.layout.height > initial);
    s.show_library(9);
    s.render(0.5);
    activate(&mut s, library::RECIPE + 1);
    let text = s.copy.take().unwrap();
    assert!(text.contains("p.moonrise_plot(") && text.contains("ui.set_moonrise(true)"));
    s.show_library(12);
    s.render(0.5);
    activate(&mut s, library::RECIPE + 1);
    assert!(s.copy.take().unwrap().contains("p.moonrise_wave_preview("));
}

#[test]
fn loading_can_be_cancelled_and_only_offers_replay_after_completion() {
    for reduced in [true, false] {
        for (page, id, initial, done) in [
            (7, 5500, "Load preset", "Preset loaded"),
            (12, 8300, "Load preview", "Preview ready"),
        ] {
            let mut s = Studio::default();
            s.show_moonrise_library(page);
            s.resize_viewport(390., 844., 1.);
            s.set_os_reduce(reduced);
            s.render(0.5);
            assert_eq!(s.ui.hit(id).unwrap().label, initial);
            activate(&mut s, id);
            assert_eq!(s.ui.hit(id).unwrap().label, "Cancel");
            assert!(s.ui.description(id).unwrap().contains('%'));
            activate(&mut s, id);
            s.render(4.);
            assert_eq!(s.ui.hit(id).unwrap().label, initial);
            assert!(s.ui.description(id).unwrap().contains("cancelled"));
            activate(&mut s, id);
            s.render(3.);
            s.render(1.);
            assert_eq!(s.ui.hit(id).unwrap().label, "Replay");
            assert!(s.ui.description(id).unwrap().contains(done));
            activate(&mut s, id);
            assert_eq!(s.ui.hit(id).unwrap().label, "Cancel");
        }
    }
}
