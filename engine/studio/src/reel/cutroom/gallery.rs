//! An independent selection over the editor's clip IDs. Browsing and hovering
//! never exchange the active edit, seek its transport or start the audio device.
use super::*;
mod shell;
pub use shell::*;

pub const REVIEW_STARS: Id = 854;
pub const KEEP_STARS: Id = 855;
pub const REMOVE_STARS: Id = 856;
pub const UNDO_STARS: Id = 857;
pub const GALLERY: Id = 831;
pub const SEARCH_CLIPS: Id = 832;
pub const ALL_CLIPS: Id = 833;
pub const STARRED: Id = 834;
pub const BULK: Id = 835;
pub const DESELECT: Id = 836;
const CLEAR_SEARCH: Id = 837;
const RESET_SEARCH: Id = 838;
pub const SHOW_ALL: Id = 839;
pub const PICK: Id = 30000;
const LAST_PICK: Id = PICK + COUNT - 1;
pub const CARD_STAR: Id = 35000;
const LAST_STAR: Id = CARD_STAR + COUNT - 1;

#[derive(Default)]
pub struct Gallery {
    pub visible: bool,
    grid: ClipGrid,
    order: Vec<Id>,
    starred: bool,
    scene: Option<Id>,
    prefs: Preferences,
    // Keep only the IDs whose value actually changed, including mixed selections.
    last_stars: Option<(bool, Vec<Id>)>,
    review_age: f32,
    query: String,
    pub(crate) cursor: Option<f32>,
}

impl Gallery {
    fn rebuild(&mut self, stars: &BTreeSet<Id>) {
        let q = self.query.trim().to_lowercase();
        self.order = (0..COUNT)
            .filter(|id| {
                (!self.starred || stars.contains(id))
                    && self.scene.is_none_or(|scene| id % 4 == scene)
                    && (q.is_empty() || title(*id).to_lowercase().contains(&q))
            })
            .collect();
        if self.starred {
            self.grid.retain_selection(|id| stars.contains(&id));
        }
    }
    pub fn selected(&self) -> &BTreeSet<Id> {
        self.grid.selected()
    }
    pub(crate) fn clear(&mut self) {
        self.grid.clear_selection();
    }
    fn bulk_add(&self, stars: &BTreeSet<Id>) -> bool {
        !self.selected().is_subset(stars)
    }
    fn capacity(&self, l: &Layout) -> usize {
        match l.inner - Self::rail(l) {
            w if w < 576. && !self.prefs.large => 24,
            w if w >= 576. && (w < 820. || self.prefs.large) => 9,
            _ => 8,
        }
    }
    fn geometry(&self, l: &Layout) -> Geometry {
        let n = self.order.len().min(self.capacity(l));
        let inner = l.inner - Self::rail(l);
        let cols = if inner >= 820. && !self.prefs.large {
            4
        } else if inner >= 576. || !self.prefs.large {
            3
        } else if inner >= 322. {
            2
        } else {
            1
        };
        let gap = if inner < 440. {
            10.
        } else if inner < 576. {
            14.
        } else {
            22.
        };
        let w = (inner - gap * (cols - 1) as f32) / cols as f32;
        let h = w * 0.5625;
        let top = if inner < 560. {
            239.
        } else if Self::rail(l) > 0. {
            154.
        } else {
            193.
        };
        let pitch = h + if w < 180. {
            66.
        } else if l.inner < 540. {
            52.
        } else {
            63.
        };
        let grouped =
            cols != 3 && self.scene.is_none() && !self.starred && self.query.trim().is_empty();
        let groups = if grouped { n.div_ceil(4) } else { 1 };
        let bottom = top + groups as f32 * 36. + n.div_ceil(cols) as f32 * pitch;
        Geometry {
            cols,
            gap,
            w,
            h,
            top,
            pitch,
            grouped,
            height: bottom.max(530.),
        }
    }
    pub(super) fn height(&self, l: &Layout) -> f32 {
        if self.prefs.open {
            if Self::rail(l) > 0. {
                720.
            } else {
                940.
            }
        } else {
            self.geometry(l)
                .height
                .max(if Self::rail(l) > 0. { 690. } else { 0. })
        }
    }
    pub fn settings_open(&self) -> bool {
        self.prefs.open
    }
}

