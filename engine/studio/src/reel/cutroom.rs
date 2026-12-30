//! Cutroom composes the Reel editor with a compact browser and preview inspector.
use super::*;
mod gallery;
pub use gallery::*;
mod export;
mod files;
mod layout;
mod mixer;
mod player;
pub use export::*;

pub const MIXER: Id = 817;
pub use files::FIND;
use forma_engine::media::{media_action, timecode};
pub use layout::*;
use FontStyle::*;

pub const CINEMA: Id = 853;
pub const SCREEN: Glyph = Glyph::Cinema;
pub const FILES: Id = 680;
pub const MONITOR: Id = 681;
pub const ASPECT: Id = 682;
pub const GUIDES: Id = 685;
pub const CLOCK: Id = 686;
pub const FAVORITE: Id = 687;
pub const RESET: Id = 688;
pub const MENU: Id = 690;
pub const OPEN: Id = 691;
pub const REPLAY: Id = 692;
pub const SAVE: Id = 693;
pub const MIX: Id = 694;
pub const MORE: Id = 15000;
pub const LAST_MORE: Id = MORE + COUNT - 1;

struct Transfer {
    file: Id,
    start: (f32, f32),
    at: Option<(f32, f32)>,
}
#[derive(Default)]
pub struct Cutroom {
    pub visible: bool,
    pub mixer: bool,
    pub cinema: bool,
    player_first: bool,
    pub gallery: Gallery,
    pub inspecting: bool,
    pub(super) export: export::Export,
    pub overlay: Overlays,
    anchor: Rect,
    pub(super) bounds: Rect,
    target: Id,
    transfer: Option<Transfer>,
    pub panels: Panels,
    pub(super) files: files::Index,
    aspect: usize,
    pub(super) guides: bool,
    pub(super) clock: bool,
}

/// Keep the display face to a single title and the one action that
/// commits an output. The inspector values and clip list stay in body type.
fn clip_heading(
    p: &mut Canvas,
    name: &str,
    x: f32,
    mid: f32,
    cap: f32,
    room: f32,
    ink: Ink,
) -> f32 {
    let width = p.couture_width(name, cap).min(room.max(1.));
    p.couture_text(rect(x, mid - cap * 0.5, width, cap), name, ink);
    x + width
}

fn export_button(ui: &mut Controls, p: &mut Canvas, area: Rect) {
    if ui.couture() {
        ui.action_button(
            p,
            EXPORT,
            area,
            Item::new("Export WAV", Glyph::Download),
            true,
            None,
        );
    } else {
        ui.compact_button(
            p,
            EXPORT,
            area,
            "Export WAV",
            Some(Glyph::Download),
            ButtonStyle::Primary,
        );
    }
}

impl Studio {
    pub fn show_cutroom(&mut self) {
        self.enter_cutroom(false)
    }

    /// Open with a tabbed inspector on the right and a full-width timeline.
    pub fn show_player(&mut self) {
        self.enter_cutroom(true)
    }

    fn enter_cutroom(&mut self, player_first: bool) {
        self.reel.room.player_first = player_first;
        self.show_reel();
        self.arrive_at_player();
        self.reel.room.visible = true;
        self.reel.modifiers(false, false);
        self.reel.filter();
        if self.layout.width > 0. {
            self.resize(self.layout.width, self.scale)
        }
    }

    pub(crate) fn arrive_at_player(&mut self) {
        Transport::arrive(&mut self.ui, PLAY);
    }

    pub fn context(&mut self, x: f32, y: f32) -> bool {
        if self.commands_open() || self.picker {
            return false;
        }
        if !self.reel.room.visible {
            return self.components.postcards.context(&mut self.ui, x, y);
        }
        let Some(hit) = self.ui.hits.iter().find(|h| h.rect.contains(x, y)) else {
            return false;
        };
        let file = match hit.id {
            CLIP..=LAST_CLIP => hit.id - CLIP,
            MORE..=LAST_MORE => hit.id - MORE,
            files::FIRST..=files::LAST => hit.id - files::FIRST,
            _ => return false,
        };
        let origin = hit.id;
        self.reel
            .clip_menu(&mut self.ui, file, rect(x, y, 0., 0.), origin);
        true
    }
}

