use forma_engine::{
    rect, rgb, Backdrop, Canvas, Fonts, HostMaterial, Layer, Rect, Surface, SurfaceMode, Theme,
};
use SurfaceMode::{Refractive, Solid, Translucent};

const FACE: Rect = Rect {
    x: 24.,
    y: 20.,
    w: 80.,
    h: 40.,
};

fn snapshot(pixels: &Surface) -> Backdrop<'_> {
    Backdrop {
        pixels,
        bounds: FACE,
        scale: 1.,
        revision: 1,
    }
}

fn paint(
    fonts: &Fonts,
    mode: SurfaceMode,
    backdrop: Option<Backdrop<'_>>,
    reduced: bool,
    scale: f32,
) -> (SurfaceMode, Surface) {
    let mut image = Surface::new((128. * scale) as u32, (80. * scale) as u32).unwrap();
    let mut canvas = Canvas {
        pixels: &mut image,
        fonts,
        scale,
    };
    let t = Theme {
        glass: true,
        liquid: true,
        ..Theme::default()
    };
    let effective = canvas.host_surface(
        FACE,
        12.,
        t.face,
        t,
        Layer::Button,
        HostMaterial {
            mode,
            backdrop,
            reduced_transparency: reduced,
        },
    );
    (effective, image)
}

#[test]
fn no_snapshot_never_enables_refraction_even_on_a_liquid_theme() {
    let fonts = Fonts::default();
    let mut background = Surface::new(80, 40).unwrap();
    background.fill(rgb(0x80afff));
    let b = snapshot(&background);
    let empty = Surface::new(80, 40).unwrap();
    let (_, expected) = paint(&fonts, Translucent, Some(b), false, 1.);
    for candidate in [
        None,
        Some(snapshot(&empty)),
        Some(Backdrop {
            scale: f32::NAN,
            ..b
        }),
        Some(Backdrop { scale: 0., ..b }),
        Some(Backdrop { scale: 1.5, ..b }),
        Some(Backdrop {
            bounds: FACE.shift(1., 0.),
            ..b
        }),
        Some(Backdrop {
            bounds: FACE.shift(0., -1.),
            ..b
        }),
        Some(Backdrop {
            bounds: FACE.shift(f32::INFINITY, 0.),
            ..b
        }),
    ] {
        let (mode, actual) = paint(&fonts, Refractive, candidate, false, 1.);
        assert_eq!(mode, Translucent);
        assert!(actual.data() == expected.data());
    }
    assert_eq!(fonts.cached_material_bytes(), 0);
}

#[test]
fn translucent_overlay_preserves_alpha_and_reduced_transparency_forces_solid() {
    let fonts = Fonts::default();
    let mut image = Surface::new(80, 40).unwrap();
    image.fill(rgb(0xffffff));
    for scale in [1., 1.25, 2.] {
        let (_, overlay) = paint(&fonts, Translucent, None, false, scale);
        let x = (FACE.cx() * scale) as u32;
        let y = (FACE.cy() * scale) as u32;
        assert!((1..255).contains(&overlay.pixel(x, y).unwrap().alpha()));
        assert!(overlay
            .data()
            .chunks_exact(4)
            .all(|p| p[0] <= p[3] && p[1] <= p[3] && p[2] <= p[3]));
        let (_, opaque) = paint(&fonts, Solid, None, false, scale);
        for request in [Translucent, Refractive] {
            let (mode, reduced) = paint(&fonts, request, Some(snapshot(&image)), true, scale);
            assert_eq!(mode, Solid);
            assert_eq!(reduced.pixel(x, y).unwrap().alpha(), 255);
            assert!(reduced.data() == opaque.data());
        }
    }
    assert_eq!(fonts.cached_material_bytes(), 0);
}