struct Geometry {
    cols: usize,
    gap: f32,
    w: f32,
    h: f32,
    top: f32,
    pitch: f32,
    grouped: bool,
    height: f32,
}

impl Studio {
    fn toggle_gallery(&mut self) {
        self.ui.cancel();
        self.reel.pause();
        self.reel.room.cancel();
        self.reel.timeline.cancel();
        self.reel.toast.clear();
        self.reel.modifiers(false, false);
        let gallery = &mut self.reel.room.gallery;
        gallery.visible = !gallery.visible;
        gallery.last_stars = None;
        gallery.cursor = None;
        gallery.prefs.open = false;
        gallery.clear();
        if gallery.visible {
            gallery.rebuild(&self.reel.stars);
        }
        self.ui.focus = self.ui.focus.map(|_| GALLERY);
        self.resize(self.layout.width, self.scale);
        self.scroll = Some(0.);
    }
    pub(crate) fn gallery_search(&mut self) {
        let g = &mut self.reel.room.gallery;
        let q = self.components.gallery_filter.value();
        if g.visible && g.query != q {
            g.query = q.into();
            g.grid = ClipGrid::default();
            g.rebuild(&self.reel.stars);
            self.resize(self.layout.width, self.scale);
            self.scroll = Some(0.);
        }
    }
    pub(crate) fn gallery_open(&mut self, file: Id) {
        if self.reel.room.gallery.visible {
            self.toggle_gallery();
        }
        self.reel.room.mixer = false;
        self.reel.room.inspecting = false;
        self.reel.open_clip(file);
        self.arrive_at_player();
        self.resize(self.layout.width, self.scale);
        self.ui.focus = Some(PLAY);
        self.scroll = Some(0.);
    }
    pub(crate) fn submit_gallery(&mut self) {
        self.gallery_search();
        if let Some(&file) = self.reel.room.gallery.order.first() {
            self.gallery_open(file);
        }
    }
    pub(crate) fn gallery_action(&mut self, action: Action) -> bool {
        let Action::Activate(id) = action else {
            return false;
        };
        let modal = self.reel.room.overlay.top().is_some();
        if matches!(id, GALLERY | RETURN) && !modal {
            self.toggle_gallery();
            return true;
        }
        if !self.reel.room.gallery.visible {
            return false;
        }
        if self.reel.room.overlay.top() == Some(REVIEW_STARS) {
            if matches!(id, KEEP_STARS | REMOVE_STARS) {
                self.reel.room.overlay.close(&mut self.ui);
                if id == REMOVE_STARS {
                    self.commit_stars(false);
                }
            }
            return true;
        }
        if modal {
            // Leave browsing before dispatching. In particular, replay must
            // start only once and export must keep its completion feedback.
            if matches!(id, OPEN | REPLAY | MIX) {
                self.reel.room.gallery.visible = false;
                self.reel.room.gallery.prefs.open = false;
                self.reel.room.gallery.clear();
                self.reel.room.mixer = false;
                self.reel.room.inspecting = false;
                self.resize(self.layout.width, self.scale);
                self.scroll = Some(0.);
            }
            self.reel.room_action(&mut self.ui, action);
            if id == SAVE {
                self.reel.room.gallery.last_stars = None;
                self.reel.toast.clear();
                self.refresh_gallery();
            } else if !self.reel.room.gallery.visible {
                self.ui.focus = Some(PLAY);
            }
            return true;
        }
        let g = &mut self.reel.room.gallery;
        match id {
            PREFERENCES | OVERVIEW => {
                g.prefs.open = !g.prefs.open;
                g.cursor = None;
                g.clear();
                self.ui.cancel();
                self.ui.focus =
                    self.ui
                        .focus
                        .map(|_| if g.prefs.open { OVERVIEW } else { PREFERENCES });
                self.resize(self.layout.width, self.scale);
                self.scroll = Some(0.);
            }
            SCRUB => g.prefs.still = !g.prefs.still,
            DURATION => g.prefs.no_time = !g.prefs.no_time,
            CORNERS => g.prefs.corners = !g.prefs.corners,
            SIZE | LARGE => g.prefs.large = id == LARGE,
            SEARCH_CLIPS => self.ui.focus = Some(id),
            CLEAR_SEARCH | RESET_SEARCH => {
                let field = &mut self.components.gallery_filter;
                field.select(0, usize::MAX);
                field.replace("");
                self.ui.focus = Some(SEARCH_CLIPS);
                self.gallery_search();
            }
            ALL_CLIPS | STARRED | SHOW_ALL | SCENES..=LAST_SCENE => {
                g.prefs.open = false;
                g.scene = id.checked_sub(SCENES).filter(|v| *v < 4);
                if g.scene.is_some() && Gallery::rail(&self.layout) == 0. {
                    self.ui.focus = self.ui.focus.map(|_| PREFERENCES);
                }
                g.starred = id == STARRED;
                if id == SHOW_ALL {
                    self.ui.focus = self.ui.focus.map(|_| ALL_CLIPS);
                }
                g.grid = ClipGrid::default();
                self.refresh_gallery();
                self.scroll = Some(0.);
            }
            FORWARD | BACK => {
                g.grid.page(
                    if id == BACK { -1 } else { 1 },
                    g.order.len(),
                    g.capacity(&self.layout),
                );
                self.scroll = Some(0.);
            }
            DESELECT => g.clear(),
            CLIP..=LAST_CLIP | PICK..=LAST_PICK => {
                let check = id >= PICK;
                let file = id - if check { PICK } else { CLIP };
                let (shift, ctrl) = self.reel.modifiers;
                let was_settings = g.prefs.open;
                if was_settings {
                    if check || shift || ctrl {
                        g.prefs.open = false;
                        g.scene = None;
                        g.starred = false;
                        let field = &mut self.components.gallery_filter;
                        field.select(0, usize::MAX);
                        field.replace("");
                        g.query.clear();
                        g.grid = ClipGrid::default();
                        g.rebuild(&self.reel.stars);
                        g.grid.reveal(file as usize);
                    } else {
                        self.gallery_open(file);
                        return true;
                    }
                }
                if check || shift || ctrl || !g.selected().is_empty() {
                    if let Some(i) = g.order.iter().position(|k| *k == file) {
                        g.grid.select(&g.order, i, shift, ctrl || !shift);
                        if was_settings {
                            self.resize(self.layout.width, self.scale);
                            self.scroll = Some(0.);
                        }
                    }
                } else {
                    self.gallery_open(file);
                }
            }
            CARD_STAR..=LAST_STAR => {
                g.last_stars = None;
                self.reel.toast.clear();
                self.reel.star_clip(id - CARD_STAR);
                if self.reel.room.gallery.starred {
                    self.refresh_gallery();
                }
            }
            BULK if !g.selected().is_empty() => {
                let add = g.bulk_add(&self.reel.stars);
                if !add && g.selected().len() >= 3 {
                    g.review_age = 0.;
                    self.reel
                        .room
                        .overlay
                        .open(&mut self.ui, REVIEW_STARS, KEEP_STARS);
                } else {
                    self.commit_stars(add);
                }
            }
            UNDO_STARS
                if self.reel.toast.action_id() == Some(UNDO_STARS)
                    && self.ui.hit(UNDO_STARS).is_some() =>
            {
                if let Some((added, files)) = g.last_stars.take() {
                    for file in files {
                        if added {
                            self.reel.stars.remove(&file);
                        } else {
                            self.reel.stars.insert(file);
                        }
                    }
                    self.after_stars();
                    self.reel
                        .toast
                        .show_with(Feedback::Success, "Stars restored", None);
                }
            }
            _ => return false,
        }
        true
    }
    fn after_stars(&mut self) {
        if self.reel.saved {
            self.reel.filter();
        }
        self.refresh_gallery();
        if self.ui.focus.is_some() {
            let g = &self.reel.room.gallery;
            self.ui.focus = Some(if g.starred {
                STARRED
            } else if let Some(scene) = g.scene {
                if Gallery::rail(&self.layout) > 0. {
                    SCENES + scene
                } else {
                    PREFERENCES
                }
            } else {
                ALL_CLIPS
            });
        }
    }

