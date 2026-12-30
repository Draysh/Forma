//! An independent settings workspace. No file paths or platform APIs in the editor.
use super::*;
use crate::lake::train;
use serde::{Deserialize, Serialize};
use FontStyle::*;
pub const PAGE: Id = 500;
pub const RAIL: Id = 504;
pub const GRIP: Id = 505;
pub const UNDO: Id = 506;
pub const REDO: Id = 507;
pub const MORE: Id = 508;
pub const ART: Id = 509;
pub const PALETTE: Id = 510;
pub const LIGHTS: Id = 511;
pub const STARS: Id = 512;
pub const POSITION: Id = 513;
pub const TITLE: Id = 514;
pub const TAG: Id = 515;
pub const ADD: Id = 516;
pub const RECORD: Id = 517;
pub const SCALE: Id = 518;
pub const EXPORT: Id = 519;
pub const OPEN: Id = 520;
pub const SAVE: Id = 521;
pub const RESET: Id = 522;
pub const TAGS: Id = 530;
pub const SEARCH: Id = 540;
const REVERT: Id = 550;
const NAV: [Item; 4] = [
    Item::new("Scene", Glyph::Hills),
    Item::new("Details", Glyph::Pencil),
    Item::new("Shortcuts", Glyph::Keyboard),
    Item::new("Export", Glyph::Download),
];
const THEMES: [Item; 5] = [
    Item::new("Blue hour", Glyph::Moon),
    Item::new("Apricot", Glyph::Sunset),
    Item::new("Glacier", Glyph::Hills),
    Item::new("Blossom", Glyph::Sunrise),
    Item::new("Midnight", Glyph::Star),
];
fn search() -> CommandMenu {
    let mut m = CommandMenu::new(
        THEMES
            .iter()
            .enumerate()
            .map(|(i, a)| {
                Command::new(
                    i as Id,
                    a.label,
                    a.glyph,
                    [
                        "purple twilight",
                        "orange sunset",
                        "teal green",
                        "pink dawn",
                        "blue night",
                    ][i],
                )
            })
            .collect(),
    );
    m.prompt = "Find a palette…";
    m
}
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Preset {
    version: u8,
    title: String,
    tags: Vec<String>,
    pub palette: usize,
    pub position: u8,
    pub lights: bool,
    pub stars: bool,
    scale: u8,
    #[serde(default)]
    keypad: bool,
    key: char,
    shift: bool,
}
impl Default for Preset {
    fn default() -> Self {
        Self {
            version: 1,
            title: "Night express".into(),
            tags: vec!["rail".into(), "dusk".into()],
            palette: 0,
            position: 48,
            lights: true,
            stars: true,
            scale: 4,
            keypad: false,
            key: 'T',
            shift: false,
        }
    }
}
fn valid_key(k: char) -> bool {
    (k.is_ascii_digit() || k.is_ascii_uppercase()) && !matches!(k, 'G' | 'L')
}
fn valid_tag(s: &str) -> bool {
    !s.is_empty() && s.chars().count() <= 9 && s.chars().all(|ch| ch.is_alphanumeric() || ch == '-')
}
impl Preset {
    fn binding(&self) -> Hotkey {
        Hotkey {
            key: self.key,
            primary: false,
            shift: self.shift,
            keypad: self.keypad,
        }
    }
    fn valid_title(&self) -> bool {
        !self.title.trim().is_empty()
            && self.title.chars().count() <= 26
            && self
                .title
                .chars()
                .all(|ch| ch.is_alphanumeric() || " _-".contains(ch))
    }
    fn valid(&self) -> bool {
        self.version == 1
            && self.palette < THEMES.len()
            && self.position <= 100
            && (1..=8).contains(&self.scale)
            && self.valid_title()
            && valid_key(self.key)
            && (!self.keypad || self.key.is_ascii_digit())
            && self.tags.len() <= 3
            && self.tags.iter().enumerate().all(|(i, t)| {
                valid_tag(t) && !self.tags[..i].iter().any(|a| a.eq_ignore_ascii_case(t))
            })
    }
    fn filename(&self, ext: &str) -> String {
        format!("postcard-{}.{}", self.title.trim().replace(' ', "-"), ext)
    }
}
struct ExportJob {
    image: Surface,
    source: Vec<Ink>,
    scale: usize,
    row: usize,
    name: String,
    preset: Preset,
}
impl ExportJob {
    fn new(c: &Preset) -> Self {
        let k = u32::from(c.scale);
        Self {
            image: Surface::new(320 * k, 128 * k).unwrap(),
            source: train::pixels(c),
            scale: k as usize,
            row: 0,
            name: c.filename("png"),
            preset: c.clone(),
        }
    }
    fn advance(&mut self) -> bool {
        let k = self.scale;
        let dst = self.image.data_mut();
        let stride = 320 * k * 4;
        for _ in 0..2 {
            let start = self.row * k * stride;
            for (pixel, &ink) in dst[start..start + stride]
                .chunks_exact_mut(4 * k)
                .zip(&self.source[self.row * 320..])
            {
                let [_, r, g, b] = ink.to_be_bytes();
                for rgba in pixel.chunks_exact_mut(4) {
                    rgba.copy_from_slice(&[r, g, b, 255])
                }
            }
            for i in 1..k {
                dst.copy_within(start..start + stride, start + i * stride)
            }
            self.row += 1;
        }
        self.row == 128
    }
}
pub struct Postcards {
    pub visible: bool,
    pub overlay: Overlays,
    pub open: bool,
    pub output: Option<(String, Vec<u8>)>,
    sidebar: SplitPane,
    page: usize,
    history: History<Preset>,
    title: TextField,
    tag: TextField,
    scale: IntegerField,
    menu: CommandMenu,
    bounds: Rect,
    anchor: Rect,
    toast: Toast,
    hint: Tooltip,
    trip: f32,
    job: Option<ExportJob>,
    age: f32,
    tag_error: bool,
    seeking: bool,
}
impl Default for Postcards {
    fn default() -> Self {
        let c = Preset::default();
        Self {
            visible: false,
            overlay: Default::default(),
            open: false,
            output: None,
            sidebar: SplitPane::new(233., 187., 293., 74.),
            page: 0,
            title: TextField::new(&c.title, 26),
            tag: TextField::new("", 9),
            scale: IntegerField::new(c.scale.into(), 1..=8),
            history: History::new(c, 48),
            menu: search(),
            bounds: Rect::default(),
            anchor: Rect::default(),
            toast: Default::default(),
            hint: Default::default(),
            trip: 0.,
            job: None,
            age: 1.,
            tag_error: false,
            seeking: false,
        }
    }
}
impl Studio {
    pub fn show_postcards(&mut self) {
        self.change_view(false, false, false, false);
        self.components.postcards.visible = true;
        self.ui.cancel();
        self.ui.focus = None;
        self.playing = false;
        self.picker = false;
        self.scroll = Some(0.);
        self.dirty = true;
        if self.layout.width > 0. {
            self.resize(self.layout.width, self.scale)
        }
    }
    pub fn postcard_key(&mut self, key: char, primary: bool, shift: bool, keypad: bool) -> bool {
        if self.commands_open() || self.picker || !self.components.postcards.visible {
            return false;
        }
        let a = &mut self.components.postcards;
        let binding = Hotkey::capture(key, shift, primary, keypad, &[]);
        if let Some(id) = a.overlay.top() {
            if id == SEARCH && matches!(key, '↑' | '↓') && !a.menu.query.is_composing() {
                a.menu.step(if key == '↑' { -1 } else { 1 });
                self.ui.focus = Some(SEARCH);
                return true;
            }
            if id == RECORD {
                let k = key.to_ascii_uppercase();
                if primary || binding.is_none() || !valid_key(k) {
                    a.toast.show("Use A–Z or 0–9 except G and L", None)
                } else {
                    let mut c = a.history.value().clone();
                    c.key = k;
                    c.keypad = keypad;
                    c.shift = shift;
                    a.history.set(c, None);
                    a.overlay.close(&mut self.ui);
                    a.toast.show("Shortcut updated", Some((REVERT, "Undo")));
                }
                return true;
            }
            return false;
        }
        if self.ui.focus == Some(SCALE) && matches!(key, '↑' | '↓') && !a.scale.text.is_composing()
        {
            a.scale.step(if key == '↑' { 1 } else { -1 });
            a.sync();
            return true;
        }
        if self.ui.focus.is_some_and(|id| a.field(id).is_some()) {
            return false;
        }
        let c = a.history.value();
        let action = match (primary, key.to_ascii_uppercase()) {
            (true, 'Z') => {
                if shift {
                    REDO
                } else {
                    UNDO
                }
            }
            (true, 'S') => SAVE,
            (false, _) if binding == Some(c.binding()) => ART,
            _ => return false,
        };
        a.apply(&mut self.ui, Action::Activate(action));
        true
    }
}
impl Postcards {
    pub fn field(&mut self, id: Id) -> Option<&mut TextField> {
        match id {
            TITLE => Some(&mut self.title),
            TAG => Some(&mut self.tag),
            SCALE => Some(&mut self.scale.text),
            SEARCH => Some(&mut self.menu.query),
            _ => None,
        }
    }
    fn sync(&mut self) {
        let mut c = self.history.value().clone();
        if !self.title.is_composing() && c.title != self.title.value() {
            c.title = self.title.value().into();
            self.toast.clear();
            self.history.set(c.clone(), Some(TITLE))
        }
        if !self.scale.text.is_composing() {
            c.scale = self.scale.value().unwrap_or(0) as u8;
            if c.scale != self.history.value().scale {
                self.toast.clear()
            }
            self.history.set(c, Some(SCALE))
        }
    }
    fn restore(&mut self) {
        let c = self.history.value();
        self.title = TextField::new(&c.title, 26);
        self.tag = TextField::new("", 9);
        self.tag_error = false;
        self.scale = IntegerField::new(c.scale.into(), 1..=8);
        self.trip = 0.;
    }
    pub fn import(&mut self, data: &[u8]) -> bool {
        let c = (data.len() <= 8192)
            .then(|| serde_json::from_slice::<Preset>(data).ok())
            .flatten()
            .filter(Preset::valid);
        let Some(c) = c else {
            self.toast.show("Invalid preset file", None);
            return false;
        };
        self.sync();
        self.history.set(c, None);
        self.restore();
        self.toast.show("Preset loaded", Some((REVERT, "Undo")));
        true
    }
    pub fn notify(&mut self, msg: &str) {
        self.toast.show(msg, None)
    }
    pub fn leave(&mut self) {
        self.visible = false;
        self.overlay = Default::default();
        self.job = None;
        self.open = false;
        self.output = None;
        self.sidebar.cancel();
        self.toast.clear();
        self.trip = 0.;
    }
    pub fn intercept(&mut self, ui: &mut Controls, phase: u8, x: f32, y: f32) -> bool {
        self.seeking = phase == 2 && ui.dragging(POSITION);
        if phase == 1 {
            self.sync();
            self.history.end_group()
        }
        if self.overlay.top().is_some() {
            if phase == 1 && !self.bounds.contains(x, y) {
                self.overlay.close(ui);
                self.toast.clear();
                return true;
            }
            if phase == 0 && self.overlay.top() == Some(SEARCH) {
                if let Some(h) = ui.hits.iter().find(|h| h.rect.contains(x, y)) {
                    self.menu.point(SEARCH, h.id)
                }
            }
            return false;
        }
        self.sidebar.pointer(ui, GRIP, phase, x, y)
    }
    pub fn escape(&mut self, ui: &mut Controls) {
        self.overlay.close(ui);
        self.toast.clear();
        self.sidebar.cancel();
    }
    pub fn resizing(&self) -> bool {
        self.sidebar.dragging()
    }
    pub fn context(&mut self, ui: &mut Controls, x: f32, y: f32) -> bool {
        if !self.visible
            || self.overlay.top().is_some()
            || !ui.hit(ART).is_some_and(|h| h.rect.contains(x, y))
        {
            return false;
        }
        self.toast.clear();
        self.anchor = rect(x, y, 1., 1.);
        ui.focus = Some(ART);
        self.overlay.open(ui, MORE, OPEN);
        true
    }
    pub fn apply(&mut self, ui: &mut Controls, action: Action) {
        self.sync();
        if !matches!(
            action,
            Action::Activate(REVERT | ART | TAG | ADD | TITLE | SCALE)
        ) {
            self.toast.clear()
        }
        if self.overlay.top() == Some(SEARCH) {
            if action == Action::Activate(SEARCH + 1) {
                self.overlay.close(ui);
            } else if let Some(k) = self.menu.activate(SEARCH, action) {
                let mut c = self.history.value().clone();
                c.palette = k as usize;
                self.history.set(c, None);
                self.overlay.close(ui);
            }
            return;
        }
        if self.overlay.top() == Some(RECORD) {
            self.escape(ui);
            return;
        }
        if self.overlay.top().is_some() {
            self.overlay.close(ui);
            self.toast.clear();
        }
        let mut c = self.history.value().clone();
        let mut group = None;
        match action {
            Action::Set(GRIP, w) => self.sidebar.resize(w),
            Action::Set(POSITION, v) => {
                self.trip = 0.;
                c.position = v.clamp(0., 100.) as u8;
                group =
                    (ui.dragging(POSITION) || std::mem::take(&mut self.seeking)).then_some(POSITION)
            }
            Action::Set(..) => return,
            Action::Activate(id) => match id {
                PAGE..=503 => {
                    self.page = (id - PAGE) as usize;
                    self.age = 0.;
                    self.history.end_group();
                }
                RAIL => self.sidebar.collapsed = !self.sidebar.collapsed,
                UNDO | REVERT | REDO => {
                    let changed = if id == REDO {
                        self.history.redo()
                    } else {
                        self.history.undo()
                    };
                    if changed {
                        self.restore();
                        self.toast.clear()
                    }
                    return;
                }
                MORE => {
                    self.anchor = ui.hit(id).map(|h| h.rect).unwrap_or_default();
                    ui.focus = Some(id);
                    self.overlay.open(ui, id, OPEN)
                }
                PALETTE => {
                    self.menu = search();
                    ui.focus = Some(id);
                    self.overlay.open(ui, SEARCH, SEARCH)
                }
                RECORD => {
                    ui.focus = Some(id);
                    self.overlay.open(ui, RECORD, RECORD)
                }
                ART => {
                    if ui.reduced {
                        self.notify("Motion is reduced")
                    } else {
                        self.trip = 0.001
                    }
                }
                LIGHTS => c.lights = !c.lights,
                STARS => c.stars = !c.stars,
                TAG | ADD => {
                    let tag = self.tag.value().trim().to_string();
                    self.tag_error =
                        !valid_tag(&tag) || c.tags.iter().any(|a| a.eq_ignore_ascii_case(&tag));
                    if !self.tag_error && c.tags.len() < 3 {
                        c.tags.push(tag);
                        self.tag = TextField::new("", 9);
                    }
                }
                TAGS..=532 => {
                    let i = (id - TAGS) as usize;
                    if i < c.tags.len() {
                        c.tags.remove(i);
                        self.tag_error = false;
                    }
                }
                OPEN => self.open = true,
                RESET => {
                    self.history.set(Preset::default(), None);
                    self.restore();
                    self.toast.show("Scene reset", Some((REVERT, "Undo")));
                    return;
                }
                EXPORT if self.job.is_some() => {
                    self.job = None;
                    self.notify("Export cancelled")
                }
                SAVE | EXPORT if !c.valid() => {
                    self.page = if c.valid_title() { 3 } else { 1 };
                    self.notify("Check highlighted fields")
                }
                SAVE => {
                    self.output = Some((c.filename("json"), serde_json::to_vec_pretty(&c).unwrap()))
                }
                EXPORT => self.job = Some(ExportJob::new(&c)),
                _ => return,
            },
        }
        self.history.set(c, group)
    }
}
fn enabled(on: bool) -> ControlState {
    if on {
        ControlState::Ready
    } else {
        ControlState::Disabled
    }
}
fn valid(ok: bool) -> ControlState {
    if ok {
        ControlState::Ready
    } else {
        ControlState::Invalid
    }
}
impl Postcards {
    pub(super) fn layout(&self, l: &mut Layout, height: f32) {
        l.mobile = l.width < 830.;
        l.inner = if l.mobile {
            (l.width - 36.).min(585.)
        } else {
            (l.width * 0.89).min(1110.)
        };
        l.left = (l.width - l.inner) / 2.;
        l.height = height.max(if l.mobile {
            620. + l.inner * 0.4
        } else {
            (390. + (l.inner - 277.) * 0.4).max(600.)
        });
    }
    pub(super) fn paint(
        &mut self,
        ui: &mut Controls,
        p: &mut Canvas,
        l: Layout,
        viewport: Option<(f32, f32)>,
        dt: f32,
    ) {
        self.sync();
        self.age += dt;
        if self.trip > 0. {
            self.trip += dt / 3.2;
            if self.trip >= 1. || ui.reduced {
                self.trip = 0.
            }
            ui.moving = true;
        }
        if self
            .job
            .as_ref()
            .is_some_and(|job| &job.preset != self.history.value())
        {
            self.job = None;
            self.notify("Edits cancelled export");
        }
        if let Some(job) = &mut self.job {
            ui.moving = true;
            if job.advance() {
                let job = self.job.take().unwrap();
                if let Ok(data) = job.image.encode_png() {
                    self.output = Some((job.name, data))
                } else {
                    self.notify("Could not encode PNG")
                }
            }
        }
        let t = ui.theme;
        let couture = ui.couture();
        let caption = |p: &mut Canvas, label: &str, mut x: f32, y: f32| {
            for ch in label.chars() {
                x = p.text(
                    ch.to_ascii_uppercase().encode_utf8(&mut [0; 4]),
                    x,
                    y,
                    12.,
                    Label,
                    t.secondary,
                ) + 1.55;
            }
        };
        let small = l.mobile;
        let (scroll, h) = viewport.unwrap_or((0., l.height));
        let vh = h.min(l.height);
        let view = rect(
            12.,
            scroll.clamp(0., l.height - vh) + 6.,
            l.width - 24.,
            vh - 12.,
        );
        let slim = self.sidebar.collapsed;
        let side = if small {
            0.
        } else {
            self.sidebar.animated_width(ui, GRIP)
        };
        let gap = if small { 0. } else { 44. };
        let x = l.left + side + gap;
        let w = l.inner - side - gap;
        // Distribute spare height continuously so dragging the pane never snaps
        // controls between compact and regular layouts.
        let room = ((l.height - w * 0.4 - 319.) / 80.).clamp(0., 1.);
        let height = w * 0.4 + if small { 460. } else { 220. + room * 72. };
        let top = if small {
            93. + ((l.height - height - 159.) * 0.24).max(0.)
        } else {
            85. + (l.height - 85. - height).max(0.) * 0.4
        };
        if !small {
            let r = rect(l.left, top, side, height.max(420.));
            if couture {
                if side >= 185. {
                    caption(p, "Postcards", r.x + 14., top + 22.);
                }
            } else {
                p.surface(r, t.design.radius(26.), t.well, t, Layer::Button);
                if side >= 185. {
                    p.text("Postcards", r.x + 21., top + 36., 23., Display, t.ink);
                }
            }
            let collapse = rect(
                if side < 185. {
                    r.right() - 56.
                } else {
                    r.right() - 54.
                },
                top + if couture { 3. } else { 17. },
                38.,
                38.,
            );
            ui.icon_button(
                p,
                RAIL,
                collapse,
                Item::new(
                    if slim {
                        "Expand sidebar"
                    } else {
                        "Collapse sidebar"
                    },
                    Glyph::Sidebar,
                ),
            );
            let row = t.design.row() + 4.;
            for (i, item) in NAV.iter().enumerate() {
                let key = PAGE + i as Id;
                let b = rect(
                    r.x + 12.,
                    top + if couture { 66. } else { 80. } + i as f32 * (row + 6.),
                    side - 24.,
                    row,
                );
                // Keep the icon rail legible all the way through collapse.
                if couture && b.w >= 100. {
                    ui.navigation_row(p, key, b, *item, self.page == i, None);
                } else {
                    ui.navigation(p, key, b, *item, self.page == i);
                }
            }
            for (id, label, icon, y) in [
                (OPEN, "Open preset", Glyph::Folder, 115.),
                (SAVE, "Save preset", Glyph::Save, 61.),
            ] {
                let b = rect(r.x + 14., r.bottom() - y, side - 28., 45.);
                if side < 177. {
                    ui.icon_button(p, id, b, Item::new(label, icon))
                } else {
                    ui.action_button(p, id, b, Item::new(label, icon), false, None)
                }
            }
            self.sidebar.handle(
                ui,
                p,
                GRIP,
                rect(r.right() + 6., r.cy() - 65., gap - 12., 130.),
                "Sidebar width",
            );
        } else {
            let bounds = rect(x, top + 55., w, 45.);
            let tabs = if w < 336. {
                ["Scene", "Info", "Keys", "Export"]
            } else {
                ["Scene", "Details", "Keys", "Export"]
            };
            if couture {
                ui.choices(p, PAGE, bounds, &tabs, self.page, ChoiceStyle::Tab);
            } else {
                ui.segments(p, PAGE, bounds, &tabs, Some(self.page));
            }
        }
        let unit = if w < 330. {
            39.
        } else if small {
            49.
        } else {
            43.
        };
        let title = if small {
            "Postcards"
        } else {
            NAV[self.page].label
        };
        let toolbar = rect(x + w - 3. * unit, top + 1., 3. * unit, 42.);
        if couture {
            let reveal = if ui.reduced || small {
                1.
            } else {
                (self.age / 0.29).min(1.)
            };
            ui.moving |= reveal < 1.;
            let h = if small { 32. } else { 39. };
            p.couture_reveal(
                rect(x, top + 22. - h * 0.5, w - toolbar.w - 14., h),
                title,
                t.ink,
                t.accent,
                reveal,
            );
            p.round(toolbar, 12., t.well);
        } else {
            let size = if w < 330. {
                26.
            } else if small {
                31.
            } else {
                40.
            };
            let end = p.text(title, x, top + 22., size, Display, t.ink);
            p.pixel(
                end + size * 0.18,
                top + 22. + size * 0.24,
                size * 0.16,
                t.accent,
            );
        }
        for (i, (id, name, glyph, ok)) in [
            (UNDO, "Undo", Glyph::Undo, self.history.can_undo()),
            (REDO, "Redo", Glyph::Redo, self.history.can_redo()),
            (MORE, "More actions", Glyph::More, true),
        ]
        .into_iter()
        .enumerate()
        {
            let b = if couture {
                toolbar.column(i, 3, 0.)
            } else {
                rect(
                    x + w - (3 - i) as f32 * unit + 6.,
                    top + 2.,
                    unit - 7.,
                    if small { 41. } else { 36. },
                )
            };
            ui.with_state(enabled(ok), |ui| {
                ui.icon_button(p, id, b, Item::new(name, glyph))
            });
        }
        let art = rect(
            x,
            top + if small { 119. } else { 53. + room * 13. },
            w,
            w * 0.4,
        );
        let c = self.history.value();
        ui.register(ART, art, "Send train across the bridge", Role::Button);
        let a = self.trip;
        let ripple = |ui: &mut Controls, id, on: bool| {
            ui.animate(id, 12, if on { 1. } else { 0. }, Spring::new(98., 19.))
                .clamp(0., 1.)
        };
        train::preview(
            p,
            art,
            c,
            a * a * (3. - 2. * a),
            ripple(ui, LIGHTS, c.lights),
            ripple(ui, STARS, c.stars),
        );
        let lag = if ui.reduced {
            0.
        } else {
            (1. - (self.age * 4.).min(1.)).powi(3)
        };
        ui.moving |= lag > 0.;
        // The title carries page motion. Keep every input in place on fast switches.
        let y = art.bottom()
            + if small { 27. } else { 16. + room * 19. }
            + if couture { 0. } else { lag * 8. };
        let col = if small { w } else { (w - 42.) / 2. };
        let rx = if small { x } else { x + col + 42. };
        let ry = if small { y + 108. } else { y };
        let header = |p: &mut Canvas, s: &str, x, y| {
            if couture {
                caption(p, s, x, y + 9.);
            } else {
                p.text(s, x, y + 9., 17., Label, t.ink);
            }
        };
        let left = rect(x, y + 31., col, 49.);
        let right = rect(rx, ry + 31., col, 49.);
        let bottom = ry + if small { 109. } else { 90. + room * 19. };
        match self.page {
            0 => {
                header(p, "Palette", x, y);
                ui.dropdown(
                    p,
                    PALETTE,
                    left,
                    "Palette",
                    THEMES[c.palette],
                    self.overlay.top() == Some(SEARCH),
                );
                if couture {
                    header(
                        p,
                        if col < 240. {
                            "Position"
                        } else {
                            "Train position"
                        },
                        rx,
                        ry,
                    );
                    ui.couture_intensity(
                        p,
                        POSITION,
                        rect(rx, ry - 5., col, 80.),
                        "Train position",
                        c.position as f32,
                    );
                } else {
                    header(p, "Train position", rx, ry);
                    let value = format!("{}%", c.position);
                    p.text(
                        &value,
                        rx + col - p.width(&value, 16., Body),
                        ry + 9.,
                        16.,
                        Body,
                        t.secondary,
                    );
                    ui.precise_slider(
                        p,
                        POSITION,
                        right,
                        "Train position",
                        (0., 100.),
                        c.position as f32,
                    );
                }
                ui.toggle(
                    p,
                    LIGHTS,
                    rect(x, bottom, col, 48.),
                    "Cabin lights",
                    c.lights,
                );
                ui.toggle(
                    p,
                    STARS,
                    rect(rx, bottom + if small { 56. } else { 0. }, col, 48.),
                    "Stars",
                    c.stars,
                );
            }
            1 => {
                header(p, "Title", x, y);
                ui.with_state(valid(c.valid_title()), |ui| {
                    ui.text_input(
                        p,
                        TITLE,
                        left,
                        Item::new("Postcard title", Glyph::Pencil),
                        &mut self.title,
                        false,
                    )
                });
                if !c.valid_title() {
                    p.text(
                        "Letters, digits, - or _",
                        x,
                        left.bottom() + 13.,
                        14.,
                        Body,
                        t.accent,
                    );
                }
                header(p, "Tags", rx, ry);
                let full = c.tags.len() == 3;
                ui.with_state(
                    if full {
                        ControlState::Disabled
                    } else {
                        valid(!self.tag_error)
                    },
                    |ui| {
                        ui.text_input(
                            p,
                            TAG,
                            rect(rx, right.y, col - 58., 49.),
                            Item::new(if full { "Limit reached" } else { "New tag" }, Glyph::Hash),
                            &mut self.tag,
                            false,
                        )
                    },
                );
                ui.with_state(enabled(!full), |ui| {
                    ui.icon_button(
                        p,
                        ADD,
                        rect(right.right() - 48., right.y, 48., 49.),
                        Item::new("Add tag", Glyph::Plus),
                    )
                });
                if self.tag_error {
                    p.text(
                        "Use a unique tag",
                        rx,
                        right.bottom() + 13.,
                        14.,
                        Body,
                        t.accent,
                    );
                }
                let (mut u, mut v) = (x, bottom + 5.);
                for (i, label) in c.tags.iter().enumerate() {
                    if u + p.width(label, 15., Label) + 47. > x + w {
                        u = x;
                        v += 41.
                    }
                    u = ui.tag_chip(p, TAGS + i as Id, u, v, label).right() + 9.;
                }
            }
            2 => {
                header(p, "Send train", x, y);
                let label = c.binding().label();
                ui.action_button(
                    p,
                    RECORD,
                    left,
                    Item::new(&label, Glyph::Keyboard),
                    false,
                    None,
                );
                header(p, "Workspace shortcuts", rx, ry);
                for (i, (name, key)) in [
                    ("Save preset", "Ctrl + S"),
                    ("Undo", "Ctrl + Z"),
                    ("Redo", "Ctrl + Shift + Z"),
                ]
                .iter()
                .enumerate()
                {
                    let v = ry + 49. + i as f32 * 37.;
                    p.text(name, rx, v, 15., Body, t.secondary);
                    p.text(
                        key,
                        rx + col - p.width(key, 15., Label),
                        v,
                        15.,
                        Label,
                        t.ink,
                    );
                }
            }
            _ => {
                let ok = (1..=8).contains(&c.scale);
                header(p, "Pixel scale", x, y);
                let tight = col < 250.;
                let field_w = if tight { 82. } else { 105. };
                self.scale.show(
                    ui,
                    p,
                    SCALE,
                    rect(x, left.y, field_w, 49.),
                    Item::new("Scale", Glyph::Hash),
                );
                let label = if ok {
                    format!("{} × {} px", 320 * c.scale as u32, 128 * c.scale as u32)
                } else {
                    "Use 1 to 8".into()
                };
                p.text(
                    &label,
                    left.x + field_w + 9.,
                    left.cy(),
                    if tight { 13. } else { 16. },
                    Body,
                    if ok { t.secondary } else { t.accent },
                );
                header(p, "Image", rx, ry);
                if let Some(job) = &self.job {
                    ui.button(p, EXPORT, right, "Cancel export");
                    let fraction = job.row as f32 / 128.;
                    if couture {
                        ui.task_progress(p, EXPORT, rect(x, bottom + 16., w, 4.), fraction);
                    } else {
                        p.progress(rect(x, bottom + 16., w, 8.), fraction, t)
                    }
                } else {
                    ui.with_state(enabled(c.valid()), |ui| {
                        ui.action_button(
                            p,
                            EXPORT,
                            right,
                            Item::new("Export PNG", Glyph::Download),
                            true,
                            None,
                        )
                    });
                    p.text(
                        if !c.valid_title() {
                            "Set a valid title in Details"
                        } else {
                            "PNG  ·  320 × 128 px at 1×"
                        },
                        x,
                        bottom + 15.,
                        15.,
                        Body,
                        t.secondary,
                    );
                }
            }
        }
        if let Some(id) = self.overlay.top() {
            self.overlay.isolate(ui);
            p.scrim(0, if id == MORE { 0.17 } else { 0.5 });
            let (mw, mh): (f32, f32) = match id {
                SEARCH => (710., 395.),
                MORE => (217., 179.),
                _ => (360., 186.),
            };
            let width = mw.min(view.w);
            let height = mh.min(view.h.max(190.));
            self.bounds = if id == MORE {
                Overlays::place(view, self.anchor, width, height, 6.)
            } else {
                rect(
                    view.cx() - width / 2.,
                    view.cy() - height / 2.,
                    width,
                    height,
                )
            };
            let r = self.bounds;
            match id {
                SEARCH => {
                    if let Some(tile) = ui.command_menu(p, SEARCH, r, &mut self.menu) {
                        if let Some(selected) = self.menu.selected() {
                            let mut sample = c.clone();
                            sample.palette = selected.key as usize;
                            let width = (tile.w - 10.).min((tile.h - 12.) * 2.5);
                            if width > 40. && tile.y > 0. && tile.bottom() < l.height {
                                train::thumbnail(
                                    p,
                                    rect(
                                        tile.cx() - width / 2.,
                                        tile.cy() - width * 0.2,
                                        width,
                                        width * 0.4,
                                    ),
                                    &sample,
                                );
                            }
                        }
                    }
                }
                MORE => {
                    ui.action_menu(
                        p,
                        OPEN,
                        r,
                        &[
                            Item::new("Open preset", Glyph::Folder),
                            Item::new("Save preset", Glyph::Save),
                            Item::new(
                                "Reset scene",
                                if couture { Glyph::Reset } else { Glyph::Bounce },
                            ),
                        ],
                    );
                }
                _ => {
                    if couture {
                        p.round(r, 16., t.well);
                        p.couture_text(
                            rect(r.x + 20., r.y + 26., r.w - 40., 25.),
                            "Press a letter or digit",
                            t.ink,
                        );
                    } else {
                        p.surface(r, 23., t.well, t, Layer::Popup);
                        p.center(
                            "Press a letter or digit",
                            rect(r.x, r.y + 23., r.w, 36.),
                            24.,
                            Display,
                            t.ink,
                        );
                    }
                    p.center(
                        "Shift is optional. G and L are reserved.",
                        rect(r.x, r.y + 61., r.w, 32.),
                        14.,
                        Body,
                        t.secondary,
                    );
                    ui.button(
                        p,
                        RECORD,
                        rect(r.cx() - 67., r.bottom() - 69., 134., 46.),
                        "Cancel",
                    );
                }
            }
        } else {
            let hints = [
                (
                    RAIL,
                    if slim {
                        "Expand sidebar"
                    } else {
                        "Collapse sidebar"
                    },
                ),
                (UNDO, "Undo · Ctrl + Z"),
                (REDO, "Redo · Ctrl + Shift + Z"),
                (MORE, "More actions"),
                (ART, "Send train"),
                (OPEN, "Open preset"),
                (SAVE, "Save preset"),
                (PAGE, "Scene"),
                (501, "Details"),
                (502, "Shortcuts"),
                (503, "Export"),
            ];
            self.hint.show(
                ui,
                p,
                view,
                if slim && !small { &hints } else { &hints[..5] },
            );
        }
        self.toast.paint(ui, p, view, dt);
    }
}

#[test]
fn couture_page_turn_keeps_preview_and_input_targets_fixed() {
    for width in [300., 390., 830., 1280.] {
        let mut scene = Studio::default();
        scene.show_couture_library(0);
        scene.show_postcards();
        scene.resize_viewport(width, 800., 1.);
        scene.render(1.);
        let preview = scene.ui.hit(ART).unwrap().rect;
        for (page, field) in [(1, TITLE), (2, RECORD), (3, EXPORT), (0, POSITION)] {
            scene.apply(Action::Activate(PAGE + page));
            scene.render(0.01);
            let target = scene.ui.hit(field).unwrap().rect;
            assert_eq!(scene.ui.hit(PAGE + page).unwrap().role, Role::Choice(true));
            scene.render(0.5);
            assert_eq!(target, scene.ui.hit(field).unwrap().rect);
            assert_eq!(preview, scene.ui.hit(ART).unwrap().rect);
        }
    }
}
