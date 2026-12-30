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

fn press(s: &mut Studio, id: u32) {
    let h = s.ui.hit(id).expect("missing action");
    assert!(h.state.enabled());
    s.ui.focus = Some(id);
    s.key(id, true);
    s.key(id, false);
    s.render(0.02);
}

#[test]
fn keyboard_can_select_close_and_reopen_without_losing_the_tab_stop() {
    let mut s = launch(390., 5);
    press(&mut s, 4402);
    assert_eq!(s.ui.hit(4402).unwrap().role, Role::Choice(true));
    assert_eq!(s.ui.hit(4400).unwrap().role, Role::Choice(false));
    press(&mut s, 4403);
    assert_eq!(s.ui.focus, Some(4400));
    assert!(s.ui.hit(4402).is_none());
    press(&mut s, 4404);
    assert_eq!(s.ui.focus, Some(4402));
    assert_eq!(s.ui.hit(4402).unwrap().role, Role::Choice(true));
    press(&mut s, 4403);
    press(&mut s, 4401);
    assert_eq!(s.ui.focus, Some(4404));
    press(&mut s, 4404);
    assert_eq!(s.ui.focus, Some(4400));
    assert!(s.ui.hit(4403).is_some());
    s.show_library(8);
    s.render(1.);
    assert_eq!(s.ui.hit(6202).unwrap().label, "Move Ship to top");
    press(&mut s, 6202);
    assert_eq!(s.ui.focus, Some(6200));
    assert_eq!(s.ui.hit(6200).unwrap().label, "Move Ship down");
}

#[test]
fn removable_tags_and_timed_undo_have_a_reachable_return_path() {
    let mut s = launch(300., 2);
    assert_eq!(s.ui.hit(2401).unwrap().role, Role::Button);
    press(&mut s, 2401);
    assert_eq!(s.ui.hit(2401).unwrap().label, "Remove Lake");
    press(&mut s, 2401);
    assert_eq!(s.ui.focus, Some(2490));
    s.show_library(7);
    s.render(1.);
    press(&mut s, 5200);
    assert_eq!(s.ui.focus, Some(5201));
    s.render(8.);
    let b = s.ui.hit(5201).unwrap().rect;
    s.ui.focus = None;
    s.pointer(0, b.cx(), b.cy());
    s.render(8.);
    assert!(s.ui.hit(5201).is_some());
    s.pointer(0, 0., 0.);
    s.render(5.);
    assert_eq!(s.ui.hit(5200).unwrap().label, "Restore file");
    press(&mut s, 5200);
    assert_eq!(s.ui.hit(5200).unwrap().label, "Archive file");
}

#[test]
fn escape_and_tab_keep_keyboard_navigation_local() {
    let mut s = launch(390., 6);
    for id in [4600, 4700] {
        press(&mut s, id);
        assert_eq!(s.ui.focus, Some(id + 1));
        assert!(s.ui.description(id + 1).is_some());
        s.ui.tab(true);
        assert_eq!(s.ui.focus, Some(id + 2));
        s.ui.tab(false);
        assert_eq!(s.ui.focus, Some(id + 1));
        s.cancel();
        s.render(1.);
        assert_eq!(s.ui.focus, Some(id));
    }
    press(&mut s, 4800);
    s.ui.tab(false);
    assert_eq!(s.ui.focus, Some(4801));
    s.cancel();
    s.render(1.);
    assert_eq!(s.ui.focus, Some(4800));
    assert!(s.ui.hit(4801).is_none());
    press(&mut s, 4900);
    s.cancel();
    s.render(1.);
    assert_eq!(s.ui.description(4900), Some("Hint dismissed"));
}

#[test]
fn slider_detents_follow_the_pointer_and_report_units() {
    let mut s = launch(390., 3);
    for (id, n) in [(2900, 7), (3200, 16)] {
        let r = s.ui.hit(id).unwrap().rect;
        for i in 0..n {
            let x = r.x + 13. + (r.w - 26.) * i as f32 / (n - 1) as f32;
            for k in [1, 2] {
                s.pointer(k, x, r.cy());
            }
            s.render(0.10);
            assert!(s
                .ui
                .description(id)
                .unwrap()
                .contains(&format!("{} of {n}", i + 1)));
        }
    }
    s.show_library(4);
    s.render(1.);
    assert_eq!(s.ui.description(3513), Some("Range start"));
    assert_eq!(s.ui.description(3519), Some("Range end"));
    press(&mut s, 3703);
    assert_eq!(s.ui.hit(3703).unwrap().label, "Switch to 09:30");
}

#[test]
fn browsing_months_preserves_the_original_range_and_restarts_in_a_new_month() {
    let mut s = Studio::default();
    s.show_couture_library(4);
    s.resize_viewport(390., 760., 1.);
    s.render(0.);
    let selected = |s: &Studio, id| s.ui.hit(id).unwrap().role == Role::Choice(true);
    press(&mut s, 3506);
    press(&mut s, 3517);
    press(&mut s, 3541);
    assert!(!(3500..3531).any(|id| selected(&s, id)));
    press(&mut s, 3540);
    for id in 3500..3530 {
        assert_eq!(selected(&s, id), (3506..=3517).contains(&id));
    }
    press(&mut s, 3502);
    press(&mut s, 3541);
    press(&mut s, 3520);
    assert!(selected(&s, 3520));
    assert!(!selected(&s, 3502));
}

#[test]
fn couture_tree_remembers_descendants_and_keeps_keyboard_navigation_local() {
    let mut s = Studio::default();
    s.show_couture_library(8);
    s.preview(1);
    s.resize_viewport(260., 275., 1.);
    s.render(0.);
    press(&mut s, 5901);
    press(&mut s, 5900);
    assert!(s.ui.hit(5901).is_none());
    press(&mut s, 5900);
    assert_eq!(s.ui.hit(5901).unwrap().role, Role::Dropdown(true));
    assert_eq!(s.ui.description(5901), Some("Contains Moonrise.json"));
}