    fn commit_stars(&mut self, add: bool) {
        let g = &mut self.reel.room.gallery;
        let mut changed = Vec::new();
        for &file in g.selected() {
            let edited = if add {
                self.reel.stars.insert(file)
            } else {
                self.reel.stars.remove(&file)
            };
            if edited {
                changed.push(file);
            }
        }
        let n = changed.len();
        g.last_stars = Some((add, changed));
        g.clear();
        self.after_stars();
        self.reel.toast.show(
            &format!(
                "{n} {} {}",
                if n == 1 { "clip" } else { "clips" },
                if add { "starred" } else { "unstarred" }
            ),
            Some((UNDO_STARS, "Undo")),
        );
    }
    fn refresh_gallery(&mut self) {
        let g = &mut self.reel.room.gallery;
        g.rebuild(&self.reel.stars);
        self.resize(self.layout.width, self.scale);
    }
}

impl Reel {
    pub(super) fn review_stars(&mut self, ui: &mut Controls, p: &mut Canvas, view: Rect, dt: f32) {
        self.room.overlay.isolate(ui);
        let g = &mut self.room.gallery;
        g.review_age += dt;
        let u = if ui.reduced {
            1.
        } else {
            (g.review_age / 0.21).min(1.)
        };
        ui.moving |= u < 1.;
        let t = ui.theme;
        let w = (view.w - 16.).min(392.);
        let r = rect(
            view.cx() - w / 2.,
            view.cy() - 86. + 9. * (1. - u).powi(3),
            w,
            172.,
        );
        self.room.bounds = r;
        if ui.couture() {
            // Keep the focus targets stationary throughout the appearance.
            let modal = rect(r.x, view.cy() - 97., w, 194.);
            self.room.bounds = modal;
            p.scrim(t.paper, 0.82 * u);
            p.reveal_popup(modal, u, |p| {
                ui.dialog(
                    p,
                    KEEP_STARS,
                    modal,
                    &format!("Unstar {} clips?", g.selected().len()),
                    "Your clips stay in the library.",
                    "Unstar",
                );
            });
            return;
        }
        p.scrim(0, 0.42 * u);
        p.surface(r, t.design.radius(21.), t.face, t, Layer::Popup);
        ui.feedback_mark(
            p,
            rect(r.x + 14., r.y + 17., 32., 32.),
            Feedback::Question,
            g.review_age,
        );
        let title = format!("Unstar {} clips?", g.selected().len());
        let size = 21f32.min(21. * (w - 72.) / p.width(&title, 21., Display));
        p.text(&title, r.x + 51., r.y + 33., size, Display, t.ink);
        p.text(
            "Your clips stay in the library.",
            r.x + 20.,
            r.y + 75.,
            15.,
            Body,
            t.secondary,
        );
        let buttons = rect(r.x + 16., r.bottom() - 58., r.w - 32., 42.);
        ui.compact_button(
            p,
            KEEP_STARS,
            buttons.column(0, 2, 9.),
            "Cancel",
            None,
            ButtonStyle::Secondary,
        );
        ui.describe(
            KEEP_STARS,
            format!("{title} Your clips stay in the library."),
        );
        ui.compact_button(
            p,
            REMOVE_STARS,
            buttons.column(1, 2, 9.),
            "Unstar",
            None,
            ButtonStyle::Primary,
        );
    }