#[test]
fn snapshot_maps_the_crop_across_independent_device_scales() {
    let fonts = Fonts::default();
    for source_scale in [1., 1.25, 2.] {
        let mut crop =
            Surface::new((80. * source_scale) as u32, (40. * source_scale) as u32).unwrap();
        crop.fill(rgb(0x100050));
        let mut art = Canvas {
            pixels: &mut crop,
            fonts: &fonts,
            scale: source_scale,
        };
        art.round(rect(0., 0., 40., 40.), 0., 0x500010);
        let b = Backdrop {
            scale: source_scale,
            ..snapshot(&crop)
        };
        for scale in [1., 1.25, 2.] {
            let (mode, image) = paint(&fonts, Refractive, Some(b), false, scale);
            assert_eq!(mode, Refractive);
            let at = |x: f32| {
                image
                    .pixel((x * scale) as u32, (40. * scale) as u32)
                    .unwrap()
            };
            assert!(at(44.).red() > at(44.).blue());
            assert!(at(84.).blue() > at(84.).red());
            assert_eq!(at(44.).alpha(), 255);
            assert_eq!(at(0.).alpha(), 0);
        }
    }
}

#[test]
fn a_new_snapshot_or_changed_samples_invalidate_cached_refraction() {
    let fonts = Fonts::default();
    let mut art = Surface::new(80, 40).unwrap();
    art.fill(rgb(0x905060));
    let render = |src: &Surface, revision| {
        let b = Backdrop {
            revision,
            ..snapshot(src)
        };
        paint(&fonts, Refractive, Some(b), false, 1.25).1
    };
    let first = render(&art, 7);
    let bytes = fonts.cached_material_bytes();
    assert!(bytes > 0);
    assert!(first.data() == render(&art, 7).data());
    assert_eq!(bytes, fonts.cached_material_bytes());
    assert!(first.data() == render(&art, 8).data());
    assert!(fonts.cached_material_bytes() > bytes);
    art.fill(rgb(0x104080));
    let changed = render(&art, 8);
    assert!(first.data() != changed.data());
    let stats = fonts.material_cache_stats();
    assert_eq!((stats.hits, stats.misses, stats.invalidations), (1, 3, 1));
    fonts.clear_material_cache();
    assert!(changed.data() == render(&art, 8).data());
}

#[test]
fn canvases_share_a_window_budget_without_large_faces_flushing_small_ones() {
    let window = Fonts::default();
    let mut art = Surface::new(80, 40).unwrap();
    art.fill(rgb(0x905060));
    let draw = |revision, scale| {
        let b = Backdrop {
            revision,
            ..snapshot(&art)
        };
        paint(&window, Refractive, Some(b), false, scale).1
    };
    let first = draw(1, 1.);
    let bytes = window.cached_material_bytes();
    assert!(bytes > 0);
    window.set_material_cache_limit(2 * bytes);
    draw(2, 1.);
    assert!(first.data() == draw(1, 1.).data());
    draw(3, 1.);
    let stats = window.material_cache_stats();
    assert_eq!(stats.bytes, 2 * bytes);
    assert_eq!((stats.tiles, stats.evictions, stats.hits), (2, 1, 1));
    draw(4, 2.);
    assert_eq!(window.material_cache_stats(), stats);
    // Revision one was touched more recently than revision two.
    assert!(first.data() == draw(1, 1.).data());
    assert_eq!(window.material_cache_stats().hits, 2);
    window.set_material_cache_limit(bytes);
    assert_eq!(window.cached_material_bytes(), bytes);
    assert_eq!(window.material_cache_stats().evictions, 2);
    window.set_material_cache_limit(0);
    window.clear_material_cache();
    let cleared = window.material_cache_stats();
    assert_eq!(
        (cleared.tiles, cleared.byte_limit, cleared.bytes),
        (0, 0, 0)
    );
    assert!(first.data() == draw(1, 1.).data());
    assert_eq!(window.material_cache_stats(), cleared);
    assert_eq!(Fonts::default().material_cache_stats().byte_limit, 8 << 20);
}

