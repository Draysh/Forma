use forma_engine::{Action, Role};
use forma_studio::{library::*, Studio};

fn launch(w: f32, i: usize) -> Studio {
    let mut s = Studio::default();
    s.show_library(i);
    s.resize(w, 1.);
    s.render(2.);
    s
}
#[test]
fn catalog_fits_phone_tablet_and_desktop() {
    for w in [300., 390., 639., 959., 960., 1120., 1360.] {
        let mut s = launch(w, 0);
        for i in 0..COUNT {
            s.show_library(i);
            s.render(1.);
            assert!(!s.render(2.), "section {i} does not rest");
            assert!(s.ui.hits.iter().any(|h| h.id >= 1000));
            for h in &s.ui.hits {
                let b = h.rect;
                assert!(
                    b.x >= 0.
                        && b.y >= 0.
                        && b.right() <= w + 0.01
                        && b.bottom() <= s.layout.height
                        && b.w > 0.
                        && b.h > 0.,
                    "section {i} width {w}: {} {b:?}",
                    h.label
                );
                for other in &s.ui.hits {
                    if h.id != other.id {
                        assert!(
                            !other.rect.contains(b.cx(), b.cy()),
                            "{} covers {} at width {w}, section {i}",
                            other.label,
                            h.label
                        )
                    }
                }
            }
        }
    }
}

#[test]
fn activate_every_initial_example_and_move_every_slider() {
    let mut s = launch(1120., 0);
    for i in 0..COUNT {
        s.show_library(i);
        s.render(1.);
        let ids: Vec<_> =
            s.ui.hits
                .iter()
                .map(|h| h.id)
                .filter(|id| *id >= 1000)
                .collect();
        for id in ids {
            let Some(hit) = s.ui.hit(id) else { continue };
            let b = hit.rect;
            let role = hit.role;
            for phase in [1, 2] {
                s.pointer(phase, b.cx(), b.cy());
            }
            if role == Role::Text {
                assert_eq!(s.ui.focus, Some(id));
                let field = s.components.field(id).unwrap();
                field.select(0, usize::MAX);
                field.replace("21");
            }
            s.render(0.06);
            if s.components.library.overlay.is_some() {
                assert_eq!(s.ui.hits.len(), 2);
                s.apply(Action::Activate(id + 2));
            }
            s.render(0.1);
        }
        s.render(32.);
        assert!(!s.render(2.), "section {i} still animating");
    }
}
#[test]
fn browsing_search_and_return_to_editor() {
    let mut s = launch(390., 0);
    s.apply(Action::Activate(BROWSE));
    s.render(1.);
    s.components.field(SEARCH).unwrap().replace("calendar");
    s.render(1.);
    assert!(s.ui.hit(NAV + 4).is_some());
    assert!(s.ui.hit(NAV).is_none());
    s.submit_field(SEARCH);
    s.render(1.);
    assert_eq!(s.components.library.section, 4);
    s.apply(Action::Activate(EDITOR));
    s.render(1.);
    assert!(s.ui.hit(forma_studio::components::NAME).is_some());
}

#[test]
fn glass_is_reversible_and_preserves_selection_and_geometry() {
    for w in [390., 1280.] {
        let mut s = launch(w, 0);
        s.apply(Action::Activate(1002));
        s.render(2.);
        let before = s.image.clone();
        let hits = |s: &Studio| {
            s.ui.hits
                .iter()
                .map(|h| {
                    let b = h.rect;
                    (h.id, h.role, b.x, b.y, b.w, b.h)
                })
                .collect::<Vec<_>>()
        };
        let original = hits(&s);
        s.set_glass(true);
        assert!(!s.render(2.));
        assert!(s.image.data() != before.data());
        assert_eq!(hits(&s), original);
        let glass = s.image.clone();
        s.set_liquid(true);
        assert!(!s.render(2.));
        assert!(s.image.data() != glass.data());
        assert_eq!(hits(&s), original);
        s.set_liquid(false);
        s.render(2.);
        assert!(s.image.data() == glass.data());
        s.set_glass(false);
        s.render(2.);
        assert!(s.image.data() == before.data());
    }
}

#[test]
fn lens_tracks_pointer_inside_a_control_except_under_reduced_motion() {
    let mut s = launch(1280., 0);
    s.set_liquid(true);
    let chip = s.ui.hit(1101).unwrap().rect;
    for reduce in [false, true] {
        s.set_os_reduce(reduce);
        s.pointer(0, chip.x + 16., chip.cy());
        s.render(2.);
        let left = s.image.clone();
        s.pointer(0, chip.right() - 16., chip.cy());
        assert!(!s.render(2.));
        assert_eq!(left.data() == s.image.data(), reduce);
    }
}