    pub fn tracks_hover(&self, id: Id) -> bool {
        if self.room.gallery.visible {
            (CLIP..=LAST_CLIP).contains(&id)
        } else {
            self.timeline.tracks_hover(id)
        }
    }
    pub(super) fn gallery_paint(
        &mut self,
        ui: &mut Controls,
        p: &mut Canvas,
        l: Layout,
        field: &mut TextField,
    ) {
        let t = ui.theme;
        let rail = Gallery::rail(&l);
        if rail > 0. {
            self.gallery_rail(ui, p, l);
        }
        if self.room.gallery.prefs.open {
            self.gallery_settings(ui, p, l);
            return;
        }
        let (x, w, end) = (l.left + rail, l.inner - rail, l.left + l.inner);
        let narrow = w < 560.;
        let g = &self.room.gallery;
        let geo = g.geometry(&l);
        let n = g.order.len();
        let range = g.grid.visible(n, g.capacity(&l));
        let heading = g.place().unwrap_or(if g.starred && rail > 0. {
            "Starred"
        } else {
            "Clips"
        });
        let sw = if narrow { w } else { (w - 338.).min(276.) };
        let sx = if narrow {
            x
        } else {
            end - if rail > 0. { 124. } else { 172. } - sw
        };
        if ui.couture() {
            let room = if narrow { w - 166. } else { sx - x - 18. };
            g.heading(ui, p, heading, x, room);
        } else {
            let size = 34_f32.min(34. * (w - 170.) / p.width(heading, 34., Display));
            let title_end = p.text(heading, x, 99., size, Display, t.ink);
            p.pixel(title_end + 7., 108., 5., t.accent);
        }
        if rail == 0. {
            ui.compact_button(
                p,
                PREFERENCES,
                rect(end - 154., 81., 36., 36.),
                "Library settings",
                Some(SETTINGS_ICON),
                ButtonStyle::Icon,
            );
        }
        let sy = if narrow { 132. } else { 81. };
        let clear = !field.value().is_empty();
        ui.text_input(
            p,
            SEARCH_CLIPS,
            rect(sx, sy, sw - if clear { 38. } else { 0. }, 36.),
            Item::new("Search clips", Glyph::Search),
            field,
            false,
        );
        if clear {
            media_action(
                ui,
                p,
                CLEAR_SEARCH,
                rect(sx + sw - 36., sy, 36., 36.),
                Item::new("Clear search", Glyph::Close),
                None,
            );
        }
        ui.compact_button(
            p,
            GALLERY,
            rect(end - 106., 81., 106., 36.),
            if !self.room.mixer {
                "Editor"
            } else if self.room.inspecting {
                "Export"
            } else {
                "Mixer"
            },
            Some(Glyph::ArrowLeft),
            ButtonStyle::Secondary,
        );
        let y = if rail > 0. {
            geo.top - 9.
        } else {
            geo.top - 59.
        };
        let count = g.selected().len();
        let count_label = format!("{count} selected");
        if count == 0 && rail == 0. {
            ui.segments(
                p,
                ALL_CLIPS,
                rect(x, y, if narrow { 173. } else { 206. }, 36.),
                &["All clips", "Starred"],
                g.scene.is_none().then_some(g.starred as usize),
            );
        } else if count > 0 {
            let add = g.bulk_add(&self.stars);
            let bw = if w < 430. { 42. } else { 118. };
            p.text(
                &count_label,
                x,
                y + 18.,
                if narrow { 13. } else { 15. },
                Label,
                t.ink,
            );
            let left = x + if narrow { 96. } else { 124. };
            ui.compact_button(
                p,
                BULK,
                rect(left, y, bw, 36.),
                if add { "Star" } else { "Unstar" },
                Some(forma_engine::media::FAVORITE_STAR),
                if bw == 42. {
                    ButtonStyle::Icon
                } else {
                    ButtonStyle::Secondary
                },
            );
            media_action(
                ui,
                p,
                DESELECT,
                rect(left + bw + 4., y, 36., 36.),
                Item::new("Clear selection", Glyph::Close),
                None,
            );
        }
        if n > 0 {
            if w > 505. {
                let s = format!("{}–{} of {n}", range.start + 1, range.end);
                p.text(
                    &s,
                    end - 92. - p.width(&s, 14., Body),
                    y + 18.,
                    14.,
                    Body,
                    t.secondary,
                );
            }
            for (id, left, name, glyph, enabled) in [
                (
                    BACK,
                    end - 78.,
                    "Previous clips",
                    Glyph::Left,
                    range.start > 0,
                ),
                (
                    FORWARD,
                    end - 36.,
                    "Next clips",
                    Glyph::Right,
                    range.end < n,
                ),
            ] {
                ui.with_state(view::state(enabled), |ui| {
                    media_action(
                        ui,
                        p,
                        id,
                        rect(left, y, 36., 36.),
                        Item::new(name, glyph),
                        None,
                    )
                });
            }
        } else {
            let cy = geo.top + 98.;
            p.empty_clips(rect(x, cy - 40., w, 80.), t);
            let searching = !g.query.trim().is_empty();
            p.center(
                if searching {
                    "No matching clips"
                } else {
                    "No starred clips"
                },
                rect(x, cy + 54., w, 28.),
                22.,
                Display,
                t.ink,
            );
            p.center(
                if searching {
                    "Try a different title."
                } else {
                    "Star a clip to keep it here."
                },
                rect(x, cy + 86., w, 22.),
                15.,
                Body,
                t.secondary,
            );
            ui.compact_button(
                p,
                if searching { RESET_SEARCH } else { SHOW_ALL },
                rect(x + w / 2. - 76., cy + 129., 152., 36.),
                if searching {
                    "Reset search"
                } else {
                    "Show all clips"
                },
                None,
                ButtonStyle::Secondary,
            );
            return;
        }
        for (i, index) in range.enumerate() {
            let file = self.room.gallery.order[index];
            let row = i / geo.cols;
            let col = i % geo.cols;
            let group = if geo.grouped { i / 4 } else { 0 };
            let top = geo.top + row as f32 * geo.pitch + group as f32 * 36.;
            if (i == 0 && (rail == 0. || self.room.gallery.selected().is_empty()))
                || geo.grouped && i == 4
            {
                let day = if !geo.grouped {
                    if !self.room.gallery.starred && self.room.gallery.query.trim().is_empty() {
                        "All takes".into()
                    } else if self.room.gallery.starred {
                        "Starred clips".into()
                    } else {
                        "Search results".into()
                    }
                } else {
                    match file / 4 {
                        0 => "Today".into(),
                        1 => "Yesterday".into(),
                        d => format!("{d} days ago"),
                    }
                };
                if ui.couture() {
                    Gallery::caption(p, &day, x, top + 9., t.ink);
                } else {
                    p.text(&day, x, top + 9., 17., Label, t.ink);
                }
            }
            self.gallery_card(
                ui,
                p,
                file,
                l.mobile,
                rect(x + col as f32 * (geo.w + geo.gap), top + 36., geo.w, geo.h),
            );
        }
    }

