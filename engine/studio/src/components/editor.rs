//! The Moonrise preset editor. Motion and effects can be judged together
//! before naming the result, even in a single column.
use super::*;

impl Components {
    pub(super) fn caption(p: &mut Canvas, mut x: f32, y: f32, label: &str, ink: Ink) {
        for ch in label.chars() {
            let letter = ch.to_ascii_uppercase();
            x = p.text(letter.encode_utf8(&mut [0; 4]), x, y, 12., Label, ink) + 1.8;
        }
    }

    pub(super) fn editor(
        &mut self,
        p: &mut Canvas,
        ui: &mut Controls,
        l: Layout,
        notice: Option<(Id, bool, f32)>,
    ) {
        let t = ui.theme;
        let x = l.left;
        let end = x + l.inner;
        let w = if l.mobile { l.inner } else { l.inner * 0.44 };
        let right = end - w;
        let (motion, metadata, effects) = if l.mobile {
            (254., 816., 599.)
        } else {
            (266., 266., 644.)
        };
        let heading = |p: &mut Canvas, left: f32, y: f32, title: &str| {
            let h = if l.mobile { 23. } else { 28. };
            moonrise::serif::title(p, rect(left, y - h / 2., 145., h), title, t.ink);
        };
        let couture = ui.couture();
        let field = |p: &mut Canvas, left, y, label: &str| {
            if couture {
                Self::caption(p, left, y, label, t.secondary);
            } else {
                p.text(label, left, y, 16., Body, t.ink);
            }
            rect(left, y + 17., w, 48.)
        };

        heading(p, x, motion, "Motion");
        let play = w.min(120.);
        self.play(p, ui, rect(x + w - play, motion - 22., play, 44.));
        // The mobile speed list opens downwards. Keep the slider outside
        // its footprint so a single gesture can dismiss it and start a drag.
        let (shapes, speeds) = if l.mobile {
            self.amplitude(p, ui, x, motion + 56., w);
            (
                field(p, x, motion + 136., "Waveform"),
                field(p, x, motion + 228., "Speed"),
            )
        } else {
            (
                field(p, x, motion + 63., "Waveform"),
                field(p, x, motion + 161., "Speed"),
            )
        };
        self.selectors(p, ui, shapes, speeds);
        if !l.mobile {
            self.amplitude(p, ui, x, motion + 261., w);
        } else {
            self.effect_controls(p, ui, rect(x, effects, l.inner, 0.), true);
        }

        heading(p, right, metadata, "Preset");
        self.favorite_button(p, ui, rect(end - 44., metadata - 22., 44., 44.));
        let offset = if l.mobile { 56. } else { 63. };
        let name = field(p, right, metadata + offset, "Name");
        let tag = field(
            p,
            right,
            metadata + offset + if l.mobile { 92. } else { 98. },
            "Tag",
        );
        self.details(p, ui, name, tag);
        let y = tag.bottom() + if l.mobile { 23. } else { 31. };
        let (width, height) = if couture {
            (w - 100., if l.mobile { 56. } else { 64. })
        } else {
            ((w - 100.).min(196.), 48.)
        };
        let copy = rect(right, y, width, height);
        self.copy_button(p, ui, copy, notice, false);
        Self::reset(p, ui, rect(end - 90., copy.cy() - 24., 90., 48.));

        if !l.mobile {
            self.effect_controls(p, ui, rect(x, effects, l.inner, 0.), false);
        }
        self.menus(p, ui, shapes, speeds);
    }

    fn effect_controls(&mut self, p: &mut Canvas, ui: &mut Controls, r: Rect, mobile: bool) {
        let t = ui.theme;
        // Match the capital height of Motion after allowing for the descenders.
        let h = if mobile { 30. } else { 36. };
        moonrise::serif::title(p, rect(r.x, r.y - h / 2. + 3., 130., h), "Effects", t.ink);
        let labels = ["Mirror wave", "Fade edges", "Show trail"];
        let preview_width = if mobile { 142. } else { 166. };
        let check_width = if mobile {
            r.w
        } else {
            (r.w - preview_width) / 3.
        };
        // Distribute complete label/switch pairs, keeping the outer edges
        // aligned even when the editor has room to spread out.
        let widths = if ui.couture() && !mobile {
            labels.map(|label| p.width(label, 16., Body) + 20. + 60.)
        } else {
            [r.w; 3]
        };
        let gutter = (r.w - widths.iter().sum::<f32>()).max(0.) / 2.;
        let mut left = r.x;
        let row = r.y + if mobile { 28. } else { 32. };
        let button = rect(
            r.right() - preview_width,
            if mobile || ui.couture() {
                r.y - 22.
            } else {
                row
            },
            preview_width,
            44.,
        );
        if mobile {
            self.effect_button(p, ui, button);
        }
        for (i, label) in labels.into_iter().enumerate() {
            let (x, y) = if mobile {
                (r.x, row + i as f32 * 44.)
            } else {
                (r.x + i as f32 * check_width, row)
            };
            if ui.couture() {
                let hit = rect(left, y, widths[i], 44.);
                if !mobile {
                    left += widths[i] + gutter;
                }
                p.text(label, hit.x, hit.cy(), 16., Body, t.ink);
                ui.couture_switch(p, CHECK + i as Id, hit, label, self.flags[i]);
                continue;
            }
            ui.checkbox(
                p,
                CHECK + i as Id,
                rect(x, y, check_width - 5., 44.),
                label,
                self.flags[i],
            );
        }
        if !mobile {
            self.effect_button(p, ui, button);
        }
    }

