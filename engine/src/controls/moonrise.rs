//! Additional painting only. Registration, hit geometry, drag capture and
//! keyboard behavior stay in the standard controls.
use super::*;
use crate::tokens;

mod tide;

impl Controls {
    /// Separate the visible contour from the input bounds. Only one outline
    /// can be visible, and the hit may be removed by a modal later this frame.
    pub fn moonrise_focus(&mut self, id: Id, r: Rect, natural_radius: f32) {
        if self.moonrise && self.focus == Some(id) && r.w > 0. && r.h > 0. {
            self.focus_shape = Some((id, r, natural_radius));
        }
    }

    pub(super) fn moonrise_key(
        &mut self,
        p: &mut Canvas,
        id: Id,
        face: Rect,
        primary: bool,
        hover: f32,
        pressure: f32,
    ) {
        let t = self.theme;
        let radius = t.design.radius((face.w.min(face.h) * 0.22).min(12.));
        let color = if primary {
            mix(t.ink, t.paper, 0.085 * pressure)
        } else {
            mix(t.paper, t.ink, 0.077 + hover * 0.04 + pressure * 0.045)
        };
        // Long action buttons carry a single fold of satin on commit.
        // Keyboard caps and icon-only controls have their own feedback.
        if (primary || !self.couture()) && face.w > 1.65 * face.h && face.h > 0. && self.playful() {
            let time = self.release_age(id) / 0.34;
            if time < 1. && !self.pressed(id) {
                use tiny_skia::{
                    FillRule, GradientStop, LinearGradient, Paint, Point, SpreadMode, Transform,
                };
                let x = face.x + (face.w + face.h) * (time * (1.38 - 0.38 * time)) - face.h * 0.5;
                let width = (0.46 * face.w).min(2.5 * face.h);
                let energy = (time * (1. - time) * 4.).sqrt();
                let stop = |at, ink, strength| {
                    GradientStop::new(at, crate::rgb(mix(color, ink, strength * energy)))
                };
                let stops = vec![
                    stop(0., color, 0.),
                    stop(0.36, t.accent, if primary { 0.21 } else { 0.24 }),
                    stop(0.48, t.paper, if primary { 0.12 } else { 0. }),
                    stop(0.54, if primary { t.ink } else { t.accent }, 0.18),
                    stop(
                        0.61,
                        if primary { 0xffffff } else { t.ink },
                        if primary && crate::contrast(t.ink, 0) > 5. {
                            1.
                        } else {
                            0.25
                        },
                    ),
                    stop(0.74, t.accent, 0.08),
                    stop(1., color, 0.),
                ];
                if let Some(shader) = LinearGradient::new(
                    Point::from_xy(x - width * 0.5, face.cy() - width * 0.18),
                    Point::from_xy(x + width * 0.5, face.cy() + width * 0.18),
                    stops,
                    SpreadMode::Pad,
                    Transform::identity(),
                ) {
                    p.pixels.fill_path(
                        &crate::paint::path(face, radius),
                        &Paint {
                            shader,
                            ..Paint::default()
                        },
                        FillRule::Winding,
                        Transform::from_scale(p.scale, p.scale),
                        None,
                    );
                    return;
                }
            }
        }
        p.round(face, radius, color);
    }