    fn gallery_card(&mut self, ui: &mut Controls, p: &mut Canvas, file: Id, mobile: bool, b: Rect) {
        let g = &self.room.gallery;
        let t = ui.theme;
        let name = title(file);
        let chosen = g.selected().contains(&file);
        let starred = self.stars.contains(&file);
        let id = CLIP + file;
        ui.register(id, b, &name, Role::Choice(chosen));
        let compact = b.w < 180.;
        let radius = t.design.radius(if ui.couture() {
            8.
        } else if compact {
            9.
        } else {
            14.
        });
        let h = ui.hover_amount(id);
        let scrub = g
            .cursor
            .filter(|_| !g.prefs.still && ui.hover == Some(id) && self.room.overlay.top().is_none())
            .map(|x| ((x - b.x) / b.w).clamp(0., 1.));
        let seq = if self.current == file {
            Some(self.sequence())
        } else {
            self.edits.get(&file).map(|h| &h.value().seq)
        };
        let length = seq.map_or(FRAMES, Sequence::len);
        let fraction = scrub.unwrap_or(0.13 + ((file * 43) % 76) as f32 / 100.);
        let at = (fraction * (length - 1) as f32).round() as u32;
        let frame = seq.map_or(at, |seq| seq.source(at));
        self.frames.draw(p, b, file, frame, radius);
        // A gallery pick is independent of the clip playing in the sidebar.
        let emphasis = ui.selection_amount(PICK + file, chosen);
        let couture = ui.couture();
        let accent = tokens::readable(t.accent, t.paper, tokens::CONTROL_CONTRAST);
        if couture && emphasis > 0.001 {
            p.ring(
                b.inset(-3.),
                radius + 3.,
                2.,
                mix(t.paper, accent, emphasis),
            );
        } else if !couture && (emphasis > 0.001 || h > 0.01) {
            p.ring(
                b.inset(-3.),
                radius + 3.,
                2.,
                mix(mix(t.paper, t.secondary, h), t.accent, emphasis),
            );
        }
        if let Some(u) = scrub {
            p.clip_progress(rect(b.x + 9., b.bottom() - 13., b.w - 18., 8.), u, t);
        }
        // Keep the image free of badges. Reserve the entire scrub readout
        // width so the clip name stays still as the time changes.
        let mut available = if compact { b.w - 2. } else { b.w - 33. };
        if !g.prefs.no_time || scrub.is_some() {
            let clock = if scrub.is_some() {
                format!(
                    "{}:{:02}.{:02}",
                    at / FPS / 60,
                    at / FPS % 60,
                    at % FPS * 100 / FPS
                )
            } else {
                let s = length.div_ceil(FPS);
                format!("{}:{:02}", s / 60, s % 60)
            };
            if compact {
                let digits = if b.w < 100. && scrub.is_some() {
                    format!("{}.{:02}s", at / FPS, at % FPS * 100 / FPS)
                } else {
                    clock
                };
                let size = (12. * (b.w - 51.) / p.width(&digits, 12., Body)).clamp(9., 12.);
                p.text(&digits, b.x + 1., b.bottom() + 36., size, Body, t.secondary);
            } else if couture {
                let right = b.right() - 37.;
                p.text(
                    &clock,
                    right - p.width(&clock, 13., Body),
                    b.bottom() + 20.,
                    13.,
                    Body,
                    mix(t.secondary, t.ink, h),
                );
            } else {
                let width = p.width(&clock, 12., Label) + 15.;
                let badge = rect(
                    b.right() - width - 8.,
                    b.bottom() - if scrub.is_some() { 40. } else { 29. },
                    width,
                    21.,
                );
                p.round(badge, 6., 0x171820);
                p.center(&clock, badge, 12., Label, 0xf6f6f7);
            }
        }
        let y = b.bottom() + if compact { 16. } else { 20. };
        if couture && !compact && (!g.prefs.no_time || !g.prefs.still) {
            available -= p.width("0:00.00", 13., Body) + 14.;
        }
        let size =
            (16. * available / p.width(&name, 16., Label)).min(if compact { 13. } else { 16. });
        let name_ink = if couture {
            let selected = tokens::readable(t.accent, t.paper, tokens::TEXT_CONTRAST);
            mix(t.ink, selected, emphasis.max(0.35 * h))
        } else {
            t.ink
        };
        p.text(&name, b.x + 1., y, size, Label, name_ink);
        media_action(
            ui,
            p,
            MORE + file,
            if compact {
                rect(b.right() - 26., b.bottom() + 23., 26., 26.)
            } else {
                rect(b.right() - 32., y - 16., 32., 32.)
            },
            Item::new("Clip actions", Glyph::More),
            None,
        );
        ui.describe(MORE + file, &name);
        // A tablet can tap either corner directly. Desktop reveals both
        // controls together, including on keyboard focus. Keep their tab
        // order and pointer targets stable while the artwork is at rest.
        let owns = |key| [id, MORE + file, PICK + file, CARD_STAR + file].contains(&key);
        let show = g.prefs.corners
            || (mobile && !compact)
            || !g.selected().is_empty()
            || ui.hover.is_some_and(owns)
            || ui.focus.is_some_and(owns);
        let (pad, side) = if compact { (2., 26.) } else { (5., 34.) };
        let pick = rect(b.x + pad, b.y + pad, side, side);
        let star = if compact {
            // Reserve a stable target next to More, away from the footage.
            rect(b.right() - 50., b.bottom() + 24., 24., 24.)
        } else {
            rect(b.right() - pad - side, b.y + pad, side, side)
        };
        if show {
            ui.clip_pick(p, PICK + file, pick, chosen);
        } else {
            ui.register(PICK + file, pick, "Select clip", Role::Choice(false));
        }
        if compact {
            let key = CARD_STAR + file;
            ui.register(
                key,
                star,
                if starred { "Unstar clip" } else { "Star clip" },
                Role::Choice(starred),
            );
            if show || starred {
                let ink = if starred && couture {
                    accent
                } else if starred {
                    t.accent
                } else {
                    t.secondary
                };
                ui.animated_glyph(
                    p,
                    key,
                    Glyph::Favorite,
                    star.cx(),
                    star.cy(),
                    if couture { 15. } else { 12. },
                    ink,
                );
            }
        } else if show || starred {
            ui.clip_favorite(p, CARD_STAR + file, star, starred);
        } else {
            ui.register(CARD_STAR + file, star, "Star clip", Role::Choice(false));
        }
        ui.describe(PICK + file, &name);
        ui.describe(CARD_STAR + file, &name);
    }
}