    fn effect_button(&mut self, p: &mut Canvas, ui: &mut Controls, r: Rect) {
        let t = ui.theme;
        let face = ui.keycap(p, PREVIEW, r, "Preview effects", false, ui.feel.release);
        let size = t.design.size(15.);
        let width = p.width("Preview", size, Label);
        let wave_width = face.w - width - 42.;
        let progress = self.effect_progress(ui);
        Self::trace(
            p,
            t,
            rect(face.x + 15., face.cy() - 13., wave_width, 26.),
            [0, 1, 2].map(|i| u8::from(self.shape == i) as f32),
            self.flags.map(|on| u8::from(on) as f32),
            progress,
            100.,
        );
        p.text(
            "Preview",
            face.right() - width - 15.,
            face.cy(),
            size,
            Label,
            t.ink,
        );
    }
}

#[test]
fn preview_returns_to_rest_and_play_keeps_the_visible_phase() {
    let mut scene = Studio::default();
    scene.show_moonrise_library(0);
    scene.show_components();
    scene.resize_viewport(390., 844., 1.);
    scene.render(1.);
    let wave = |scene: &Studio| {
        let stride = scene.image.width() as usize * 4;
        scene.image.data()[149 * stride..211 * stride].to_vec()
    };
    let idle = wave(&scene);
    scene.apply(Action::Activate(PREVIEW));
    assert!(scene.render(0.25));
    assert_ne!(idle, wave(&scene));
    scene.render(1.);
    assert_eq!(idle, wave(&scene));
    scene.apply(Action::Activate(PREVIEW));
    scene.render(0.25);
    let mid = wave(&scene);
    scene.apply(Action::Activate(PREVIEW));
    scene.render(0.);
    assert_eq!(mid, wave(&scene));
    scene.apply(Action::Activate(START));
    scene.render(0.);
    assert_eq!(mid, wave(&scene));
}

#[test]
fn groups_keep_keyboard_order_after_reflow() {
    let mut scene = Studio::default();
    scene.show_moonrise_library(0);
    scene.show_components();
    scene.set_os_reduce(true);
    for width in [300., 390., 779., 780., 950., 1280.] {
        scene.resize_viewport(width, 844., 1.);
        scene.render(1.);
        let order = if scene.layout.mobile {
            [
                START,
                AMP,
                SHAPE,
                SPEED,
                PREVIEW,
                CHECK,
                CHECK + 1,
                CHECK + 2,
                LOVE,
                NAME,
                TAG,
                CLONE,
                RESTORE,
            ]
        } else {
            [
                START,
                SHAPE,
                SPEED,
                AMP,
                LOVE,
                NAME,
                TAG,
                CLONE,
                RESTORE,
                CHECK,
                CHECK + 1,
                CHECK + 2,
                PREVIEW,
            ]
        };
        scene.ui.focus = Some(START);
        for id in order {
            assert_eq!(scene.ui.focus, Some(id));
            let hit = scene.ui.hit(id).unwrap().rect;
            assert!(hit.x >= 0. && hit.right() <= width && hit.bottom() <= scene.layout.height);
            assert!(scene
                .ui
                .hits
                .iter()
                .all(|other| other.id == id || !other.rect.contains(hit.cx(), hit.cy())));
            scene.ui.tab(false);
        }
    }
}

#[test]
fn couture_effect_rows_and_amplitude_edit_the_preset() {
    for width in [300., 780., 1280.] {
        let mut scene = Studio::default();
        scene.show_moonrise_library(0);
        scene.show_components();
        scene.ui.set_couture(true);
        scene.resize_viewport(width, 1200., 1.);
        scene.render(1.);
        let slider = scene.ui.hit(AMP).unwrap().rect;
        scene.pointer(1, slider.x + slider.w * 0.31, slider.cy());
        scene.pointer(2, slider.x + slider.w * 0.31, slider.cy());
        assert_eq!(scene.components.amplitude, 31.);
        for i in 0..3 {
            let prior = scene.components.flags[i];
            let hit = scene.ui.hit(CHECK + i as Id).unwrap();
            assert_eq!(hit.role, Role::Toggle(prior));
            let row = hit.rect;
            scene.pointer(1, row.x + 12., row.cy());
            scene.pointer(2, row.x + 12., row.cy());
            assert_ne!(scene.components.flags[i], prior);
            scene.render(1.);
        }
    }
}