    pub(super) fn moonrise_switch(
        &mut self,
        p: &mut Canvas,
        id: Id,
        r: Rect,
        label: &str,
        icon: Option<Glyph>,
        f: f32,
    ) {
        let t = self.theme;
        let hover = self.hover_amount(id);
        let u = f.clamp(0., 1.);
        let h = if icon.is_some() { 28. } else { 22. };
        // The circular thumb travels the same 24 px as pointer capture.
        let well = rect(r.right() - h - 24., r.cy() - h * 0.5, h + 24., h);
        self.moonrise_focus(id, well, h * 0.5);
        let rail = mix(t.rail, t.ink, hover * 0.08);
        let wake = if self.playful() {
            u - self.animate(id, 3, u, Spring::new(390., 34.)).clamp(0., 1.)
        } else {
            self.motion.insert((id, 3), Motion::at(u));
            0.
        };
        tide::paint(p, well, rail, t.accent, u, wake);

        if !label.is_empty() && well.x > r.x + 8. {
            let size = t.design.body();
            let fit = ((well.x - r.x - 8.) / p.width(label, size, Body).max(1.)).min(1.);
            p.text(label, r.x, r.cy(), size * fit, Body, t.ink);
        }
        let x = well.x + h * 0.5 + 24. * u;
        // Keep the ivory pearl continuous through a light/dark crossing.
        // On pale rails and accents a dark keyline supplies its silhouette.
        let fill = 0xfffaf3;
        let radius = h * 0.5 - 2.5;
        if crate::contrast(fill, t.rail).min(crate::contrast(fill, t.accent))
            < tokens::CONTROL_CONTRAST
        {
            p.dot(x, r.cy(), radius + 1., 0x170e16);
        }
        p.dot(x, r.cy(), radius, fill);
        if let Some(mark) = icon {
            let ink = tokens::readable(t.paper, fill, tokens::CONTROL_CONTRAST);
            p.moonrise_glyph(mark, x, r.cy(), 14., ink);
        }
    }

    // Change the light at the selected position. Nothing crosses the
    // intervening options, even on a jump from the first to the last.
    pub(super) fn moonrise_segments(
        &mut self,
        p: &mut Canvas,
        first: Id,
        r: Rect,
        labels: &[&str],
        icons: &[Glyph],
        selected: Option<usize>,
    ) {
        let t = self.theme;
        let slot = (r.w - 10.) / labels.len() as f32;
        let tray = mix(t.paper, t.ink, 0.055);
        p.round(r, t.design.radius(11.), tray);
        let playful = self.playful();
        let selected_face = mix(tray, t.ink, if t.dark() { 0.14 } else { 0.12 });
        let offset = if icons.is_empty() { 0. } else { 22. };
        let mut size = t.design.size(if r.h <= 38. { 14. } else { 17. });
        let room = (slot - offset - 6.).max(1.);
        for label in labels {
            size = size.min(room / p.width(label, 1., Body).max(0.01));
        }
        for (i, label) in labels.iter().enumerate() {
            let id = first + i as Id;
            let cell = rect(r.x + 5. + slot * i as f32, r.y + 2., slot, r.h - 4.);
            let on = selected == Some(i);
            self.register(id, cell, label, Role::Choice(on));
            self.moonrise_focus(id, cell.inset(2.), 7.);
            // The incoming face alone catches the light. Derive the
            // highlight from approach velocity so an interrupted reversal
            // never flashes, even when no time has elapsed between inputs.
            let goal = u8::from(on) as f32;
            let (m, seen) = self
                .selections
                .entry(id)
                .or_insert((Motion::at(goal), true));
            *seen = true;
            self.moving |= m.advance(goal, Spring::new(3600., 120.), self.dt, self.reduced);
            let weight = m.value.clamp(0., 1.);
            let light = if playful {
                (m.velocity / 22.).clamp(0., 1.)
            } else {
                0.
            };
            let hover = self.hover_amount(id);
            let face = mix(mix(tray, selected_face, weight), t.accent, 0.31 * light);
            if weight > 0.001 {
                let inset = if self.playful() {
                    2. * (1. - weight)
                } else {
                    0.
                };
                p.round(cell.inset(2. + inset), t.design.radius(7.), face);
            }
            let ink = tokens::readable(
                mix(t.secondary, t.ink, weight.max(0.65 * hover)),
                face,
                tokens::TEXT_CONTRAST,
            );
            if let Some(&glyph) = icons.get(i) {
                let w = p.width(label, size, Body) + offset;
                let mark = tokens::readable(
                    mix(mix(ink, t.accent, weight.powi(3)), t.ink, light),
                    face,
                    tokens::CONTROL_CONTRAST,
                );
                p.moonrise_glyph(
                    glyph,
                    cell.cx() - w / 2. + 7.,
                    cell.cy(),
                    16. + 1.4 * light,
                    mark,
                );
            }
            p.center(label, cell.shift(offset * 0.5, 0.), size, Body, ink);
        }
    }
}

