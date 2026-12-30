use super::*;

pub const PREFERENCES: Id = 840;
pub const SCENES: Id = 841;
pub(super) const LAST_SCENE: Id = SCENES + 3;
pub const SCRUB: Id = 845;
pub const DURATION: Id = 846;
pub const CORNERS: Id = 847;
pub const SIZE: Id = 848;
pub(super) const LARGE: Id = SIZE + 1;
pub(super) const RETURN: Id = 850;
const PREVIEW: Id = 851;
pub(super) const OVERVIEW: Id = 852;
const PLACES: [(&str, Glyph); 4] = [
    ("Coast", Glyph::Sunset),
    ("City", Glyph::City),
    ("Forest", Glyph::Pine),
    ("Balloons", Glyph::Balloon),
];

#[derive(Clone, Copy, Default)]
pub(super) struct Preferences {
    pub open: bool,
    pub still: bool,
    pub no_time: bool,
    pub corners: bool,
    pub large: bool,
}

impl Gallery {
    pub(super) fn heading(
        &self,
        ui: &mut Controls,
        p: &mut Canvas,
        label: &str,
        x: f32,
        width: f32,
    ) {
        let t = ui.theme;
        // Hold the baseline through interrupted navigation. Only the newly
        // selected destination receives the short ink-to-ivory reveal.
        let destination = if self.prefs.open {
            6
        } else if let Some(scene) = self.scene {
            2 + scene
        } else {
            u32::from(self.starred)
        };
        let mut arrival = 1.;
        for i in 0..7 {
            let active = i == destination;
            let position = ui.animate(
                GALLERY,
                64 + i as u8,
                u8::from(active) as f32,
                Spring::new(410., 39.),
            );
            if active {
                arrival = position;
            }
        }
        let h = if width < 185. { 30. } else { 38. };
        let ink = tokens::readable(t.accent, t.paper, tokens::CONTROL_CONTRAST);
        p.couture_reveal(rect(x, 99. - h * 0.5, width, h), label, t.ink, ink, arrival);
    }

    pub(super) fn caption(p: &mut Canvas, label: &str, mut x: f32, y: f32, ink: Ink) {
        for c in label.chars() {
            x = p.text(
                c.to_ascii_uppercase().encode_utf8(&mut [0; 4]),
                x,
                y,
                12.,
                Body,
                ink,
            ) + 1.8;
        }
    }

    pub(super) fn rail(l: &Layout) -> f32 {
        if l.inner >= 1060. {
            (l.inner * 0.19).min(248.)
        } else {
            0.
        }
    }
    pub(super) fn place(&self) -> Option<&'static str> {
        self.scene.map(|n| PLACES[n as usize].0)
    }
    fn places(&self, ui: &mut Controls, p: &mut Canvas, r: Rect) {
        if ui.couture() {
            Self::caption(p, "Scenes", r.x + 12., r.y, ui.theme.secondary);
        } else {
            p.text("Scenes", r.x + 12., r.y, 14., Label, ui.theme.secondary);
        }
        for (i, (name, glyph)) in PLACES.iter().copied().enumerate() {
            let index = i as Id;
            ui.navigation_row(
                p,
                SCENES + index,
                rect(r.x, r.y + 20. + 44. * i as f32, r.w, 41.),
                Item::new(name, glyph),
                self.scene == Some(index) && !self.prefs.open,
                None,
            );
        }
    }
}

impl Reel {
    pub(super) fn gallery_rail(&mut self, ui: &mut Controls, p: &mut Canvas, l: Layout) {
        let t = ui.theme;
        let x = l.left - 8.;
        let w = Gallery::rail(&l) - 24.;
        let g = &self.room.gallery;
        for (i, id, label, icon, n, selected) in [
            (
                0.,
                ALL_CLIPS,
                "All clips",
                Glyph::Grid,
                COUNT as usize,
                !g.starred && g.scene.is_none(),
            ),
            (
                1.,
                STARRED,
                "Starred",
                forma_engine::media::FAVORITE_STAR,
                self.stars.len(),
                g.starred,
            ),
        ] {
            ui.navigation_row(
                p,
                id,
                rect(x, 78. + 44. * i, w, 41.),
                Item::new(label, icon),
                !g.prefs.open && selected,
                Some(n),
            );
        }
        g.places(ui, p, rect(x, 199., w, 200.));
        ui.navigation_row(
            p,
            PREFERENCES,
            rect(x, 420., w, 41.),
            Item::new("Settings", SETTINGS_ICON),
            g.prefs.open,
            None,
        );
        let y = 506.;
        let r = rect(x + 10., y, w - 20., (w - 20.) * 0.5625);
        let name = title(self.current);
        ui.register(RETURN, r, "Return to editor", Role::Button);
        ui.describe(RETURN, &name);
        self.frames.draw_player(
            p,
            r,
            self.current,
            self.transport.frame(),
            t.design.radius(12.),
        );
        self.monitor_marks(p, r, t);
        let h = ui.hover_amount(RETURN);
        if h > 0.01 {
            p.ring(
                r.inset(-2.),
                t.design.radius(14.),
                1.5,
                mix(t.paper, t.accent, h),
            );
        }
        if ui.couture() {
            Gallery::caption(p, "In editor", r.x, y - 21., t.secondary);
        } else {
            p.text("In editor", r.x, y - 21., 14., Label, t.secondary);
        }
        p.text(&name, r.x, r.bottom() + 19., 15., Label, t.ink);
    }

