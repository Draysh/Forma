//! Exercise the real Studio views with and without translucent surroundings.
use forma_engine::{rgb, Action, HistogramStyle, Id, Role, Surface};
use forma_studio::{components, id, moonrise, Studio};
use tiny_skia::IntRect;

const SLIDER: Id = 2800;
const HISTOGRAM: Id = 3200;

fn drag_frame(target: Id, glass: bool) -> Surface {
    let mut scene = Studio::default();
    if target == moonrise::SIZE {
        scene.show_moonrise();
        if !glass {
            scene.apply(Action::Activate(moonrise::GLASS));
        }
    } else {
        scene.show_moonrise_library(3);
        match target {
            id::TRAVEL => scene.show_keyboard(true),
            components::AMP => scene.show_components(),
            _ => {}
        }
        scene.set_glass(glass);
    }
    scene.resize_viewport(1280., 800., 1.);
    scene.render(1.);
    let r = scene.ui.hit(target).unwrap().rect;
    scene.pointer(1, r.cx(), r.cy());
    scene.render(0.1);
    scene.pointer(0, r.x + 0.3 * r.w, r.cy());
    scene.render(1. / 60.);
    assert!(scene.ui.dragging(target));
    let area = IntRect::from_xywh(r.x as i32, r.y as i32, r.w as u32, r.h as u32).unwrap();
    scene.image.clone_rect(area).unwrap()
}

#[test]
fn glass_never_replaces_the_moving_ribbon_or_histogram_marker() {
    for id in [
        SLIDER,
        HISTOGRAM,
        id::TRAVEL,
        components::AMP,
        moonrise::SIZE,
    ] {
        let on = drag_frame(id, true);
        let off = drag_frame(id, false);
        assert!(on.data() == off.data(), "translucency changed range {id}");
    }
}

#[test]
fn silk_pearl_tracks_each_selected_sample_in_the_default_catalog() {
    let levels = [
        24., 42., 38., 54., 67., 45., 32., 45., 64., 54., 49., 65., 84., 72., 69., 88.,
    ];
    for (width, light) in [(1280., false), (390., true)] {
        let mut scene = Studio::default();
        scene.show_couture_library(3);
        scene.set_os_reduce(true);
        if light {
            scene.apply(Action::Activate(id::THEME));
            scene.set_ink(0x5133a8);
        }
        scene.resize_viewport(width, 844., 1.);
        scene.render(1.);
        let r = scene.ui.hit(HISTOGRAM).unwrap().rect;
        let t = scene.ui.theme;
        assert_eq!(t.dark(), !light);
        for (i, level) in levels.iter().enumerate() {
            let x = r.x + 13. + (r.w - 26.) * i as f32 / 15.;
            let y = r.bottom() - 12. - (r.h - 24.) * level / 100.;
            for target in [r.y + 2., y] {
                scene.pointer(1, x, target);
                scene.render(1. / 60.);
                assert!(scene.ui.dragging(HISTOGRAM));
                assert!(
                    matches!(scene.ui.hit(HISTOGRAM).unwrap().role, Role::Slider{value,..} if value==i as f32)
                );
                assert_eq!(
                    scene.image.pixel(x as u32, y as u32).unwrap(),
                    rgb(t.ink).premultiply().to_color_u8()
                );
                scene.pointer(2, x, target);
                scene.render(1. / 60.);
            }
        }
    }
}

#[test]
fn every_classic_histogram_bin_is_selectable_from_the_plot_and_the_thumb() {
    for (width, light) in [(1280., false), (390., true)] {
        let mut scene = Studio::default();
        scene.show_moonrise_library(3);
        scene.ui.histogram_style = HistogramStyle::Classic;
        scene.set_os_reduce(true);
        if light {
            scene.apply(Action::Activate(id::THEME));
            scene.set_ink(0x5133a8);
        }
        scene.resize_viewport(width, 844., 1.);
        scene.render(1.);
        let r = scene.ui.hit(HISTOGRAM).unwrap().rect;
        let t = scene.ui.theme;
        assert_eq!(t.dark(), !light);
        let pitch = (r.w - 26.) / 15.;
        let baseline = r.bottom() - 22.;
        for y in [r.y + 2., baseline + 9.] {
            for bin in 0..16 {
                let x = r.x + 13. + pitch * bin as f32;
                scene.pointer(1, x, y);
                scene.render(1. / 60.);
                assert!(scene.ui.dragging(HISTOGRAM));
                assert!(
                    matches!(scene.ui.hit(HISTOGRAM).unwrap().role, Role::Slider { value, .. } if value == bin as f32)
                );
                let pixel = |dx: f32, dy: f32| {
                    scene
                        .image
                        .pixel((x + dx) as u32, (baseline + dy) as u32)
                        .unwrap()
                };
                // The selected bar and the thumb coincide, even
                // on the first frame with motion disabled. No second rail.
                assert_eq!(pixel(0., -5.), rgb(t.accent).premultiply().to_color_u8());
                assert_eq!(pixel(0., 9.), rgb(t.ink).premultiply().to_color_u8());
                let neighbor = if bin == 0 { pitch } else { -pitch };
                assert_eq!(
                    pixel(neighbor, 9.),
                    rgb(t.paper).premultiply().to_color_u8()
                );
                scene.pointer(2, x, y);
                scene.render(1. / 60.);
            }
        }
    }
}

#[test]
fn release_keeps_focus_but_draws_the_ring_only_on_keyboard_input() {
    for id in [SLIDER, HISTOGRAM, moonrise::SIZE] {
        let mut scene = Studio::default();
        if id == moonrise::SIZE {
            scene.show_moonrise();
        } else {
            scene.show_moonrise_library(3);
        }
        scene.resize_viewport(1280., 800., 1.);
        scene.render(1.);
        let r = scene.ui.hit(id).unwrap().rect;
        scene.pointer(1, r.cx(), r.cy());
        scene.pointer(2, r.cx(), r.cy());
        scene.pointer(0, 0., 0.);
        scene.render(2.);
        assert_eq!(scene.ui.focus, Some(id));
        let released = scene.image.data().to_vec();
        // Keep the value fixed to isolate the keyboard focus cue.
        scene.apply(scene.ui.step(id, 0).unwrap());
        scene.render(2.);
        assert!(
            released != scene.image.data(),
            "missing keyboard ring on {id}"
        );
        scene.ui.focus = None;
        scene.render(2.);
        assert!(released == scene.image.data(), "pointer ring on {id}");
    }
}