#[test]
fn opt_in_preserves_slider_capture_keyboard_step_and_quiet_rest() {
    let mut ui = Controls::default();
    assert!(!ui.moonrise());
    ui.theme.glass = true;
    ui.theme.liquid = true;
    let fonts = crate::Fonts::default();
    let mut image = crate::Surface::new(240, 56).unwrap();
    let mut draw = |ui: &mut Controls, value, dt| {
        let mut p = Canvas {
            pixels: &mut image,
            scale: 1.,
            fonts: &fonts,
        };
        p.pixels.fill(crate::rgb(ui.theme.paper));
        ui.begin(dt);
        ui.slider(
            &mut p,
            5,
            rect(7., 8., 226., 40.),
            "Level",
            (0., 100.),
            value,
        );
        ui.finish(&mut p);
    };
    draw(&mut ui, 50., 1.);
    assert_eq!(ui.pointer(1, 120., 28.), Some(Action::Set(5, 50.)));
    ui.set_moonrise(true);
    draw(&mut ui, 50., 0.04);
    assert_eq!(ui.pointer(2, 170., 28.), Some(Action::Set(5, 75.)));
    draw(&mut ui, 75., 1.);
    assert_eq!(ui.focus, Some(5));
    assert_eq!(ui.step(5, -1), Some(Action::Set(5, 74.)));
    draw(&mut ui, 75., 1.);
    assert!(!ui.moving);
}

#[test]
fn focus_contours_clear_neighboring_text_and_histogram_data() {
    let mut ui = Controls::default();
    ui.set_moonrise(true);
    let fonts = crate::Fonts::default();
    let mut image = crate::Surface::new(280, 150).unwrap();
    let mut p = Canvas {
        pixels: &mut image,
        fonts: &fonts,
        scale: 1.,
    };
    ui.begin(0.);
    ui.focus = Some(1);
    let r = rect(10., 33., 260., 44.);
    ui.precise_slider(&mut p, 1, r, "Amplitude", (0., 100.), 74.);
    let (_, cue, _) = ui.focus_shape.unwrap();
    let padding = tokens::FOCUS_OFFSET + tokens::FOCUS_WIDTH * 0.5;
    assert!(cue.y - padding > r.y + 4.);
    assert_eq!(ui.hit(1).unwrap().rect, r);
    ui.finish(&mut p);
    ui.begin(0.);
    assert!(ui.focus_shape.is_none());
    let histogram = r.shift(0., 48.);
    ui.scale_slider(
        &mut p,
        1,
        histogram,
        "Bins",
        crate::ScaleTrack::Histogram(&[1., 0.6]),
        0,
    );
    let (_, cue, _) = ui.focus_shape.unwrap();
    assert!(cue.y - padding < histogram.cy() - 50.);
    assert!(cue.bottom() + padding > histogram.cy() + 12.);
    let hit = ui.hit(1).unwrap().rect;
    assert_eq!(hit.y, histogram.cy() - 50.);
    assert_eq!(hit.bottom(), histogram.bottom());
    ui.finish(&mut p);
}

#[test]
fn moonrise_release_keeps_neighbor_legends_still() {
    let mut ui = Controls::default();
    ui.set_moonrise(true);
    let fonts = crate::Fonts::default();
    let mut image = crate::Surface::new(320, 84).unwrap();
    let mut sample = |ui: &mut Controls, dt| {
        let mut p = Canvas {
            pixels: &mut image,
            fonts: &fonts,
            scale: 1.,
        };
        ui.begin(dt);
        p.pixels.fill(crate::rgb(ui.theme.paper));
        ui.key_row(
            &mut p,
            1,
            rect(4., 2., 312., 80.),
            &["A", "S", "D", "F"],
            KeyStyle::default(),
        );
        ui.finish(&mut p);
        p.pixels.data().to_vec()
    };
    let rest = sample(&mut ui, 1.);
    ui.illuminate(3);
    let ripple = sample(&mut ui, 0.18);
    assert_ne!(rest, ripple);
    for id in [1, 2, 4] {
        let cap = ui.hit(id).unwrap().rect;
        for y in 18..67 {
            let start = (y * 320 + cap.cx() as usize - 18) * 4;
            assert_eq!(rest[start..start + 144], ripple[start..start + 144]);
        }
    }
    ui.reduced = true;
    assert_eq!(rest, sample(&mut ui, 0.01));
}

