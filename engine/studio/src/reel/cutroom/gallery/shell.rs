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
        p.text("Scenes", r.x + 12., r.y, 14., Label, ui.theme.secondary);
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
        self.frames.draw(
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
        p.text("In editor", r.x, y - 21., 14., Label, t.secondary);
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
        let prefs = self.room.gallery.prefs;
        p.text("Library", x, 161., 19., Label, t.ink);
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
        p.text("Editor", x, y, 19., Label, t.ink);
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
            p.text("Preview", left, 161., 19., Label, t.ink);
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