impl Reel {
    pub(super) fn transfer_clip(&mut self, ui: &mut Controls, phase: u8, x: f32, y: f32) -> bool {
        if phase == 3
            || !(self.room.panels.wide || (self.room.player_first && ui.hit(VIDEO).is_some()))
        {
            self.room.transfer = None;
            return false;
        }
        if phase == 1 {
            self.room.transfer = ui
                .hits
                .iter()
                .find(|h| h.rect.contains(x, y) && h.state.enabled())
                .and_then(|h| {
                    let file = match h.id {
                        CLIP..=LAST_CLIP => h.id - CLIP,
                        files::FIRST..=files::LAST => h.id - files::FIRST,
                        _ => return None,
                    };
                    Some(Transfer {
                        file,
                        start: (x, y),
                        at: None,
                    })
                });
        }
        let Some(drag) = &mut self.room.transfer else {
            return false;
        };
        let moved = drag.at.is_some() || (x - drag.start.0).hypot(y - drag.start.1) > 6.;
        if moved {
            drag.at = Some((x, y));
            ui.cancel_pointer();
        }
        if phase == 2 {
            let file = drag.file;
            self.room.transfer = None;
            if moved && ui.hit(VIDEO).is_some_and(|h| h.rect.contains(x, y)) {
                self.open_clip(file)
            }
        }
        moved
    }
    pub(crate) fn open_clip(&mut self, file: Id) {
        if !self.order.contains(&file) {
            self.saved = false;
            self.filter()
        }
        self.modifiers(false, false);
        self.choose(file);
        if let Some(i) = self.order.iter().position(|&id| id == file) {
            self.grid.reveal(i)
        }
    }