#[test]
fn moonrise_hairline_seeks_close_to_value_and_histogram_captures_visible_bars() {
    let mut ui = Controls::default();
    ui.set_moonrise(true);
    let fonts = crate::Fonts::default();
    let mut image = crate::Surface::new(280, 120).unwrap();
    let mut p = Canvas {
        pixels: &mut image,
        fonts: &fonts,
        scale: 1.,
    };
    let r = rect(10., 46., 226., 44.);
    ui.begin(0.);
    ui.precise_slider(&mut p, 1, r, "Level", (0., 100.), 50.);
    ui.finish(&mut p);
    assert_eq!(
        ui.pointer(1, r.cx() + 8., r.cy()),
        Some(Action::Set(1, 54.))
    );
    assert_eq!(ui.pointer(0, r.right(), 0.), Some(Action::Set(1, 100.)));
    assert_eq!(ui.pointer(2, 0., 0.), Some(Action::Set(1, 0.)));
    ui.begin(0.);
    ui.scale_slider(
        &mut p,
        2,
        r,
        "Bins",
        crate::ScaleTrack::Histogram(&[1., 0.6, 0.7]),
        1,
    );
    ui.finish(&mut p);
    assert_eq!(
        ui.pointer(1, r.x + 13., r.cy() - 48.),
        Some(Action::Set(2, 0.))
    );
    assert_eq!(ui.pointer(2, r.right(), r.cy()), Some(Action::Set(2, 2.)));
    ui.begin(0.);
    ui.scale_slider(&mut p, 3, r, "Stops", crate::ScaleTrack::Steps(5), 1);
    ui.finish(&mut p);
    assert_eq!(
        ui.pointer(1, r.right() - 13., r.cy()),
        Some(Action::Set(3, 4.))
    );
    ui.begin(1. / 120.);
    ui.scale_slider(&mut p, 3, r, "Stops", crate::ScaleTrack::Steps(5), 4);
    ui.finish(&mut p);
    assert_eq!(ui.motion[&(3, 2)].value, 1.);
    assert_eq!(ui.step(3, -1), Some(Action::Set(3, 3.)));
}

#[test]
fn moonrise_selection_has_no_instantaneous_flash_on_retarget_or_reversal() {
    let mut ui = Controls::default();
    ui.set_moonrise(true);
    ui.theme.glass = true;
    ui.theme.liquid = true;
    let fonts = crate::Fonts::default();
    let mut image = crate::Surface::new(320, 84).unwrap();
    let mut frame = |dt, index| {
        let mut p = Canvas {
            pixels: &mut image,
            fonts: &fonts,
            scale: 1.,
        };
        ui.begin(dt);
        p.pixels.fill(crate::rgb(ui.theme.paper));
        ui.segments(
            &mut p,
            1,
            rect(4., 8., 312., 60.),
            &["First", "Last"],
            Some(index),
        );
        ui.finish(&mut p);
        p.pixels.data().to_vec()
    };
    let before = frame(1., 0);
    assert!(frame(0., 1) == before);
    let partway = frame(0.048, 1);
    assert!(partway != before);
    assert!(frame(0., 0) == partway);
    assert!(frame(1., 0) == before);
}