    pub(super) fn gallery_settings(&mut self, ui: &mut Controls, p: &mut Canvas, l: Layout) {
        let t = ui.theme;
        let rail = Gallery::rail(&l);
        let x = l.left + rail;
        let wide = l.inner - rail >= 770.;
        let total = l.inner - rail;
        let width = if wide { total * 0.57 } else { total };
        let end = x + total;
        if ui.couture() {
            self.room
                .gallery
                .heading(ui, p, "Settings", x, total - 124.);
            ui.action_button(
                p,
                OVERVIEW,
                rect(end - 106., 80., 106., 38.),
                Item::new("Done", Glyph::Done),
                true,
                None,
            );
        } else {
            let at = p.text(
                "Settings",
                x,
                99.,
                if width < 340. { 28. } else { 34. },
                Display,
                t.ink,
            );
            p.pixel(at + 7., 108., 5., t.accent);
            ui.compact_button(
                p,
                OVERVIEW,
                rect(end - 94., 81., 94., 36.),
                "Done",
                Some(Glyph::Done),
                ButtonStyle::Secondary,
            );
        }
        let couture = ui.couture();
        let section = |p: &mut Canvas, label: &str, left: f32, cy: f32| {
            if couture {
                Gallery::caption(p, label, left, cy, t.ink);
            } else {
                p.text(label, left, cy, 19., Label, t.ink);
            }
        };
        let prefs = self.room.gallery.prefs;
        section(p, "Library", x, 161.);
        let gap = if width < 365. { 12. } else { 18. };
        let inner = width - 2. * gap;
        let stacked = inner < 350.;
        let row = if stacked { 90. } else { 65. };
        let box1 = rect(x, 187., width, 3. * 59. + row + 16.);
        p.round(box1, t.design.radius(17.), mix(t.paper, t.ink, 0.055));
        for (i, id, label, value) in [
            (0., SCRUB, "Hover previews", !prefs.still),
            (1., DURATION, "Clip durations", !prefs.no_time),
            (2., CORNERS, "Always show actions", prefs.corners),
        ] {
            ui.toggle(
                p,
                id,
                rect(x + gap, 198. + 59. * i, inner, 52.),
                label,
                value,
            );
        }
        let y = 198. + 3. * 59.;
        p.text(
            "Thumbnail size",
            x + gap,
            y + if stacked { 13. } else { 26. },
            16.,
            Body,
            t.ink,
        );
        let choice = if stacked {
            rect(x + gap, y + 36., inner, 36.)
        } else {
            rect(x + width - gap - 198., y + 8., 198., 36.)
        };
        ui.segments(
            p,
            SIZE,
            choice,
            &["Auto", "Large"],
            Some(prefs.large as usize),
        );
        let y = box1.bottom() + 45.;
        section(p, "Editor", x, y);
        p.round(
            rect(x, y + 25., width, 130.),
            t.design.radius(17.),
            mix(t.paper, t.ink, 0.055),
        );
        for (i, id, name, on) in [
            (0., GUIDES, "Grid lines", self.room.guides),
            (1., CLOCK, "Frame timecode", self.room.clock),
        ] {
            ui.toggle(
                p,
                id,
                rect(x + gap, y + 37. + i * 55., inner, 51.),
                name,
                on,
            );
        }
        if rail == 0. {
            self.room
                .gallery
                .places(ui, p, rect(x, y + 203., width, 200.));
        }
        if wide {
            // Same poster, scrub mapping and action targets as the library.
            let w = (total - width - 50.).min(420.);
            let left = x + width + (total - width - w) / 2.;
            section(p, "Preview", left, 161.);
            let b = rect(left, 187., w, w * 0.5625);
            let sample = self.current;
            self.gallery_card(ui, p, sample, false, b);
            let tag = rect(left, b.bottom() + 54., 164., 30.);
            ui.signal_face(
                p,
                PREVIEW,
                tag,
                if prefs.still {
                    Signal::Waiting
                } else {
                    Signal::Idle
                },
            );
            p.text(
                if prefs.still {
                    "Still thumbnail"
                } else {
                    "Hover to scrub"
                },
                tag.x + 36.,
                tag.cy(),
                14.,
                Label,
                t.ink,
            );
        }
    }
}