    pub(super) fn star_label(&self, file: Id) -> &'static str {
        if self.stars.contains(&file) {
            "Unstar clip"
        } else {
            "Star clip"
        }
    }
    fn star_clip(&mut self, file: Id) {
        if !self.stars.insert(file) {
            self.stars.remove(&file);
        }
        if self.saved {
            self.filter()
        }
    }
    fn clip_menu(&mut self, ui: &mut Controls, file: Id, anchor: Rect, origin: Id) {
        self.pause();
        self.timeline.cancel();
        self.room.anchor = anchor;
        self.room.target = file;
        ui.focus = Some(if origin >= files::FIRST {
            origin
        } else {
            MORE + file
        });
        self.room.overlay.open(ui, MENU, OPEN);
    }

    pub(crate) fn room_action(&mut self, ui: &mut Controls, action: Action) -> bool {
        if !self.room.visible {
            return false;
        }
        let Action::Activate(id) = action else {
            let Action::Set(id, value) = action else {
                unreachable!()
            };
            return self.room.overlay.top().is_some() || self.room.panels.dock.resize(id, value);
        };
        if self.room.inspecting && !self.room.gallery.visible && self.room.output_action(ui, id) {
            return true;
        }
        if self.room.overlay.top().is_some() {
            if !(OPEN..=MIX).contains(&id) {
                return true;
            }
            self.room.overlay.close(ui);
            let file = self.room.target;
            if id == SAVE {
                self.star_clip(file);
                if self.saved && !self.room.gallery.visible {
                    ui.focus = Some(SAVED)
                }
                return true;
            }
            self.open_clip(file);
        }
        match id {
            _ if self.room.panel_action(ui, id) => (),
            ASPECT..=684 => self.room.aspect = (id - ASPECT) as usize,
            GUIDES => self.room.guides = !self.room.guides,
            CLOCK => self.room.clock = !self.room.clock,
            RESET => {
                self.room.aspect = 0;
                self.room.guides = false;
                self.room.clock = false;
            }
            FAVORITE => self.star_clip(self.current),
            MORE..=LAST_MORE => {
                if let Some(hit) = ui.hit(id) {
                    self.clip_menu(ui, id - MORE, hit.rect, id)
                }
            }
            OPEN => (),
            REPLAY => {
                self.apply(
                    Action::Set(SEEK, self.sequence().span().start as f32),
                    false,
                );
                self.apply(Action::Activate(PLAY), false);
            }
            MIX => self.apply(Action::Activate(EXPORT), false),
            CLIP..=LAST_CLIP => self.open_clip(id - CLIP),
            _ => return false,
        }
        true
    }

    pub(super) fn room_layout(&self, l: &mut Layout, height: f32) {
        l.mobile = l.width < 760.;
        l.inner = (l.width - if l.mobile { 32. } else { 64. }).min(1480.);
        l.left = (l.width - l.inner) * 0.5;
        if self.room.cinema {
            l.height = height.max(260.);
            return;
        }
        l.height = height.max(forma_engine::media::PlayerLayout::MIN_HEIGHT);
        if let Some(plan) = self.room.player_layout(*l) {
            l.left = plan.timeline.x;
            l.inner = plan.timeline.w;
            return;
        }
        let min = if self.room.gallery.visible {
            self.room.gallery.height(l)
        } else if self.room.inspecting {
            if l.mobile {
                980. + (l.inner * 0.48).clamp(128., 220.)
            } else {
                872.
            }
        } else if self.room.mixer {
            if l.mobile {
                (if l.inner >= 380. { 766. } else { 808. })
                    + ((l.inner * 0.39).min(180.) * 0.62).max(74.)
            } else {
                796.
            }
        } else if l.mobile {
            self.phone_height(l) + 940.
        } else {
            734.
        };
        l.height = height.max(min)
    }

    // A second dock must never take space needed for a full-height 16:9 picture.
    fn stage_width(l: Layout) -> f32 {
        ((l.height - 373.).clamp(361., 560.) - 106.) * 16. / 9.
    }
    pub(crate) fn two_panels(l: Layout) -> bool {
        l.width >= 1030. && l.inner >= Self::stage_width(l) + 2. * (222. + 24.)
    }

    fn cinema_view(&mut self, ui: &mut Controls, p: &mut Canvas, l: Layout) {
        ui.hits.clear();
        p.pixels.fill(rgb(0x000000));
        let space = l.height - 66.;
        let w = l.width.min(space * 16. / 9.);
        let h = w * 9. / 16.;
        let b = rect((l.width - w) / 2., (space - h) / 2., w, h);
        self.frames
            .draw_player(p, b, self.current, self.transport.frame(), 0.);
        ui.register(VIDEO, b, "Toggle playback", Role::Button);
        ui.describe(VIDEO, title(self.current));
        let bar = rect(
            (l.width - 510.).max(24.) / 2.,
            l.height - 55.,
            (l.width - 24.).min(510.),
            44.,
        );
        self.transport
            .controls(ui, p, PLAY, bar, self.sequence(), FPS);
        let narrow = l.width < 790.;
        ui.compact_button(
            p,
            CINEMA,
            if narrow {
                rect(l.width - 49., 10., 39., 39.)
            } else {
                rect(l.width - 140., bar.y + 3., 124., 38.)
            },
            "Exit cinema",
            Some(Glyph::Close),
            if narrow {
                ButtonStyle::Icon
            } else {
                ButtonStyle::Secondary
            },
        );
    }

    fn phone_height(&self, l: &Layout) -> f32 {
        if self.room.player_first {
            l.inner * 9. / 16.
        } else {
            (l.inner * 0.52).clamp(148., 320.)
        }
    }

    pub(super) fn room_paint(
        &mut self,
        ui: &mut Controls,
        p: &mut Canvas,
        l: Layout,
        view: Rect,
        dt: f32,
        field: &mut TextField,
    ) {
        if self.room.cinema {
            self.cinema_view(ui, p, l);
            return;
        }
        let player = self.room.player_layout(l);
        let wide = player.is_none() && Self::two_panels(l);
        let small = l.mobile;
        let w = l.inner;
        let top = 80.;
        let h = if small {
            self.phone_height(&l) + 106.
        } else {
            (l.height - 373.).clamp(361., 560.)
        };
        self.grid_area = Rect::default();
        self.room.files.bounds = Rect::default();
        if self.room.panels.wide != wide {
            self.room.cancel();
            self.room.panels.wide = wide;
        }
        if self.room.gallery.visible {
            self.gallery_paint(ui, p, l, field);
        } else {
            let y = if let Some(plan) = player {
                self.player_workspace(ui, p, plan, field)
            } else if self.room.inspecting {
                self.export_header(ui, p, l)
            } else if self.room.mixer {
                self.mixer_header(ui, p, l)
            } else if wide {
                let area = rect(l.left, top, w, h);
                let slots = self
                    .room
                    .panels
                    .dock
                    .show(ui, p, area, Self::stage_width(l), &TABS);
                self.monitor(ui, p, slots.center, false);
                for (id, panel) in slots.panels.into_iter().flatten() {
                    self.panel(ui, p, id, panel, field);
                }
                area.bottom() + 30.
            } else {
                let side = 222.;
                let preview = rect(l.left, top, if small { w } else { w - side - 20. }, h);
                self.monitor(ui, p, preview, small);
                let panel = if small {
                    rect(l.left, preview.bottom() + 12., w, 331.)
                } else {
                    rect(preview.right() + 20., top, side, h)
                };
                for (i, (id, name)) in TABS.iter().enumerate() {
                    ui.choice(
                        p,
                        *id,
                        rect(panel.x, panel.y, panel.w, 42.).column(i, 3, 4.),
                        name,
                        self.room.panels.mobile == *id,
                        ChoiceStyle::Tab,
                    );
                }
                self.panel(
                    ui,
                    p,
                    self.room.panels.mobile,
                    rect(panel.x, panel.y + 52., panel.w, panel.h - 52.),
                    field,
                );
                panel.bottom() + if small { 22. } else { 30. }
            };
            self.tracks(ui, p, rect(l.left, y, w, l.height - y), small, view);
            if (wide || player.is_some()) && !self.room.mixer {
                if wide {
                    self.room.panels.dock.drag_preview(ui, p, &TABS);
                }
                if let Some(Transfer {
                    file,
                    at: Some((x, y)),
                    ..
                }) = &self.room.transfer
                {
                    let t = ui.theme;
                    if let Some(h) = ui.hit(VIDEO) {
                        let ink = if h.rect.contains(*x, *y) {
                            t.accent
                        } else {
                            t.secondary
                        };
                        p.ring(h.rect, 20., 2., ink);
                    }
                    let card = rect(
                        (*x - 96.).clamp(l.left, l.left + w - 192.),
                        (*y - 66.).max(4.),
                        192.,
                        56.,
                    );
                    if ui.couture() {
                        p.round(card, 12., t.well);
                    } else {
                        p.surface(card, 15., t.well, t, Layer::Popup);
                    }
                    self.frames
                        .draw(p, rect(card.x + 8., card.y + 8., 60., 40.), *file, 0, 9.);
                    p.text(&title(*file), card.x + 78., card.cy(), 13., Label, t.ink);
                }
            }
        }
        if self.room.overlay.top() == Some(REVIEW_STARS) {
            self.review_stars(ui, p, view, dt);
        } else if self.room.overlay.top() == Some(LEVEL_MENU) {
            self.room.level_list(ui, p, view)
        } else if self.room.overlay.top().is_some() {
            self.room.overlay.isolate(ui);
            p.scrim(0, 0.22);
            let r = Overlays::place(view, self.room.anchor, 207., 164., 4.);
            self.room.bounds = r;
            ui.compact_menu(
                p,
                OPEN,
                r,
                &[
                    (Item::new("Open clip", Glyph::Open), "", false),
                    (Item::new("Play from start", Glyph::Restart), "", false),
                    (
                        Item::new(self.star_label(self.room.target), Glyph::Favorite),
                        "",
                        false,
                    ),
                    (Item::new("Open and export", Glyph::Download), "", false),
                ],
            );
            for id in OPEN..=MIX {
                ui.describe(id, title(self.room.target))
            }
        } else {
            self.tip.show(
                ui,
                p,
                view,
                &[
                    (
                        INSPECT,
                        if self.room.inspecting {
                            "Back to mixer"
                        } else {
                            "Export settings"
                        },
                    ),
                    (DEFAULTS, "Reset export settings"),
                    (MIXER, "Switch workspace · M"),
                    (LEFT, "Toggle left panel · ["),
                    (RIGHT, "Toggle right panel · ]"),
                    (RESTORE, "Reset workspace"),
                    (CINEMA, "Cinema mode · C"),
                    (GALLERY, "Clip library · V"),
                    (SAVED, "Starred clips only"),
                    (FAVORITE, "Star this clip"),
                    (RESET, "Reset preview"),
                    (SPLIT, "Split at playhead · S"),
                    (CUT, "Remove section · X"),
                    (UNDO, "Undo · Ctrl + Z"),
                    (REDO, "Redo · Ctrl + Shift + Z"),
                    (LOOP, "Loop · R"),
                    (PLAY, "Play / pause · Space"),
                    (CHANNELS, "Next pair of tracks"),
                    (SHIFT + self.channel as Id, "Drag to shift audio"),
                    (SHIFT + self.channel as Id + 1, "Drag to shift audio"),
                ],
            );
            self.toast.paint(ui, p, view, dt);
        }
    }
    fn panel(&mut self, ui: &mut Controls, p: &mut Canvas, id: Id, r: Rect, field: &mut TextField) {
        match id {
            INDEX => self.room.files.paint(ui, p, r, field, self.current),
            MONITOR => self.inspector(ui, p, r),
            _ => self.explorer(ui, p, r),
        }
    }
    fn explorer(&mut self, ui: &mut Controls, p: &mut Canvas, r: Rect) {
        self.grid_area = r;
        let t = ui.theme;
        let n = self.order.len();
        let range = self.grid.visible(n, 4);
        let x = r.x + 3.;
        let count = if self.saved {
            format!("{n} starred")
        } else {
            format!("{}–{} of {n}", range.start + 1, range.end)
        };
        if x + p.width(&count, 13., Body) < r.right() - 145. {
            p.text(&count, x, r.y + 20., 13., Body, t.secondary);
        }
        for (i, id, label, g, enabled) in [
            (4., GALLERY, "Clip library", Glyph::Grid, true),
            (3., SAVED, "Starred clips only", Glyph::Favorite, true),
            (2., BACK, "Previous clips", Glyph::Left, range.start > 0),
            (1., FORWARD, "Next clips", Glyph::Right, range.end < n),
        ] {
            ui.with_state(view::state(enabled), |ui| {
                media_action(
                    ui,
                    p,
                    id,
                    rect(r.right() - i * 36., r.y, 36., 38.),
                    Item::new(label, g),
                    (id == SAVED).then_some(self.saved),
                )
            });
        }
        if n == 0 {
            p.center("No starred clips", r, 16., Label, t.secondary);
            p.center(
                "Star a clip to keep it here.",
                rect(r.x, r.cy() + 10., r.w, 36.),
                14.,
                Body,
                t.secondary,
            );
            return;
        }
        let pitch = (r.h - 46.) / 4.;
        for (i, k) in range.enumerate() {
            let file = self.order[k];
            let name = title(file);
            let selected = file == self.current;
            let row = rect(r.x, r.y + 46. + i as f32 * pitch, r.w, pitch - 4.);
            let id = CLIP + file;
            let thumb_w = (r.w * 0.29).min((row.h - 12.) * 1.6).min(110.);
            let thumb = rect(
                row.x + 7.,
                row.cy() - thumb_w * 0.31,
                thumb_w,
                thumb_w * 0.62,
            );
            ui.register(
                id,
                rect(row.x, row.y, row.w - 35., row.h),
                &name,
                Role::Choice(selected),
            );
            let h = ui.hover_amount(id);
            let a = ui.selection_amount(id, selected);
            if a + h > 0.005 {
                if ui.couture() {
                    let light = 0.078 * a + 0.035 * h;
                    p.round(row, 11., mix(t.paper, t.ink, light));
                } else {
                    p.round(row, 14., mix(t.paper, t.accent, 0.13 * a + 0.045 * h));
                }
            }
            self.frames.draw(p, thumb, file, 91, 9.);
            let tx = thumb.right() + 11.;
            let color = if ui.couture() {
                t.ink
            } else {
                mix(t.ink, t.accent, a)
            };
            let size = 15f32.min((row.right() - tx - 36.) * 15. / p.width(&name, 15., Label));
            p.text(&name, tx, row.cy() - 9., size, Label, color);
            let frames = if selected {
                self.sequence().len()
            } else {
                self.edits
                    .get(&file)
                    .map_or(FRAMES, |e| e.value().seq.len())
            };
            let duration = format!("{:.2} s", frames as f32 / FPS as f32);
            // The marker takes the hand-off between clips while the
            // duration and thumbnail stay anchored, even on a reversal.
            let duration_x = if ui.couture() {
                if a > 0.005 {
                    p.dot(tx + 4., row.cy() + 11., 3.5 * a, mix(t.ink, t.accent, a));
                }
                tx + 14.
            } else {
                tx
            };
            let x = p.text(
                &duration,
                duration_x,
                row.cy() + 11.,
                13.,
                Body,
                t.secondary,
            );
            let star = self.stars.contains(&file);
            if star {
                p.glyph(Glyph::Favorite, x + 14., row.cy() + 11., 11., t.accent)
            }
            ui.describe(
                id,
                format!("{duration}{}", if star { ", starred" } else { "" }),
            );
            media_action(
                ui,
                p,
                MORE + file,
                rect(row.right() - 35., row.y, 35., row.h),
                Item::new(&format!("Actions for {name}"), Glyph::More),
                None,
            );
        }
    }

    fn monitor(&mut self, ui: &mut Controls, p: &mut Canvas, r: Rect, small: bool) {
        let t = ui.theme;
        let name = title(self.current);
        let end = if ui.couture() {
            clip_heading(
                p,
                &name,
                r.x,
                r.y + 18.,
                if small { 23. } else { 27. },
                r.w - 96.,
                t.ink,
            )
        } else {
            let size = 28f32.min((r.w - 96.) * 28. / p.width(&name, 28., Display));
            let end = p.text(&name, r.x, r.y + 18., size, Display, t.ink);
            p.pixel(end + 5., r.y + 18. + size * 0.24, size * 0.15, t.accent);
            end
        };
        if r.right() - end > 168. {
            p.text("24 fps", end + 24., r.y + 20., 14., Body, t.secondary);
        }
        media_action(
            ui,
            p,
            FAVORITE,
            rect(r.right() - 38., r.y, 38., 38.),
            Item::new("Star current clip", Glyph::Favorite),
            Some(self.stars.contains(&self.current)),
        );
        media_action(
            ui,
            p,
            CINEMA,
            rect(r.right() - 80., r.y, 38., 38.),
            Item::new("Cinema mode", SCREEN),
            None,
        );
        let area = rect(r.x, r.y + 48., r.w, r.h - 106.);
        self.picture(ui, p, area, small);
        self.transport.controls(
            ui,
            p,
            PLAY,
            rect(r.x, r.bottom() - 46., r.w, 46.),
            self.sequence(),
            FPS,
        );
    }

    fn picture(&mut self, ui: &mut Controls, p: &mut Canvas, area: Rect, small: bool) {
        let t = ui.theme;
        let aspect = self.room.aspect;
        let ratio = match aspect {
            1 => 16. / 9.,
            2 => 1.,
            _ => area.w / area.h,
        };
        let w = ui
            .animate(VIDEO, 5, area.w.min(area.h * ratio), Spring::new(460., 43.))
            .clamp(1., area.w);
        let h = ui
            .animate(VIDEO, 6, area.h.min(area.w / ratio), Spring::new(460., 43.))
            .clamp(1., area.h);
        let b = rect(area.cx() - w * 0.5, area.cy() - h * 0.5, w, h);
        let frame = self.transport.frame();
        ui.register(VIDEO, area, "Toggle playback", Role::Button);
        ui.describe(VIDEO, title(self.current));
        self.frames.draw_player(
            p,
            b,
            self.current,
            frame,
            if ui.couture() {
                10.
            } else {
                t.design.radius(if small { 14. } else { 20. })
            },
        );
        self.paint_monitor_marks(p, b, t, ui.couture());
    }

    fn monitor_marks(&self, p: &mut Canvas, b: Rect, t: Theme) {
        self.paint_monitor_marks(p, b, t, false);
    }

    fn paint_monitor_marks(&self, p: &mut Canvas, b: Rect, t: Theme, couture: bool) {
        let (w, h, frame) = (b.w, b.h, self.transport.frame());
        if self.room.guides {
            for i in [1., 2.] {
                let x = b.x + w * i / 3.;
                let y = b.y + h * i / 3.;
                p.line(&[(x, b.y), (x, b.bottom())], 1., 0xfaf8ef);
                p.line(&[(b.x, y), (b.right(), y)], 1., 0xfaf8ef);
            }
        }
        if self.room.clock {
            let time = rect(b.x + 12., b.y + 12., 88., 29.);
            if couture {
                p.round(time, 7., t.paper);
            } else {
                p.surface(time, 10., t.well, t, Layer::Popup);
            }
            p.center(&timecode(frame, FPS), time, 14., Label, t.ink)
        }
    }

    fn inspector(&mut self, ui: &mut Controls, p: &mut Canvas, r: Rect) {
        let t = ui.theme;
        let y = r.y;
        let h = r.h;
        p.text(
            if ui.couture() {
                "Aspect ratio"
            } else {
                "Frame"
            },
            r.x,
            y + 13.,
            15.,
            Label,
            t.secondary,
        );
        media_action(
            ui,
            p,
            RESET,
            rect(r.right() - 35., y - 4., 35., 34.),
            Item::new("Reset preview", Glyph::Reset),
            None,
        );
        ui.segments(
            p,
            ASPECT,
            rect(r.x, y + 33., r.w, 42.),
            &["Fit", "16:9", "1:1"],
            Some(self.room.aspect),
        );
        let dy = ((h - 193.) / 2.).min(60.);
        let inset = if ui.couture() {
            p.round(rect(r.x, y + 86., r.w, 2. * dy), 12., t.well);
            12.
        } else {
            0.
        };
        ui.toggle(
            p,
            GUIDES,
            rect(r.x + inset, y + 86., r.w - 2. * inset, dy),
            "Grid lines",
            self.room.guides,
        );
        ui.toggle(
            p,
            CLOCK,
            rect(r.x + inset, y + 86. + dy, r.w - 2. * inset, dy),
            "Timecode",
            self.room.clock,
        );
        self.mix_output(ui, p, r, false)
    }

    fn mix_output(&mut self, ui: &mut Controls, p: &mut Canvas, r: Rect, compact: bool) {
        let t = ui.theme;
        let sound = self
            .sound
            .get_or_insert_with(|| sound::Sound::new(self.current));
        let peak = sound.peak(self.active.value(), self.transport.frame());
        let db = 20. * peak.log10();
        let label = if peak == 0. {
            "Silent".to_string()
        } else {
            format!("{db:.1} dBFS")
        };
        let inline = compact && r.w >= 380.;
        let meter_y = r.bottom()
            - if inline {
                29.
            } else if compact {
                74.
            } else {
                88.
            };
        let meter_width = if inline { r.w - 204. } else { r.w };
        p.text("Mix peak", r.x, meter_y, 14., Label, t.secondary);
        p.text(
            &label,
            r.x + meter_width - p.width(&label, 14., Body),
            meter_y,
            14.,
            Body,
            t.ink,
        );
        let level = ((db + 48.) / 48.).clamp(0., 1.);
        if ui.couture() {
            // Reserve saturated color for the peak, not the entire meter.
            let meter = rect(r.x, meter_y + 15., meter_width, 9.);
            let active = (level * 32.).ceil() as usize;
            for i in 0..32 {
                let ink = if i >= active {
                    t.rail
                } else if i + 1 == active {
                    t.accent
                } else {
                    t.ink
                };
                p.round(meter.column(i, 32, 2.), 1., ink);
            }
        } else {
            p.level_meter(rect(r.x, meter_y + 14., meter_width, 14.), level, t);
        }
        let label = format!(
            "WAV · 24 kHz · {:.2} s",
            self.sequence().len() as f32 / FPS as f32
        );
        if compact {
            let b = rect(
                if inline { r.right() - 184. } else { r.x },
                r.bottom() - 34.,
                if inline { 142. } else { r.w - 42. },
                34.,
            );
            export_button(ui, p, b);
            ui.compact_button(
                p,
                INSPECT,
                rect(r.right() - 34., b.y, 34., 34.),
                "Export settings",
                Some(Glyph::Filter),
                ButtonStyle::Icon,
            );
        } else {
            export_button(ui, p, rect(r.x, r.bottom() - 45., r.w, 45.));
        }
        ui.describe(EXPORT, label)
    }
}