#[test]
fn explicit_full_frame_matches_the_original_lens_without_reading_destination_art() {
    let fonts = Fonts::default();
    let t = Theme {
        glass: true,
        liquid: true,
        ..Theme::default()
    };
    for scale in [1., 1.25, 2.] {
        let mut scene = Surface::new((128. * scale) as u32, (80. * scale) as u32).unwrap();
        scene.fill(rgb(0x240051));
        Canvas {
            pixels: &mut scene,
            scale,
            fonts: &fonts,
        }
        .round(rect(8., 7., 61., 56.), 3., 0xa48913);
        let mut original = scene.clone();
        let mut explicit = scene.clone();
        let draw = |image: &mut Surface, host: bool| {
            let mut canvas = Canvas {
                pixels: image,
                scale,
                fonts: &fonts,
            };
            if host {
                let b = Backdrop {
                    pixels: &scene,
                    bounds: rect(0., 0., 128., 80.),
                    scale,
                    revision: 1,
                };
                let policy = HostMaterial {
                    mode: Refractive,
                    backdrop: Some(b),
                    reduced_transparency: false,
                };
                assert_eq!(
                    canvas.host_surface(FACE, 12., t.face, t, Layer::Button, policy),
                    Refractive
                );
            } else {
                canvas.surface(FACE, 12., t.face, t, Layer::Button);
            }
        };
        draw(&mut original, false);
        draw(&mut explicit, true);
        assert!(original.data() == explicit.data());
        explicit.fill(rgb(0x00ff00));
        draw(&mut explicit, true);
        for x in [44., 84.] {
            let sample = |s: &Surface| s.pixel((x * scale) as u32, (40. * scale) as u32).unwrap();
            assert_eq!(sample(&original), sample(&explicit));
        }
    }
}

#[test]
fn isolated_surfaces_are_local_to_the_renderer_and_respect_explicit_materials() {
    fn implicit(fonts: &Fonts, glass: bool, liquid: bool) -> Surface {
        let mut pixels = Surface::new(160, 100).unwrap();
        let mut p = Canvas {
            fonts,
            scale: 1.25,
            pixels: &mut pixels,
        };
        let t = Theme {
            glass,
            liquid,
            ..Theme::default()
        };
        p.surface(FACE, 12., t.face, t, Layer::Button);
        pixels
    }

    let mut fonts = Fonts::default();
    let frame = implicit(&fonts, true, true);
    assert!(fonts.cached_material_bytes() > 0);
    fonts.set_isolated_surfaces(true);
    assert_eq!(fonts.cached_material_bytes(), 0);

    let (_, translucent) = paint(&fonts, Translucent, None, false, 1.25);
    for liquid in [false, true] {
        let overlay = implicit(&fonts, true, liquid);
        assert!(overlay.data() == translucent.data());
        assert!(overlay.data() != frame.data());
    }
    assert_eq!(fonts.cached_material_bytes(), 0);
    let (_, opaque) = paint(&fonts, Solid, None, false, 1.25);
    assert!(implicit(&fonts, false, true).data() == opaque.data());
    assert!(implicit(&Fonts::default(), true, true).data() == frame.data());

    let mut art = Surface::new(80, 40).unwrap();
    art.fill(rgb(0x5d1030));
    let (effective, explicit) = paint(&fonts, Refractive, Some(snapshot(&art)), false, 1.25);
    assert_eq!(effective, Refractive);
    assert!(explicit.data() != translucent.data());
    fonts.set_isolated_surfaces(false);
    assert!(implicit(&fonts, true, true).data() == frame.data());
}

#[test]
fn primary_fill_retains_the_exact_ink_under_its_label() {
    let fonts = Fonts::default();
    for light in [true, false] {
        for accent in [0xff1744, 0x0080ff, 0x73ecbc] {
            for liquid in [true, false] {
                let mut t = Theme::new(light, accent);
                t.glass = true;
                t.liquid = liquid;
                let mut image = Surface::new(128, 80).unwrap();
                image.fill(rgb(t.paper));
                Canvas {
                    fonts: &fonts,
                    pixels: &mut image,
                    scale: 1.,
                }
                .surface(FACE, 12., t.accent, t, Layer::Solid);
                let pixel = image.pixel(64, 40).unwrap();
                assert_eq!(
                    [pixel.red(), pixel.green(), pixel.blue(), pixel.alpha()],
                    ((accent << 8) | 255).to_be_bytes()
                );
            }
        }
    }
}

