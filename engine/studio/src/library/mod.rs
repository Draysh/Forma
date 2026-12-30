//! Interactive examples made from forma_engine controls. Each example owns
//! its sample data. No browser-only widgets, network calls or external state.
use super::*;
use ChoiceStyle::*;
use FontStyle::*;
use Glyph::{
    Bolt, Bounce, Copy, Done, Feather, Hash, Heart, HeartOutline, Hills, Moon, Pause, Pencil, Play,
    Sine, Star, Stop,
};
mod chrome;
mod demos;
mod moonlit;
mod reference;
pub const REFERENCE: Id = 325;
pub(crate) const KEYBOARD_DEMO: Id = 326;
pub const RECIPE: Id = 400;
pub const NAV: Id = 300;
pub const BROWSE: Id = 320;
pub const EDITOR: Id = 321;
pub const SEARCH: Id = 322;
pub const CLEAR: Id = 323;
pub const NEXT: Id = 324;
const FIRST: Id = 1000;
const STRIDE: Id = 600;
const FIELD: Id = 90;

macro_rules! collection {
    ($($title:literal $icon:ident { $($variant:ident : $name:literal),+ }),+ $(,)?)=>{
        #[derive(Clone,Copy,PartialEq,Eq,Debug)]
        enum Demo { $($($variant,)+)+ }
        impl Demo {fn title(self)->&'static str{match self{$($(Self::$variant=>$name,)+)+}}}
        const GROUPS:&[(&str,Glyph,&[Demo])]=&[$(($title,Glyph::$icon,&[$(Demo::$variant,)+]),)+];
    }
}
collection! {
    "Selection" Star {Segments:"Segmented control",Chips:"Filter chips",Aspect:"Aspect ratio",Rating:"Rating",Radios:"Radio cards",Switches:"Switch & checkbox"},
    "Actions" Bolt {Buttons:"Button & icon button",Reactions:"Reactions",Confirm:"Confirm button",Task:"Status button",Toggles:"Toggle group",Split:"Split button"},
    "Inputs" Pencil {Name:"Text field",Number:"Number field",Tags:"Tag input",Code:"One-time code",Search:"Search & select",Seed:"Seed field"},
    "Sliders" Sine {Slider:"Slider",Steps:"Step slider",Ratio:"Ratio slider",Gradient:"Gradient slider",Histogram:"Histogram slider",Ruler:"Ruler"},
    "Pickers" Sunrise {Date:"Calendar",Range:"Date range",Palette:"Color palette",Time:"Time picker"},
    "Navigation" Hills {Tabs:"Tabs",Crumbs:"Breadcrumbs",Pages:"Pagination",Stepper:"Step indicator",Documents:"Document tabs",Toolbar:"Toolbar"},
    "Overlays" Square {Dialog:"Dialog",Sheet:"Bottom sheet",Popover:"Confirm popover",Tooltip:"Tooltip",Hover:"Hover card",Menu:"Account menu"},
    "Feedback" Done {Toast:"Undo toast",Banner:"Alert banner",Progress:"Progress & meter",Loading:"Spinner & skeleton",Checklist:"Checklist",Empty:"Empty state"},
    "Data" Hash {Table:"Sortable table",Tree:"File tree",Accordion:"Accordion",Timeline:"Timeline",Order:"Reorderable list",Filter:"Filter bar"},
    "Charts" Triangle {Trend:"Line & bar",Cloud:"Scatter & bubble",Heat:"Heatmap & dots",Radial:"Radar & rings",Parts:"Funnel & split bar",Candles:"Candles & histogram"},
    "Planning" Sunset {Week:"Week strip",Board:"Kanban",Gantt:"Gantt chart",Schedule:"Schedule picker",Plan:"Task list",Counter:"Countdown"},
    "Media" Play {Chat:"Chat",Comment:"Comments",People:"Presence",Slides:"Carousel",Player:"Now playing",Compare:"Image comparison"},
    "Motion" Bounce {Roll:"Rolling number",Loaders:"Loaders",Dock:"Dock",Tiles:"Control tiles",Keys:"Keycaps",SpringLab:"Spring motion"},
    "Assistant" Feather {Reason:"Reasoning",Tools:"Tool calls",Sources:"Sources",Model:"Model picker",Suggest:"Suggestions",Context:"Context meter"},
    "Developer" Copy {Snippet:"Code block",Log:"Log console",Pipeline:"Pipeline",Flags:"Feature flags",Coverage:"Coverage",Uptime:"Uptime"},
    "Instruments" Moon {Matrix:"Dot matrix",Gauge:"Radial gauge",Level:"Level meter",Events:"Event track",Readout:"Readout",Scope:"Waveform"},
    "Basics" Grid {Typography:"Typography",Icons:"Icons",Badge:"Status badges",Avatar:"Avatar stack",Metric:"Metric card",Expandable:"Expandable card"},
}
pub const COUNT: usize = GROUPS.len();
use Demo::*;
struct Example {
    kind: Demo,
    value: usize,
    bits: u64,
    field: TextField,
    items: Vec<String>,
    month: YearMonth,
    selected_month: YearMonth,
    clock: f32,
    // A one-shot response, independent of longer actions such as playback.
    pulse: f32,
    active: bool,
}
impl Example {
    fn new(kind: Demo) -> Self {
        let value = match kind {
            Rating => 3,
            Crumbs => 2,
            Suggest => usize::MAX,
            Segments | Aspect | Radios | Tabs | Stepper | Pages | Model => 1,
            Number => 12,
            Seed => 4821,
            Date | Range => 14,
            Time => 9,
            Histogram => 9,
            Slider | Ratio | Gradient | Ruler | Progress | Context | Gauge | Level | Readout
            | Compare | Metric => 64,
            Steps => 3,
            Week => 2,
            Counter => 30,
            People | Avatar => 3,
            _ => 0,
        };
        let bits = match kind {
            Switches => 3,
            Tree => 1,
            Chips | Checklist | Plan | Schedule | Tiles | Toggles => 5,
            Flags => 1,
            Time => 30,
            Range => 20,
            _ => 0,
        };
        let (text, limit) = match kind {
            Number => ("12", 3),
            Seed => ("4821", 6),
            Name => ("Moonrise", 24),
            Code => ("", 6),
            Tags => ("", 10),
            _ => ("", 22),
        };
        let items = match kind {
            Tags => vec!["Night", "Lake"],
            Order => vec!["Sketch", "Polish", "Ship"],
            Chat => vec!["Meet at the pier?", "See you at sunset."],
            Comment => vec!["Love the new icons."],
            _ => vec![],
        };
        Self {
            kind,
            value,
            bits,
            field: TextField::new(text, limit),
            items: items.into_iter().map(str::to_string).collect(),
            month: YearMonth::new(2026, 6).unwrap(),
            selected_month: YearMonth::new(2026, 6).unwrap(),
            clock: 0.,
            pulse: 1.,
            active: false,
        }
    }
    fn flag(&self, i: usize) -> bool {
        self.bits & (1 << i) != 0
    }
    fn replace(&mut self, text: &str) {
        self.field.select(0, usize::MAX);
        self.field.replace(text)
    }
    fn submit(&mut self) {
        let s = self.field.value().trim().to_owned();
        if s.is_empty() {
            return;
        }
        match self.kind {
            Tags if self.items.len() < 3 && !self.items.contains(&s) => self.items.push(s),
            Chat | Comment => self.items.push(s),
            Number | Seed => {
                let v = s.parse::<usize>().unwrap_or(self.value);
                self.value = v;
                self.replace(&v.to_string());
                return;
            }
            _ => return,
        }
        self.replace("");
    }
}
pub struct Library {
    pub visible: bool,
    pub section: usize,
    pub browsing: bool,
    pub reference: bool,
    search: TextField,
    groups: Vec<Vec<Example>>,
    age: f32,
    pub(super) spotlight: Option<usize>,
    pub overlay: Option<Id>,
    pub viewport: Option<(f32, f32)>,
    pub modal_bounds: Rect,
}
impl Default for Library {
    fn default() -> Self {
        Self {
            visible: false,
            section: 0,
            browsing: false,
            reference: false,
            search: TextField::new("", 48),
            groups: GROUPS
                .iter()
                .map(|g| g.2.iter().copied().map(Example::new).collect())
                .collect(),
            age: 0.,
            spotlight: None,
            overlay: None,
            viewport: None,
            modal_bounds: Rect::default(),
        }
    }
}
impl Library {
    pub fn open(&mut self, section: usize) {
        self.visible = true;
        self.spotlight = None;
        self.section = section.min(COUNT - 1);
        self.age = 0.;
        self.overlay = None;
        self.browsing = false;
        self.search = TextField::new("", 48);
    }
    fn base(&self) -> Id {
        FIRST + self.section as Id * STRIDE
    }
    fn example(&mut self, id: Id) -> Option<&mut Example> {
        let index = id.checked_sub(self.base())? / 100;
        self.groups[self.section].get_mut(index as usize)
    }
    pub fn field(&mut self, id: Id) -> Option<&mut TextField> {
        if id == SEARCH {
            return Some(&mut self.search);
        }
        if id % 100 != FIELD {
            return None;
        }
        Some(&mut self.example(id)?.field)
    }
    pub fn step_number(&mut self, id: Id, up: bool) -> bool {
        if id % 100 != FIELD {
            return false;
        }
        if let Some(ex) = self.example(id).filter(|e| e.kind == Number) {
            ex.activate(up as usize);
            return true;
        }
        false
    }
    pub fn swatch(&mut self, id: Id) -> Option<usize> {
        (self.example(id)?.kind == Palette && id % 100 < PALETTE.len() as Id)
            .then_some((id % 100) as usize)
    }
    pub fn motion_key(&self, key: Id) -> Option<Id> {
        if !self.visible || self.browsing || self.reference {
            return None;
        }
        let i = GROUPS[self.section].2.iter().position(|&d| d == Keys)?;
        Some(self.base() + i as Id * 100 + key)
    }
    pub(super) fn cancel_load(&mut self, id: Id) -> bool {
        if self.reference || self.browsing || !id.is_multiple_of(100) {
            return false;
        }
        let Some(ex) = self.example(id) else {
            return false;
        };
        if ex.active && matches!(ex.kind, Loading | Loaders) {
            ex.active = false;
            ex.clock = 0.;
            ex.pulse = 1.;
            ex.value = 1;
            return true;
        }
        false
    }

    pub fn first_match(&self) -> Option<usize> {
        self.first_match_in(false)
    }

    pub(super) fn first_match_in(&self, moonrise: bool) -> Option<usize> {
        let term = self.search.value().trim().to_lowercase();
        GROUPS.iter().position(|(title, _, demos)| {
            title.to_lowercase().contains(&term)
                || demos.iter().any(|d| {
                    if moonrise {
                        d.moon_matches(&term)
                    } else {
                        d.matches(&term)
                    }
                })
        })
    }
    pub fn submit(&mut self, id: Id) {
        if let Some(ex) = self.example(id) {
            ex.submit()
        }
    }
    pub(super) fn dismiss_inline(&mut self, focus: Option<Id>) -> Option<Id> {
        let base = self.base();
        let mut target = None;
        for (i, ex) in self.groups[self.section].iter_mut().enumerate() {
            let id = base + i as Id * 100;
            match ex.kind {
                Menu | Popover if ex.flag(0) => {
                    ex.bits = 0;
                    target = Some(id)
                }
                Split if ex.flag(0) => {
                    ex.bits &= !1;
                    target = Some(id + 1)
                }
                Tooltip | Hover if ex.value == 1 || focus == Some(id) => ex.value = 2,
                _ => {}
            }
        }
        target
    }
    pub(super) fn focus_after(&mut self, id: Id) -> Option<Id> {
        let k = id % 100;
        let base = id - k;
        let ex = self.example(id)?;
        match ex.kind {
            Documents => Some(base + if ex.bits == 3 { 4 } else { ex.value as Id * 2 }),
            Tags if k > 0 && k != FIELD => Some(
                base + if ex.items.is_empty() {
                    FIELD
                } else {
                    k.min(ex.items.len() as Id)
                },
            ),
            Menu | Popover if k > 0 => Some(base),
            Split if k >= 2 => Some(base + 1),
            Toast => Some(base + ex.active as Id),
            Order => Some(base + (k + 1) % ex.items.len() as Id),
            Crumbs if k == 3 => Some(base + ex.value as Id),
            _ => None,
        }
    }
    pub fn advance(&mut self, dt: f32, reduced: bool) -> bool {
        self.advance_input(dt, reduced, None, None)
    }
    pub(super) fn advance_input(
        &mut self,
        dt: f32,
        reduced: bool,
        hover: Option<Id>,
        focus: Option<Id>,
    ) -> bool {
        self.age += dt;
        let mut moving = !reduced && self.age < 0.44;
        if self.reference {
            return moving;
        }
        let base = self.base();
        for (i, ex) in self.groups[self.section].iter_mut().enumerate() {
            let undo = base + i as Id * 100 + 1;
            if ex.kind == Toast && (hover == Some(undo) || focus == Some(undo)) {
                continue;
            }
            if ex.pulse < 1. {
                ex.pulse = if reduced {
                    1.
                } else {
                    let duration = if matches!(ex.kind, Icons) {
                        (Glyph::MOTION_STEPS + 10) as f32 * Glyph::STEP_MS as f32 / 1000.
                    } else {
                        0.52
                    };
                    (ex.pulse + dt / duration).min(1.)
                };
                moving |= ex.pulse < 1.;
            }
            if ex.active {
                ex.clock += dt;
                let end = match ex.kind {
                    SpringLab => 1.,
                    Task | Pipeline => 2.,
                    Toast | Confirm => 4.,
                    Counter => 30.,
                    Player => 12.,
                    Loading | Loaders | Scope => 3.,
                    _ => 0.,
                };
                if ex.clock >= end {
                    ex.active = false;
                    match ex.kind {
                        Task | Pipeline => ex.value = 1,
                        Loading if !reduced => {
                            ex.pulse = 0.;
                            moving = true;
                        }
                        Confirm => ex.value = 0,
                        Toast => ex.value = 2,
                        Player => ex.clock = 0.,
                        Counter => ex.value = 0,
                        Scope => ex.clock = 0.,
                        _ => {}
                    }
                } else {
                    moving = true
                }
            }
        }
        moving
    }
    pub fn apply(&mut self, action: Action) {
        let id = match action {
            Action::Activate(id) | Action::Set(id, _) => id,
        };
        if id == REFERENCE {
            self.reference = !self.reference;
            self.age = 0.;
            return;
        }
        if id == CLEAR {
            self.search = TextField::new("", 48);
            return;
        }
        if id == BROWSE {
            self.browsing = !self.browsing;
            return;
        }
        if self.reference || id < self.base() || id >= self.base() + STRIDE {
            return;
        }
        let k = (id % 100) as usize;
        if let Some(ex) = self.example(id) {
            if k == FIELD as usize {
                return;
            }
            if ex.kind == Time {
                if k == 3 {
                    ex.value = (ex.value + 12) % 24;
                    return;
                }
                if let Some((h, m)) =
                    time_change(id - k as Id, (ex.value as u8, ex.bits as u8), action)
                {
                    ex.value = h as usize;
                    ex.bits = m as u64;
                }
                return;
            }
            if let Action::Set(_, v) = action {
                ex.value = v.round() as usize;
                return;
            }
            if matches!(ex.kind, Dialog | Sheet) {
                if k == 2 {
                    ex.value ^= 1
                }
                self.overlay = (k == 0).then_some(id);
                return;
            }
            ex.activate(k)
        }
    }
}

pub(super) fn commands(list: &mut Vec<Command>, group: Id, example: Id) {
    for (i, &(title, glyph, demos)) in GROUPS.iter().enumerate() {
        list.push(Command::new(
            group + i as Id,
            title,
            glyph,
            "section library",
        ));
        for (j, &demo) in demos.iter().enumerate() {
            // Keep the command palette searchable by the same names as the
            // live directory and copied Rust, including classic aliases.
            let mut terms = format!("{title} {}", demo.moon_title());
            let mut previous = None;
            for recipe in [demo.recipe(), demo.moon_recipe(), demo.profile_recipe(true)] {
                let key = (recipe.owner, recipe.method);
                if previous == Some(key) {
                    continue;
                }
                previous = Some(key);
                let (name, method) = key;
                let ty = if name == "ui" { "Controls" } else { "Canvas" };
                terms.push_str(&format!(
                    " {name}.{method} {ty}::{method} {}",
                    method.replace('_', " ")
                ));
            }
            if demo == Histogram {
                terms.push_str(" HistogramStyle::Silk");
            }
            list.push(Command::new(
                example + i as Id * 10 + j as Id,
                demo.title(),
                match demo {
                    Date => Glyph::Calendar,
                    Range => Glyph::DateRange,
                    Menu => Glyph::Account,
                    Table => Glyph::DataTable,
                    Tree => Glyph::FileTree,
                    Order => Glyph::Reorder,
                    _ => glyph,
                },
                &terms,
            ));
        }
    }
}

fn moon_group_icon(glyph: Glyph) -> Glyph {
    if glyph == Glyph::Feather {
        Glyph::Brackets
    } else {
        glyph
    }
}

/// Export the live catalog and its checked Rust recipes from one source.
#[cfg(not(target_arch = "wasm32"))]
pub fn website_index() -> serde_json::Value {
    let mut groups = Vec::new();
    for (title, glyph, items) in GROUPS {
        let mut samples = Vec::new();
        for item in *items {
            let recipe = item.profile_recipe(true);
            // The site derives existing public URLs from these two titles.
            let route_title = match item {
                Icons => "Pixel icons",
                Loaders => "Pixel loaders",
                _ => item.title(),
            };
            samples.push(serde_json::json!({
                "title": route_title, "displayTitle": item.moon_title(), "method": recipe.method,
                "note": recipe.note, "code": recipe.snippet(),
                "args": recipe.args, "owner": if recipe.owner == "ui" { "Controls" } else { "Canvas" }
            }));
        }
        let glyph = moon_group_icon(*glyph);
        let detail = glyph.detail_frame(0);
        let rows = detail
            .as_ref()
            .map_or_else(|| glyph.grid(), |grid| grid.as_slice());
        groups.push(serde_json::json!({
            "title": title, "icon": rows, "iconName": format!("{glyph:?}"), "items": samples
        }));
    }
    serde_json::Value::Array(groups)
}

#[test]
fn command_palette_finds_the_same_recipes_as_the_directory() {
    for (term, label) in [
        ("Controls::couture_intensity", "Slider"),
        ("ui.precise_slider", "Slider"),
        ("HistogramStyle::Silk", "Histogram slider"),
        ("Waveform reveal", "Loaders"),
        ("Canvas::moonrise_wave_preview", "Loaders"),
        ("Preset loading", "Spinner & skeleton"),
    ] {
        let mut list = Vec::new();
        commands(&mut list, 100, 1000);
        let mut menu = forma_engine::CommandMenu::new(list);
        menu.query.replace(term);
        assert_eq!(menu.selected().unwrap().label, label, "{term}");
    }
}
