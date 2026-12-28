//! A single tabbed sidebar for reviewing clips while both waveform lanes stay visible.
use super::*;

use forma_engine::media::PlayerLayout;

impl Cutroom {
    pub(crate) fn player_layout(&self, l: Layout) -> Option<PlayerLayout> {
        if !self.visible
            || !self.player_first
            || self.gallery.visible
            || self.mixer
            || self.inspecting
            || self.cinema
        {
            return None;
        }
        PlayerLayout::fit(rect(0., 0., l.width, l.height))
    }
}

impl Reel {
    pub(crate) fn player_title(&self, ui: &mut Controls, p: &mut Canvas, l: Layout, mid: f32) {
        let t = ui.theme;
        let x = l.left + 135.;
        let end = p.text(&title(self.current), x, mid, 20., Display, t.ink);
        p.text("24 fps", end + 22., mid, 14., Body, t.secondary);
        media_action(
            ui,
            p,
            FAVORITE,
            rect(end + 90., mid - 19., 38., 38.),
            Item::new("Star current clip", Glyph::Favorite),
            Some(self.stars.contains(&self.current)),
        );
        media_action(
            ui,
            p,
            CINEMA,
            rect(l.left + l.inner - 317., mid - 19., 38., 38.),
            Item::new("Cinema mode", SCREEN),
            None,
        );
    }

    pub(super) fn player_workspace(
        &mut self,
        ui: &mut Controls,
        p: &mut Canvas,
        plan: PlayerLayout,
        field: &mut TextField,
    ) -> f32 {
        self.picture(ui, p, plan.video, false);
        let side = plan.sidebar;
        let x = side.x;
        let tab = self.room.panels.mobile;
        for (i, (id, name)) in TABS.iter().enumerate() {
            ui.choice(
                p,
                *id,
                rect(x, side.y - 2., side.w, 40.).column(i, 3, 4.),
                name,
                tab == *id,
                ChoiceStyle::Tab,
            );
        }
        let mut body = rect(x, side.y + 48., side.w, side.h - 48.);
        // Preview already includes its own output meter and export action.
        if tab != MONITOR {
            body.h -= 70.;
        }
        self.panel(ui, p, tab, body, field);
        if tab != MONITOR {
            ui.compact_button(
                p,
                EXPORT,
                rect(x, side.bottom() - 44., side.w, 44.),
                "Export WAV",
                Some(Glyph::Download),
                ButtonStyle::Primary,
            );
        }
        self.transport
            .controls(ui, p, PLAY, plan.transport, self.sequence(), FPS);
        plan.timeline.y
    }
}