#[test]
fn neutral_glass_has_a_single_continuous_lip_across_device_scales() {
    let fonts = Fonts::default();
    let t = Theme {
        glass: true,
        liquid: true,
        ..Theme::default()
    };
    for scale in [1., 1.25, 1.5, 1.75, 2.] {
        let w = (128. * scale) as u32;
        let h = (80. * scale) as u32;
        for dock in [false, true] {
            let mut image = Surface::new(w, h).unwrap();
            image.fill(rgb(0x303030));
            let mut canvas = Canvas {
                fonts: &fonts,
                pixels: &mut image,
                scale,
            };
            if dock {
                canvas.artwork_surface(FACE, 12., 0x303030, t);
            } else {
                canvas.surface(FACE, 12., 0x303030, t, Layer::Button);
            }
            for bottom in [false, true] {
                let y = (FACE.y * scale) as u32;
                let row = |j| if bottom { h - j - 1 } else { j };
                for x in (38. * scale) as u32..(90. * scale) as u32 {
                    let value = |j| image.pixel(x, row(j)).unwrap().red();
                    assert!(value(y) > value(h / 2) + 10);
                    for j in y + 1..h / 2 {
                        assert!(
                            value(j) <= value(j - 1) + 1,
                            "second rim at {x},{j} scale {scale}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn dock_bends_the_current_artwork_and_skips_retention() {
    let fonts = Fonts::default();
    let t = Theme {
        glass: true,
        liquid: true,
        ..Theme::default()
    };
    let render = |scale: f32, red: bool| {
        let mut pixels = Surface::new((128. * scale) as u32, (80. * scale) as u32).unwrap();
        pixels.fill(rgb(0x000030));
        let mut p = Canvas {
            fonts: &fonts,
            pixels: &mut pixels,
            scale,
        };
        // A hard horizon 10 logical pixels below the top of the dock.
        // Its reflected color should be visible inside the upper lip.
        p.round(
            rect(0., 30., 128., 28.),
            0.,
            if red { 0xb00010 } else { 0x0010b0 },
        );
        p.artwork_surface(FACE, 12., t.well, t);
        pixels
    };
    for scale in [1., 1.25, 1.5, 1.75, 2.] {
        let red = render(scale, true);
        let blue = render(scale, false);
        let at = |image: &Surface| {
            image
                .pixel((64. * scale) as u32, (22. * scale) as u32)
                .unwrap()
        };
        assert!(at(&red).red() > at(&red).blue() + 40);
        assert!(at(&blue).blue() > at(&blue).red() + 40);
        assert!(red.data() == render(scale, true).data());
    }
    assert_eq!(fonts.cached_material_bytes(), 0);
}

#[test]
fn sharp_dock_keeps_fine_detail_and_honors_the_host_material_policy() {
    let mut fonts = Fonts::default();
    let draw = |fonts: &Fonts, glass, liquid, dock| {
        let t = Theme {
            glass,
            liquid,
            ..Theme::default()
        };
        let mut pixels = Surface::new(240, 120).unwrap();
        let mut p = Canvas {
            pixels: &mut pixels,
            scale: 1.,
            fonts,
        };
        for y in 0..120 {
            p.round(
                rect(0., y as f32, 240., 1.),
                0.,
                if y % 2 == 0 { 0x121212 } else { 0x565656 },
            );
        }
        let r = rect(20., 20., 200., 80.);
        if dock {
            p.artwork_surface(r, 18., t.well, t);
        } else {
            p.surface(r, 18., t.well, t, Layer::Button);
        }
        pixels
    };
    let sharp = draw(&fonts, true, true, true);
    let stripe = |y| sharp.pixel(120, y).unwrap().red();
    assert!(stripe(61) > stripe(60) + 10);
    assert!(sharp.data() != draw(&fonts, true, true, false).data());
    for (glass, liquid) in [(false, true), (true, false)] {
        assert!(
            draw(&fonts, glass, liquid, true).data() == draw(&fonts, glass, liquid, false).data()
        );
    }
    fonts.set_isolated_surfaces(true);
    assert!(draw(&fonts, true, true, true).data() == draw(&fonts, true, false, false).data());
    assert_eq!(fonts.cached_material_bytes(), 0);
}