#[test]
fn segment_selection_changes_in_place_without_crossing_other_options() {
    let mut ui = Controls::default();
    ui.set_moonrise(true);
    let mut pixels = crate::Surface::new(340, 70).unwrap();
    let fonts = crate::Fonts::default();
    for light in [false, true] {
        ui.theme = Theme::new(light, if light { 0x5036C5 } else { 0xff1744 });
        let mut render = |ui: &mut Controls, index, dt| {
            let mut p = Canvas {
                pixels: &mut pixels,
                scale: 1.,
                fonts: &fonts,
            };
            ui.begin(dt);
            p.pixels.fill(tiny_skia::Color::TRANSPARENT);
            ui.segments(
                &mut p,
                1,
                rect(10., 9., 320., 52.),
                &["Soft", "Snap", "Bounce"],
                Some(index),
            );
            ui.finish(&mut p);
            // Sample the middle option, including its label and lower edge,
            // throughout a rapid series of jumps between both outer cells.
            let middle = p
                .pixels
                .clone_rect(tiny_skia::IntRect::from_xywh(119, 9, 102, 52).unwrap())
                .unwrap();
            let left = p.pixels.pixel(30, 20).unwrap();
            let right = p.pixels.pixel(308, 20).unwrap();
            (middle, left, right)
        };
        ui.reduced = false;
        let (middle, selected, unselected) = render(&mut ui, 0, 1.);
        assert_ne!(selected, unselected);
        for i in [2, 0, 2] {
            for _ in 0..6 {
                assert!(render(&mut ui, i, 1. / 120.).0.data() == middle.data());
            }
        }
        ui.reduced = true;
        let (_, left, right) = render(&mut ui, 2, 0.);
        assert_eq!((left, right), (unselected, selected));
        assert!(!ui.moving);
    }
}

#[test]
fn action_sheen_requires_a_commit_and_fades_back_to_the_flat_face() {
    let fonts = crate::Fonts::default();
    let mut surface = crate::Surface::new(220, 64).unwrap();
    let mut draw = |ui: &mut Controls, dt| {
        let mut p = Canvas {
            pixels: &mut surface,
            scale: 1.,
            fonts: &fonts,
        };
        ui.begin(dt);
        p.pixels.fill(crate::rgb(ui.theme.paper));
        ui.button(&mut p, 13, rect(10., 10., 200., 44.), "Copy");
        ui.finish(&mut p);
        p.pixels.data().to_vec()
    };
    for light in [false, true] {
        let mut ui = Controls::default();
        ui.set_moonrise(true);
        ui.theme = Theme::new(light, 0x8970ff);
        let idle = draw(&mut ui, 1.);
        ui.pointer(1, 70., 31.);
        draw(&mut ui, 0.12);
        assert!(ui.pointer(2, 5., 5.).is_none());
        assert!(!ui.waves.contains_key(&13));
        assert!(idle == draw(&mut ui, 1.));
        ui.key(13, true);
        draw(&mut ui, 0.12);
        assert_eq!(ui.key(13, false), Some(Action::Activate(13)));
        let sheen = draw(&mut ui, 0.15);
        assert!(ui.waves.contains_key(&13));
        assert!(sheen
            .chunks_exact(4)
            .skip(220 * 28 + 40)
            .take(48)
            .any(|p| p != &idle[(220 * 28 + 40) * 4..(220 * 28 + 41) * 4]));
        assert!(idle == draw(&mut ui, 1.));
        ui.reduced = true;
        draw(&mut ui, 0.);
        ui.key(13, true);
        ui.key(13, false);
        assert!(idle == draw(&mut ui, 0.12));
        assert!(!ui.moving);
    }
}

#[test]
fn scroll_tile_focus_moves_with_the_control() {
    let mut ui = Controls::default();
    ui.set_couture(true);
    let fonts = crate::Fonts::default();
    let mut image = crate::Surface::new(420, 230).unwrap();
    let mut p = Canvas {
        pixels: &mut image,
        fonts: &fonts,
        scale: 1.,
    };
    let mut list = crate::ScrollArea::default();
    ui.begin(0.);
    ui.focus = Some(17);
    list.show(
        &mut ui,
        &mut p,
        rect(120., 70., 270., 100.),
        150.,
        |ui, p, r| {
            ui.precise_slider(
                p,
                17,
                rect(r.x + 5., r.y + 16., 220., 44.),
                "Level",
                (0., 100.),
                65.,
            );
        },
    );
    let (_, cue, _) = ui.focus_shape.unwrap();
    let hit = ui.hit(17).unwrap().rect;
    assert!((cue.cx() - hit.cx()).abs() < 1.);
    assert!(hit.contains(cue.cx(), cue.cy()));
}
