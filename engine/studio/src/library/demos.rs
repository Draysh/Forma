use super::*;
const SNIPPET: &str = "let spring = Spring::new(320., 12.);";
const CITIES: [&str; 4] = ["Oslo", "Seoul", "Tokyo", "Lima"];
const SAMPLE: [f32; 16] = [
    0.24, 0.42, 0.38, 0.54, 0.67, 0.45, 0.32, 0.45, 0.64, 0.54, 0.49, 0.65, 0.84, 0.72, 0.69, 0.88,
];
impl Library {
    pub fn copy_text(&mut self, id: Id) -> Option<String> {
        if self.reference {
            let item = id.checked_sub(RECIPE)? as usize;
            return Some(GROUPS[self.section].2.get(item)?.recipe().snippet());
        }
        match (self.example(id)?.kind, id % 100) {
            (Buttons, 0) => Some("Moonrise".into()),
            (Snippet, 0) => Some(SNIPPET.into()),
            _ => None,
        }
    }
}
impl Example {
    fn start(&mut self) {
        self.active = true;
        self.clock = 0.
    }
    pub(super) fn activate(&mut self, k: usize) {
        let v = self.value;
        if matches!(
            self.kind,
            Reactions
                | Empty
                | Slides
                | Trend
                | Cloud
                | Heat
                | Radial
                | Parts
                | Candles
                | Dock
                | Icons
                | People
                | Avatar
        ) {
            self.pulse = 0.;
        }
        match self.kind {
            Reactions => {
                self.bits ^= 1 << k;
                self.value = k;
            }
            Switches | Chips | Toggles | Toolbar | Checklist | Tree | Schedule | Plan | Flags
            | Tiles | Documents => self.bits ^= 1 << k,
            Buttons => {
                if k == 1 {
                    self.bits ^= 1
                }
            }
            Confirm => {
                if self.active {
                    self.active = false;
                    self.value = 2
                } else if v == 2 {
                    self.value = 0
                } else {
                    self.value = 1;
                    self.start()
                }
            }
            Roll => self.value = v + 27,
            Task | Pipeline | Loading | Loaders => {
                self.start();
                self.value = 0
            }
            Player | Scope | Counter => {
                if self.active {
                    self.active = false
                } else if self.kind == Player && self.clock > 0. {
                    self.active = true
                } else {
                    self.start()
                }
            }
            Split => match k {
                0 => self.bits ^= 2,
                1 => self.bits ^= 1,
                _ => {
                    self.value = k - 2;
                    self.bits = 0
                }
            },
            Number => {
                let old = self.field.value().parse::<usize>().unwrap_or(v);
                self.value = offset(old, k, 999);
                self.replace(&self.value.to_string())
            }
            Seed => {
                self.value =
                    (self.field.value().parse::<usize>().unwrap_or(v) * 137 + 107) % 1000000;
                self.replace(&self.value.to_string())
            }
            Chat | Comment | Tags => {
                if k == 0 {
                    self.submit()
                } else if k <= self.items.len() {
                    self.items.remove(k - 1);
                }
            }
            Search => self.replace(CITIES[k]),
            Date | Range if (40..=41).contains(&k) => {
                self.month = self.month.offset(if k == 40 { -1 } else { 1 });
                self.value = v.min(self.month.days());
                self.bits = self.bits.min(self.month.days() as u64);
            }
            Range => {
                let day = k + 1;
                if self.bits == 0 && day >= v {
                    self.bits = day as u64
                } else {
                    self.value = day;
                    self.bits = 0
                }
            }
            Date => self.value = k + 1,
            Time => {}
            Pages | Slides | People | Avatar | Readout => {
                self.value = offset(v, k, if self.kind == Readout { 999 } else { 4 })
            }
            Stepper => self.value = k,
            Crumbs => self.value = k,
            Toast => {
                if k == 0 && v == 0 {
                    self.start();
                    self.value = 1
                } else {
                    self.active = false;
                    self.value = 0;
                    self.clock = 0.
                }
            }
            Popover | Menu => match k {
                0 => self.bits ^= 1,
                _ => {
                    self.bits = 0;
                    if k == 2 {
                        self.value ^= 1
                    }
                }
            },
            Accordion | Expandable | Reason | Tools | Sources | Banner | Empty | Typography
            | Icons | Badge | Metric | Log | Events | Matrix | Uptime | Hover | Tooltip => {
                self.value = v ^ 1
            }
            Table => {
                if v == k {
                    self.bits ^= 1
                } else {
                    self.value = k;
                    self.bits = 0
                }
            }
            Order => {
                if k + 1 == self.items.len() {
                    self.items.rotate_right(1)
                } else {
                    self.items.swap(k, k + 1)
                }
            }
            Board | Timeline => self.value = (v + 1) % 3,
            Gantt => self.value = offset(v, k, 4),
            Suggest => {
                self.value = k;
                self.bits = 1
            }
            Dock | Keys => {
                self.value = k;
                self.bits = 1
            }
            _ => self.value = k,
        }
    }
    pub(super) fn paint(
        &mut self,
        ui: &mut Controls,
        p: &mut Canvas,
        id: Id,
        r: Rect,
        notice: Option<(Id, bool, f32)>,
    ) {
        let t = ui.theme;
        let v = self.value;
        let x = r.x;
        let y = r.y;
        let w = r.w;
        let row = |dy, h| rect(x, y + dy, w, h);
        let text = |p: &mut Canvas, dy: f32, s: &str| {
            fit(p, row(dy, 24.), s, 16., t.secondary);
        };
        let edit = |p: &mut Canvas, ui: &mut Controls, a, item, field: &mut TextField| {
            ui.text_input(p, id + FIELD, a, item, field, false)
        };
        let copied = match notice {
            Some((key, ok, age)) if key == id && age > 0. => {
                if ok {
                    "Copied"
                } else {
                    "Retry"
                }
            }
            _ => "Copy",
        };
        let alt = |p: &mut Canvas, ui: &mut Controls, k: Id, a: Rect, s: &str| {
            secondary(ui, p, id + k, a, s)
        };
        match self.kind {
            Segments => {
                ui.segments_with_icons(
                    p,
                    id,
                    row(0., 52.),
                    &["Soft", "Snap", "Bounce"],
                    &[Feather, Bolt, Bounce],
                    Some(v),
                );
                text(
                    p,
                    70.,
                    ["Long, gentle return", "Quick release", "Extra spring"][v],
                )
            }
            Chips => {
                for (i, s) in ["Music", "Photo", "Video"].iter().enumerate() {
                    ui.choice(
                        p,
                        id + i as Id,
                        row(2., 43.).column(i, 3, 7.),
                        s,
                        self.flag(i),
                        Chip,
                    )
                }
                text(
                    p,
                    70.,
                    &format!("{} of 3 filters active", self.bits.count_ones()),
                )
            }
            Radios => {
                ui.choices(p, id, row(0., 62.), &["Personal", "Team"], v, Card);
                text(
                    p,
                    75.,
                    if v == 0 {
                        "Only you can edit"
                    } else {
                        "Shared workspace"
                    },
                )
            }
            Switches => {
                ui.toggle(p, id, row(0., 44.), "Notifications", self.flag(0));
                ui.checkbox(p, id + 1, row(55., 42.), "Include previews", self.flag(1));
            }
            Aspect => ui.aspect_ratios(p, id, row(0., 91.), &[(1, 1), (4, 3), (16, 9), (3, 4)], v),
            Rating => {
                let mut b = row(2., 50.);
                b.w = w.min(250.);
                ui.rating(p, id, b, v + 1);
                text(p, 70., ["Poor", "Fair", "Good", "Great", "Excellent"][v])
            }
            Buttons => {
                ui.action_button(
                    p,
                    id,
                    rect(x, y, w - 62., 48.),
                    Item::new(copied, if copied == "Copied" { Done } else { Copy }),
                    true,
                    None,
                );
                ui.action_button(
                    p,
                    id + 1,
                    rect(r.right() - 48., y, 48., 48.),
                    Item::new("Favorite", if self.flag(0) { Heart } else { HeartOutline }),
                    false,
                    Some(self.flag(0)),
                );
                text(p, 66., "Moonrise")
            }
            Reactions => {
                for (i, g) in [Heart, Star, Cat].into_iter().enumerate() {
                    let a = row(0., 50.).column(i, 3, 8.);
                    let on = self.flag(i);
                    let face = ui.keycap(
                        p,
                        id + i as Id,
                        a,
                        ["Love", "Star", "Cat"][i],
                        false,
                        ui.feel.release,
                    );
                    ui.hits.last_mut().unwrap().role = Role::Choice(on);
                    let f = ui.animate(id + i as Id, 5, on as u8 as f32, ui.feel.glide);
                    p.glyph(
                        g,
                        face.cx() - 13.,
                        face.cy() - 16. * f * (1. - f),
                        18.,
                        mix(t.secondary, t.accent, f),
                    );
                    if on && i == v && self.pulse < 1. {
                        // Each reaction releases a single tiny token. The cat
                        // sends a heart back. It never decorates other controls.
                        let age = self.pulse;
                        let dx = 7. * (age * std::f32::consts::PI).sin();
                        let lift = 35. * (1. - (1. - age).powi(2));
                        let color = mix(t.accent, t.paper, ((age - 0.60) / 0.40).clamp(0., 1.));
                        p.glyph(
                            if g == Cat { Heart } else { g },
                            face.cx() - 13. + dx,
                            face.cy() - 11. - lift,
                            9.,
                            color,
                        );
                    }
                    p.text(
                        &([12, 8, 2][i] + on as usize).to_string(),
                        face.cx() + 3.,
                        face.cy(),
                        16.,
                        Label,
                        t.ink,
                    );
                }
            }
            Confirm => {
                alt(
                    p,
                    ui,
                    0,
                    row(0., 48.),
                    ["Archive preset", "Click again to archive", "Restore preset"][v],
                );
                if self.active {
                    p.progress(row(59., 5.), 1. - self.clock / 4., t)
                }
            }
            Task => {
                let title = if self.active {
                    "Rendering"
                } else if v == 1 {
                    "Render again"
                } else {
                    "Render preview"
                };
                ui.button(p, id, row(0., 48.), title);
                if self.active {
                    p.spinner(
                        rect(x + 12., y + 11., 26., 26.),
                        phase_for(ui, self.clock),
                        Theme {
                            accent: t.paper,
                            ..t
                        },
                    )
                }
                if self.active || v == 1 {
                    p.progress(row(64., 7.), self.clock / 2., t);
                    text(
                        p,
                        78.,
                        if self.active {
                            "Processing frames"
                        } else {
                            "Preview ready"
                        },
                    )
                }
            }
            Toggles => {
                for (i, s) in ["Bold", "Icon", "Line"].iter().enumerate() {
                    ui.choice(
                        p,
                        id + i as Id,
                        row(0., 43.).column(i, 3, 6.),
                        s,
                        self.flag(i),
                        Page,
                    )
                }
                if self.flag(1) {
                    p.glyph(Star, x + 9., y + 79., 18., t.accent)
                }
                let left = if self.flag(1) { x + 28. } else { x };
                let end = p.text(
                    "Forma",
                    left,
                    y + 79.,
                    19.,
                    if self.flag(0) { Label } else { Body },
                    t.ink,
                );
                if self.flag(2) {
                    p.line(&[(left, y + 92.), (end, y + 92.)], 1.7, t.ink)
                }
            }
            Split => {
                let modes = ["PNG", "SVG", "PDF"];
                ui.button(
                    p,
                    id,
                    rect(x, y, w - 51., 46.),
                    &format!("Prepare {}", modes[v]),
                );
                alt(
                    p,
                    ui,
                    1,
                    rect(r.right() - 46., y, 46., 46.),
                    if self.flag(0) { "−" } else { "+" },
                );
                if self.flag(0) {
                    ui.choices(p, id + 2, row(56., 40.), &modes, v, Page)
                } else if self.flag(1) {
                    text(p, 66., &format!("Preview.{}", modes[v].to_lowercase()))
                }
            }
            Name => ui.text_input(
                p,
                id + FIELD,
                row(0., 50.),
                Item::new("Preset name", Pencil),
                &mut self.field,
                true,
            ),
            Number => {
                let a = row(0., 50.);
                alt(p, ui, 0, rect(x, y, 44., 50.), "−");
                alt(p, ui, 1, rect(r.right() - 44., y, 44., 50.), "+");
                edit(
                    p,
                    ui,
                    rect(x + 52., a.y, w - 104., 50.),
                    Item::new("Number", Hash),
                    &mut self.field,
                );
                text(
                    p,
                    66.,
                    if self.field.value().parse::<u32>().is_ok() {
                        "Frames"
                    } else {
                        "Enter 0 to 999"
                    },
                )
            }
            Tags => {
                edit(
                    p,
                    ui,
                    rect(x, y, w - 53., 46.),
                    Item::new("Add a tag", Hash),
                    &mut self.field,
                );
                alt(p, ui, 0, rect(r.right() - 46., y, 46., 46.), "+");
                for (i, s) in self.items.iter().enumerate() {
                    ui.choice(
                        p,
                        id + 1 + i as Id,
                        row(58., 38.).column(i, self.items.len(), 6.),
                        &format!("{s} ×"),
                        true,
                        Chip,
                    )
                }
                if self.items.is_empty() {
                    text(p, 62., "Up to three tags")
                }
            }
            Code => {
                ui.code_input(
                    p,
                    id + FIELD,
                    row(0., 54.),
                    "One-time code",
                    &mut self.field,
                );
                let s = self.field.value();
                text(
                    p,
                    70.,
                    if !s.chars().all(|c| c.is_ascii_digit()) {
                        "Use digits only"
                    } else if s.len() == 6 {
                        "Code complete"
                    } else {
                        "Enter six digits"
                    },
                )
            }
            Search => {
                edit(
                    p,
                    ui,
                    row(0., 46.),
                    Item::new("Find a city", Hills),
                    &mut self.field,
                );
                let options: Vec<_> = CITIES
                    .iter()
                    .enumerate()
                    .filter(|(_, city)| {
                        city.to_lowercase()
                            .contains(&self.field.value().to_lowercase())
                    })
                    .collect();
                if options.is_empty() {
                    text(p, 62., "No cities found")
                }
                for (j, &(i, label)) in options.iter().enumerate() {
                    ui.choice(
                        p,
                        id + i as Id,
                        row(56., 38.).column(j, options.len(), 5.),
                        label,
                        self.field.value() == *label,
                        Page,
                    )
                }
            }
            Seed => {
                edit(
                    p,
                    ui,
                    rect(x, y, w - 104., 48.),
                    Item::new("Seed", Hash),
                    &mut self.field,
                );
                alt(p, ui, 0, rect(r.right() - 96., y, 96., 48.), "Shuffle");
                let seed = self.field.value().parse::<usize>().unwrap_or(0);
                for i in 0..24 {
                    let h = 5. + (seed.wrapping_mul(1237 + i * 547) % 31) as f32;
                    p.round(
                        rect(x + i as f32 * w / 24., y + 84. - h / 2., w / 32., h),
                        2.,
                        t.accent,
                    )
                }
            }
            Slider | Steps | Ratio | Gradient | Histogram | Ruler => {
                let max = if self.kind == Steps { 6. } else { 100. };
                let f = v as f32 / max;
                let label = match self.kind {
                    Ratio => format!("{} : {}", v, 100 - v),
                    Steps => format!("{} of 7", v + 1),
                    _ => format!("{v}%"),
                };
                p.text(&label, x, y + 12., 17., Label, t.ink);
                let a = row(55., 42.);
                match self.kind {
                    Gradient => {
                        for i in 0..100 {
                            p.round(
                                rect(x + w * i as f32 / 100., y + 37., w / 100. + 0.5, 8.),
                                0.,
                                mix(t.well, t.accent, i as f32 / 100.),
                            )
                        }
                    }
                    Histogram => p.plot(row(28., 24.), Plot::Histogram, &SAMPLE, t),
                    Ratio => p.progress(row(37., 9.), f, t),
                    Ruler => {
                        for i in 0..=40 {
                            let h = if i % 5 == 0 { 19. } else { 7. };
                            p.round(
                                rect(x + 13. + (w - 26.) * i as f32 / 40., y + 46. - h, 1.4, h),
                                0.,
                                if (i as f32) <= f * 40. {
                                    t.accent
                                } else {
                                    t.rail
                                },
                            )
                        }
                    }
                    _ => {}
                }
                if matches!(self.kind, Slider | Steps) {
                    ui.precise_slider(p, id, a, self.kind.title(), (0., max), v as f32)
                } else {
                    ui.slider(p, id, a, self.kind.title(), (0., max), v as f32)
                }
            }
            Date | Range => {
                for (i, label) in ["Previous month", "Next month"].iter().enumerate() {
                    let b = rect(r.right() - 80. + 42. * i as f32, r.y - 7., 38., 32.);
                    let key = id + 40 + i as Id;
                    ui.register(key, b, label, Role::Button);
                    let h = ui.hover_amount(key);
                    let sign = if i == 0 { -1. } else { 1. };
                    let (x, y) = (b.cx() + h * sign * 2., b.cy());
                    p.line(
                        &[
                            (x - 2.5 * sign, y - 5.),
                            (x + 2.5 * sign, y),
                            (x - 2.5 * sign, y + 5.),
                        ],
                        1.9,
                        mix(t.secondary, t.accent, h),
                    );
                }
                ui.calendar(
                    p,
                    id,
                    row(0., 210.),
                    Month {
                        label: &self.month.label(),
                        first_weekday: self.month.first_weekday(),
                        days: self.month.days(),
                    },
                    (
                        v,
                        if self.kind == Range {
                            self.bits as usize
                        } else {
                            v
                        },
                    ),
                );
            }
            Palette => {
                let colors = PALETTE.map(|(name, d, l)| (name, if t.dark() { d } else { l }));
                let selected = colors
                    .iter()
                    .position(|c| c.1 == t.accent)
                    .unwrap_or(colors.len());
                ui.swatches(p, id, row(0., 52.), &colors, selected);
                text(
                    p,
                    66.,
                    &format!(
                        "{}   #{:06X}",
                        colors.get(selected).map_or("Custom", |c| c.0),
                        t.accent
                    ),
                );
                let b = rect(x, y + 88., 144., 42.);
                ui.register(accent::CATALOG, b, "Accent mixer", Role::Button);
                let c = mix(t.secondary, t.accent, ui.hover_amount(accent::CATALOG));
                p.glyph(accent::VIAL, x + 10., b.cy(), 18., c);
                p.text("Accent mixer", x + 28., b.cy(), 16., Label, c);
            }
            Time => {
                let height = (r.h - 52.).min(180.);
                ui.time_picker(p, id, row(0., height), "Time", (v as u8, self.bits as u8));
                let a = rect(x, y + height + 6., 150., 40.);
                ui.register(crate::id::QUIET, a, "Open quiet hours", Role::Button);
                let ink = mix(t.secondary, t.accent, ui.hover_amount(crate::id::QUIET));
                let right = p.text("Quiet hours", x, a.cy(), 16., Label, ink);
                p.glyph(
                    Custom([0, 0x07e, 0x006, 0x00a, 0x012, 0x022, 0x042, 0x080, 0]),
                    right + 17.,
                    a.cy(),
                    16.,
                    ink,
                );
            }
            Tabs | Crumbs | Pages | Stepper | Documents | Toolbar | Dialog | Sheet | Popover
            | Tooltip | Hover | Menu | Toast | Banner | Progress | Loading | Checklist | Empty => {
                self.interface(ui, p, id, r)
            }
            _ => self.content(ui, p, id, r, copied),
        }
    }
}
// Quick takeoff and a single soft landing, with no background timer.
fn hop(phase: f32) -> f32 {
    6.75 * phase * (1. - phase).powi(2)
}
fn phase_for(ui: &Controls, v: f32) -> f32 {
    if ui.reduced {
        0.
    } else {
        v
    }
}
fn offset(v: usize, key: usize, max: usize) -> usize {
    if key == 0 {
        v.saturating_sub(1)
    } else {
        (v + 1).min(max)
    }
}
fn fit(p: &mut Canvas, a: Rect, s: &str, size: f32, c: Ink) {
    let size = size.min(size * a.w / p.width(s, size, Body).max(1.));
    p.text(s, a.x, a.cy(), size, Body, c);
}
fn secondary(ui: &mut Controls, p: &mut Canvas, id: Id, a: Rect, label: &str) {
    let b = ui.keycap(p, id, a, label, false, ui.feel.release);
    let size = 16_f32.min(16. * (a.w - 12.) / p.width(label, 16., Label).max(1.));
    p.center(label, b, size, Label, ui.theme.ink);
}

impl Example {
    fn interface(&self, ui: &mut Controls, p: &mut Canvas, id: Id, r: Rect) {
        let (t, v) = (ui.theme, self.value);
        let row = |dy, h| rect(r.x, r.y + dy, r.w, h);
        let msg = |p: &mut Canvas, s: &str| fit(p, row(61., 30.), s, 16., t.secondary);
        match self.kind {
            Tabs => {
                ui.choices(p, id, row(0., 44.), &["Inbox", "Saved", "Sent"], v, Tab);
                msg(
                    p,
                    [
                        "3 unread messages",
                        "7 saved messages",
                        "Last sent yesterday",
                    ][v],
                )
            }
            Crumbs => {
                let labels = ["Studio", "Audio", "Lakes"];
                for (i, label) in labels.iter().enumerate() {
                    let a = row(0., 44.).column(i, 3, 14.);
                    ui.choice(p, id + i as Id, a, label, i == v, Tab);
                    if i < 2 {
                        p.text("/", a.right() + 3., a.cy(), 16., Body, t.rail);
                    }
                }
                msg(
                    p,
                    ["All projects", "Sounds and samples", "Field recordings"][v],
                )
            }
            Pages => {
                ui.stepper(p, id, row(0., 50.), "page", &format!("Page {} of 5", v + 1));
                msg(
                    p,
                    &format!("Showing {} to {} of 50", v * 10 + 1, v * 10 + 10),
                )
            }
            Stepper => ui.steps(p, id, row(0., 80.), &["Pick", "Edit", "Review", "Send"], v),
            Documents => {
                for (i, s) in ["night.rs", "lake.rs"].iter().enumerate() {
                    let a = row(0., 44.).column(i, 2, 8.);
                    ui.choice(
                        p,
                        id + i as Id,
                        a,
                        &format!("{s}  {}", if self.flag(i) { "+" } else { "×" }),
                        !self.flag(i),
                        Page,
                    )
                }
                msg(p, &format!("{} files open", 2 - self.bits.count_ones()))
            }
            Toolbar => {
                ui.toolbar(
                    p,
                    id,
                    row(0., 46.),
                    &[
                        Item::new("Draw", Pencil),
                        Item::new("Grid", Hash),
                        Item::new("Favorite", Star),
                        Item::new("Like", Heart),
                        Item::new("Feather", Feather),
                    ],
                    self.bits,
                );
                msg(p, &format!("{} tools active", self.bits.count_ones()))
            }
            Dialog | Sheet => {
                secondary(
                    ui,
                    p,
                    id,
                    row(0., 46.),
                    if self.kind == Dialog {
                        if v == 1 {
                            "Restore preset"
                        } else {
                            "Archive preset"
                        }
                    } else {
                        "Export settings"
                    },
                );
                msg(
                    p,
                    if v == 0 {
                        "Moonrise"
                    } else if self.kind == Dialog {
                        "Archived"
                    } else {
                        "Settings applied"
                    },
                )
            }
            Popover | Menu => {
                ui.disclosure(
                    p,
                    id,
                    row(0., 45.),
                    if self.kind == Menu {
                        if v == 0 {
                            "Mira · Personal"
                        } else {
                            "Mira · Studio"
                        }
                    } else if v == 0 {
                        "Remove from list"
                    } else {
                        "Restore item"
                    },
                    self.flag(0),
                );
                if self.flag(0) {
                    secondary(ui, p, id + 1, row(55., 43.).column(0, 2, 8.), "Cancel");
                    ui.button(
                        p,
                        id + 2,
                        row(55., 43.).column(1, 2, 8.),
                        if self.kind == Menu {
                            "Switch"
                        } else {
                            "Confirm"
                        },
                    )
                }
            }
            Hover | Tooltip => {
                let a = row(0., 43.);
                secondary(
                    ui,
                    p,
                    id,
                    a,
                    if self.kind == Hover {
                        "Mira Chen"
                    } else {
                        "Hover or tap"
                    },
                );
                if ui.hover == Some(id) || ui.focus == Some(id) || v == 1 {
                    if self.kind == Hover {
                        p.avatar(r.x + 18., r.y + 78., 17., "MC", t);
                        fit(
                            p,
                            rect(r.x + 46., r.y + 60., r.w - 48., 36.),
                            "Designer · Copenhagen",
                            15.,
                            t.ink,
                        )
                    } else {
                        p.badge(
                            rect(r.cx() - 83., r.y + 60., 166., 32.),
                            "Tap to pin this hint",
                            t.accent,
                            t,
                        )
                    }
                }
            }
            Toast => {
                if !self.active {
                    secondary(
                        ui,
                        p,
                        id,
                        row(0., 46.),
                        if v == 2 {
                            "Restore file"
                        } else {
                            "Archive file"
                        },
                    )
                } else {
                    p.text("File archived", r.x, r.y + 23., 16., Label, t.ink);
                    secondary(ui, p, id + 1, rect(r.right() - 89., r.y, 89., 44.), "Undo");
                    p.progress(row(57., 5.), 1. - self.clock / 4., t)
                }
            }
            Banner => {
                if v == 0 {
                    p.badge(row(0., 38.), "Update available", t.accent, t);
                }
                secondary(
                    ui,
                    p,
                    id,
                    row(51., 43.),
                    if v == 0 { "Dismiss" } else { "Show update" },
                )
            }
            Progress => {
                let a = rect(r.x, r.y, r.w - 74., 48.);
                ui.precise_slider(p, id, a, "Progress", (0., 100.), v as f32);
                let b = rect(r.right() - 54., r.y + 2., 50., 50.);
                p.progress_ring(b, v as f32 / 100., 5., t);
                p.center(&format!("{v}%"), b, 14., Label, t.ink);
                p.progress(row(75., 8.), v as f32 / 100., t)
            }
            Loading => {
                let f = if ui.reduced { 0. } else { self.clock };
                p.spinner(rect(r.x, r.y, 39., 39.), f, t);
                p.skeleton(rect(r.x + 58., r.y, r.w - 62., 46.), 3, f, t);
                secondary(ui, p, id, row(57., 40.), "Replay")
            }
            Checklist => ui.checklist(
                p,
                id,
                row(0., 108.),
                &["Create project", "Invite a friend", "Choose theme"],
                self.bits,
            ),
            Empty => {
                p.glyph(
                    if v == 0 { Moon } else { Done },
                    r.x + 16.,
                    r.y + 18. - 10. * hop(self.pulse),
                    27.,
                    t.accent,
                );
                p.text(
                    if v == 0 {
                        "No saved presets"
                    } else {
                        "Moonrise"
                    },
                    r.x + 49.,
                    r.y + 18.,
                    17.,
                    Label,
                    t.ink,
                );
                secondary(
                    ui,
                    p,
                    id,
                    row(51., 43.),
                    if v == 0 {
                        "Save first preset"
                    } else {
                        "Remove preset"
                    },
                )
            }
            _ => unreachable!(),
        }
    }
}
impl Example {
    fn content(&mut self, ui: &mut Controls, p: &mut Canvas, id: Id, r: Rect, copied: &str) {
        let (t, v) = (ui.theme, self.value);
        let (x, y, w) = (r.x, r.y, r.w);
        let row = |dy, h| rect(x, y + dy, w, h);
        let msg = |p: &mut Canvas, dy, s: &str| fit(p, row(dy, 24.), s, 16., t.secondary);
        let alt = |p: &mut Canvas, ui: &mut Controls, k: Id, a: Rect, s: &str| {
            secondary(ui, p, id + k, a, s)
        };
        let phase = if ui.reduced { 0. } else { self.clock };
        match self.kind {
            Table => {
                let mut rows = [
                    ["Orbit", "32", "Ready"],
                    ["Lunar", "18", "Draft"],
                    ["Astral", "47", "Idle"],
                ];
                rows.sort_by_key(|r| r[v]);
                if self.flag(0) {
                    rows.reverse()
                }
                ui.table(
                    p,
                    id,
                    row(0., 108.),
                    &["Name", "Size", "State"],
                    &[&rows[0], &rows[1], &rows[2]],
                    (v, self.flag(0)),
                );
            }
            Tree => {
                ui.disclosure(p, id, row(0., 41.), "Studio", self.flag(0));
                if self.flag(0) {
                    ui.disclosure(
                        p,
                        id + 1,
                        rect(x + 20., y + 47., w - 20., 34.),
                        "Presets",
                        self.flag(1),
                    );
                    if self.flag(1) {
                        p.text("Moonrise.json", x + 44., y + 98., 14., Body, t.secondary);
                    }
                }
            }
            Accordion | Reason | Tools | Sources | Expandable => {
                let (title, details) = match self.kind {
                    Accordion => ("Keyboard shortcuts", "Tab to move, space to activate."),
                    Reason => ("Show steps", "Read sample, normalize, then plot."),
                    Tools => ("Read file", "Moonrise.json · 184 bytes"),
                    Sources => ("View sources", "Field notes · June 14 and 18"),
                    _ => ("Night at the lake", "Iris · Soft motion · 68% amplitude"),
                };
                ui.disclosure(p, id, row(0., 46.), title, v != 0);
                let reveal = ui.animate(id, 40, v as f32, ui.feel.glide).clamp(0., 1.);
                if reveal > 0.01 {
                    fit(
                        p,
                        row(53. + 8. * reveal, 24.),
                        details,
                        16.,
                        mix(t.paper, t.secondary, reveal),
                    )
                }
            }
            Timeline => {
                ui.register(id, row(0., 108.), "Next milestone", Role::Button);
                p.timeline(row(0., 108.), &["Design", "Build", "Release"], v, t)
            }
            Order => ui.reorder_list(p, id, row(0., 108.), &self.items),
            Filter => {
                ui.choices(p, id, row(0., 39.), &["All", "Open", "Closed"], v, Chip);
                msg(p, 54., ["3 items · 2 open", "Sketch, polish", "Ship"][v])
            }
            Trend | Cloud | Heat | Radial | Parts | Candles => {
                let (names, kinds) = match self.kind {
                    Trend => (["Line", "Bars"], [Plot::Line, Plot::Bars]),
                    Cloud => (["Scatter", "Bubbles"], [Plot::Scatter, Plot::Bubbles]),
                    Heat => (["Heatmap", "Dots"], [Plot::Heatmap, Plot::Dots]),
                    Radial => (["Radar", "Rings"], [Plot::Radar, Plot::Rings]),
                    Parts => (["Funnel", "Split"], [Plot::Funnel, Plot::Split]),
                    _ => (["Candles", "Histogram"], [Plot::Candles, Plot::Histogram]),
                };
                let k = kinds[v];
                const HEAT: [f32; 196] = {
                    let mut data = [0.; 196];
                    let mut i = 0;
                    while i < data.len() {
                        data[i] = ((i * 37 + i * i * 13) % 127) as f32 / 127.;
                        i += 1;
                    }
                    data
                };
                let samples: &[f32] = match k {
                    Plot::Radar => &[0.95, 0.46, 0.91, 0.53, 0.77, 0.65],
                    Plot::Rings => &[0.76, 0.57, 0.38],
                    Plot::Heatmap => &HEAT,
                    Plot::Funnel | Plot::Split => &[1., 0.74, 0.55, 0.29, 0.16],
                    _ => &SAMPLE,
                };
                let graph = if k == Plot::Split {
                    row(23., 23.)
                } else {
                    row(0., 65.)
                };
                // Keep the sample values truthful. Animate the plot's
                // viewport and the arrival of its ink, never the readings.
                let a = hop(self.pulse);
                let graph = rect(
                    graph.x + 4. * a,
                    graph.y + 5. * a,
                    graph.w - 8. * a,
                    graph.h - 5. * a,
                );
                p.plot(
                    graph,
                    k,
                    samples,
                    Theme {
                        accent: mix(t.accent, t.ink, 0.25 * a),
                        ..t
                    },
                );
                ui.choices(p, id, row(74., 35.), &names, v, Tab)
            }
            Week => {
                ui.weekdays(p, id, row(0., 64.), 8, v);
                msg(
                    p,
                    75.,
                    &format!(
                        "June {} · {}",
                        8 + v,
                        if v < 5 { "Studio" } else { "Weekend" }
                    ),
                )
            }
            Board => {
                let labels = ["Queued", "Active", "Done"];
                ui.register(id, row(0., 98.), "Advance card", Role::Button);
                for (i, s) in labels.iter().enumerate() {
                    let a = row(0., 28.).column(i, 3, 7.);
                    p.center(
                        s,
                        a,
                        14.,
                        Label,
                        if i == v { t.accent } else { t.secondary },
                    );
                    p.surface(rect(a.x, y + 34., a.w, 56.), 10., t.well, t, Layer::Field);
                }
                let a = row(39., 46.).column(0, 3, 7.);
                let f = ui.animate(id, 2, v as f32, ui.feel.glide);
                let b = a.shift((a.w + 7.) * f, 0.).inset(4.);
                p.round(b, 8., t.accent);
                p.center("Logo", b, 15., Label, t.paper)
            }
            Gantt => {
                for (i, (start, dur)) in [(0, 5), (3, 4), (7, 3)].into_iter().enumerate() {
                    let u = w / 14.;
                    p.round(
                        rect(
                            x + (ui
                                .animate(
                                    id,
                                    40 + i as u8,
                                    v as f32,
                                    Spring::new(440. - 80. * i as f32, 32.),
                                )
                                .clamp(0., 4.)
                                + start as f32)
                                * u,
                            y + i as f32 * 17.,
                            u * dur as f32,
                            11.,
                        ),
                        4.,
                        mix(t.rail, t.accent, 0.35 + 0.32 * i as f32),
                    )
                }
                ui.stepper(
                    p,
                    id,
                    row(59., 45.),
                    "start day",
                    &format!("Start June {}", v + 1),
                )
            }
            Schedule => {
                for (i, s) in ["M", "T", "W", "T", "F", "S", "S"].iter().enumerate() {
                    let on = self.flag(i);
                    ui.choice(p, id + i as Id, row(0., 44.).column(i, 7, 4.), s, on, Page);
                    ui.hits.last_mut().unwrap().label = [
                        "Monday",
                        "Tuesday",
                        "Wednesday",
                        "Thursday",
                        "Friday",
                        "Saturday",
                        "Sunday",
                    ][i]
                        .into();
                }
                msg(p, 62., &format!("{} days a week", self.bits.count_ones()))
            }
            Plan => ui.checklist(
                p,
                id,
                row(0., 108.),
                &["Sketch layout", "Test controls", "Share preview"],
                self.bits,
            ),
            Counter => {
                let left = (30. - self.clock).ceil().max(0.) as u32;
                p.text(&format!("00:{left:02}"), x, y + 22., 31., Display, t.ink);
                alt(
                    p,
                    ui,
                    0,
                    rect(r.right() - 122., y, 122., 44.),
                    if self.active { "Stop" } else { "Start 30 s" },
                );
                p.progress(row(70., 7.), 1. - self.clock / 30., t)
            }
            Chat | Comment => {
                let s = self.items.last().unwrap();
                p.avatar(
                    x + 17.,
                    y + 20.,
                    16.,
                    if self.items.len() > 1 { "Me" } else { "MC" },
                    t,
                );
                fit(p, rect(x + 45., y, w - 45., 41.), s, 16., t.ink);
                ui.text_input(
                    p,
                    id + FIELD,
                    rect(x, y + 55., w - 73., 47.),
                    Item::new("Reply", Pencil),
                    &mut self.field,
                    false,
                );
                alt(p, ui, 0, rect(r.right() - 65., y + 55., 65., 47.), "Send")
            }
            People | Avatar => {
                for (i, s) in ["MC", "JD", "AK", "RW", "LG"]
                    .iter()
                    .take(v + 1)
                    .enumerate()
                {
                    let x = x + 20. + i as f32 * 31.;
                    let arrive = (self.pulse * 1.6 - i as f32 * 0.14).clamp(0., 1.);
                    let y = y - hop(arrive) * 5.;
                    p.avatar(x, y + 19., 19., s, t);
                    if self.kind == People {
                        p.dot(x + 11., y + 34., 5., t.accent)
                    }
                }
                ui.stepper(
                    p,
                    id,
                    row(54., 46.),
                    "people",
                    &format!(
                        "{} {}",
                        v + 1,
                        if self.kind == People {
                            "online"
                        } else {
                            "members"
                        }
                    ),
                )
            }
            Slides => {
                chrome::ridge(p, row(-8., 78.), t, v, self.pulse);
                ui.stepper(p, id, row(61., 45.), "slide", &format!("{} / 5", v + 1))
            }
            Player | Scope => {
                let f = self.clock / if self.kind == Player { 12. } else { 3. };
                let data: Vec<_> = (0..48)
                    .map(|i| {
                        ((i as f32 * 0.45 + phase * 2.).sin() * 0.23 + 0.6)
                            * (1. - ((i as f32 - 24.) / 27.).abs())
                    })
                    .collect();
                p.waveform(row(0., 44.), &data, f, t);
                ui.action_button(
                    p,
                    id,
                    row(57., 45.),
                    Item::new(
                        if self.active {
                            if self.kind == Player {
                                "Pause"
                            } else {
                                "Stop"
                            }
                        } else if self.kind == Player {
                            "Play waveform"
                        } else {
                            "Sweep"
                        },
                        if self.active { Pause } else { Play },
                    ),
                    false,
                    None,
                )
            }
            Compare => {
                let a = row(0., 68.);
                chrome::ridge(p, a, t, 1, 1.);
                let cut = x + 13. + (w - 26.) * v as f32 / 100.;
                p.tint_right(a, cut, t);
                p.line(&[(cut, y), (cut, y + 65.)], 1.7, t.ink);
                ui.precise_slider(p, id, row(67., 39.), "Compare tint", (0., 100.), v as f32)
            }
            Roll => {
                let f = ui.animate(id, 4, v as f32, Spring::new(52., 15.));
                p.text(
                    &format!("{:04}", f.round() as usize),
                    x,
                    y + 24.,
                    39.,
                    Display,
                    t.ink,
                );
                alt(p, ui, 0, rect(r.right() - 108., y, 108., 48.), "Add 27")
            }
            Loaders => {
                p.spinner(rect(x, y, 44., 44.), phase * 1.6, t);
                for i in 0..7 {
                    let k = (i as f32 * 0.55 - phase * 6.).cos();
                    p.pixel(
                        x + 76. + i as f32 * 17.,
                        y + 22. + 5. * k,
                        8.,
                        mix(t.rail, t.accent, 0.5 + 0.5 * k),
                    )
                }
                alt(p, ui, 0, row(59., 43.), "Replay")
            }
            Dock => {
                let hover = ui
                    .hover
                    .and_then(|key| key.checked_sub(id))
                    .filter(|&n| n < 5);
                let marker = ui.animate(id, 40, v as f32, ui.feel.glide).clamp(0., 4.);
                let first = row(8., 59.).column(0, 5, 6.);
                p.pixel(
                    first.cx() + (first.w + 6.) * marker,
                    first.bottom() + 8.,
                    4.,
                    t.accent,
                );
                for (i, g) in [Moon, Hills, Star, Pencil, Cat].iter().enumerate() {
                    let a = row(8., 59.).column(i, 5, 6.);
                    let key = id + i as Id;
                    let name = ["Night", "Scenes", "Saved", "Write", "Pet"][i];
                    ui.register(key, a, name, Role::Choice(v == i));
                    let h = ui.hover_amount(key);
                    let neighbor = hover.is_some_and(|j| j.abs_diff(i as Id) == 1);
                    let adjacent = ui.animate(key, 41, neighbor as u8 as f32, ui.feel.hover);
                    let jump = if v == i { hop(self.pulse) } else { 0. };
                    let lift = 8. * h + 3. * adjacent + 4. * jump;
                    p.surface(
                        a.shift(0., -lift),
                        12.,
                        mix(t.well, t.accent, 0.1 * h),
                        t,
                        Layer::Button,
                    );
                    p.glyph(
                        *g,
                        a.cx(),
                        a.cy() - lift - jump * 5.,
                        24.,
                        if i == v { t.accent } else { t.ink },
                    );
                    if *g == Cat && v == i && self.pulse < 0.90 {
                        let f = self.pulse;
                        let c = mix(t.accent, t.paper, ((f - 0.60) / 0.30).clamp(0., 1.));
                        p.glyph(Heart, a.cx() + 12. * f, a.cy() - 23. - 21. * f, 9., c);
                    }
                }
            }
            Tiles => {
                for (i, label) in ["Focus", "Audio", "Sync"].iter().enumerate() {
                    let a = row(0., 85.).column(i, 3, 7.);
                    let b = ui.keycap(p, id + i as Id, a, label, false, ui.feel.release);
                    let on = self.flag(i);
                    ui.hits.last_mut().unwrap().role = Role::Toggle(on);
                    p.glyph(
                        [Moon, Sine, Bolt][i],
                        b.cx(),
                        b.cy() - 12.,
                        21.,
                        if on { t.accent } else { t.rail },
                    );
                    p.center(label, b.shift(0., 18.), 15., Label, t.ink)
                }
            }
            Keys => ui.key_row(
                p,
                id,
                row(0., 86.),
                &["A", "S", "D", "F"],
                KeyStyle::default(),
            ),
            SpringLab => {
                ui.button(p, MOTION, row(0., 49.), "Compare motion");
                secondary(ui, p, PANEL, row(58., 44.), "Open keyboard")
            }
            Model => {
                ui.segments(p, id, row(0., 50.), &["Small", "Medium", "Large"], Some(v));
                msg(p, 65., ["Low latency", "Balanced", "Long context"][v])
            }
            Suggest => {
                ui.choices(
                    p,
                    id,
                    row(0., 44.),
                    &["Shorten", "Explain", "Retry"],
                    v,
                    Chip,
                );
                msg(
                    p,
                    62.,
                    if self.bits == 0 {
                        "Choose a local prompt"
                    } else {
                        [
                            "Summarize in a sentence.",
                            "Explain the steps.",
                            "Try a different approach.",
                        ][v]
                    },
                )
            }
            Context | Coverage => {
                let value = if self.kind == Coverage {
                    [87, 73, 95][v]
                } else {
                    v
                };
                p.text(&format!("{}%", value), x, y + 12., 18., Label, t.ink);
                p.progress(row(33., 8.), value as f32 / 100., t);
                if self.kind == Coverage {
                    ui.choices(p, id, row(56., 41.), &["Total", "Web", "Core"], v, Tab)
                } else {
                    ui.precise_slider(p, id, row(55., 42.), "Context used", (0., 100.), v as f32)
                }
            }
            Snippet => {
                msg(p, 2., SNIPPET);
                alt(p, ui, 0, row(48., 46.), copied)
            }
            Log => {
                ui.disclosure(p, id, row(0., 43.), "Build output", v != 0);
                if v == 1 {
                    msg(p, 53., "Compiled forma-engine");
                    msg(p, 79., "Finished in 0.8 s")
                }
            }
            Pipeline => {
                let stage = if self.active {
                    (self.clock * 1.5) as usize
                } else if v == 1 {
                    2
                } else {
                    0
                };
                p.timeline(
                    rect(x, y, w * 0.53, 105.),
                    &["Build", "Test", "Publish"],
                    stage,
                    t,
                );
                alt(
                    p,
                    ui,
                    0,
                    rect(x + w * 0.55, y + 25., w * 0.45, 46.),
                    if self.active { "Restart" } else { "Simulate" },
                )
            }
            Flags => {
                ui.toggle(p, id, row(0., 45.), "Instant search", self.flag(0));
                ui.toggle(p, id + 2, row(55., 45.), "Offline cache", self.flag(2))
            }
            Uptime => {
                for i in 0..32 {
                    let b = row(0., 41.).column(i, 32, 3.);
                    p.round(
                        b,
                        2.,
                        if (i + v * 3) % 17 == 7 {
                            t.rail
                        } else {
                            t.accent
                        },
                    )
                }
                alt(
                    p,
                    ui,
                    0,
                    row(56., 45.),
                    if v == 0 {
                        "Last 24 hours"
                    } else {
                        "Last 7 days"
                    },
                )
            }
            Matrix => {
                let mut data = SAMPLE;
                if v == 1 {
                    data.reverse()
                }
                p.plot(row(0., 65.), Plot::Dots, &data, t);
                alt(p, ui, 0, row(73., 36.), "Reverse")
            }
            Gauge => {
                let a = rect(x + 10., y + 9., 80., 80.);
                p.arc(a, 0.375, 0.75, 7., t.well);
                p.arc(a, 0.375, 0.75 * v as f32 / 100., 7., t.accent);
                p.center(&v.to_string(), a, 24., Display, t.ink);
                ui.precise_slider(
                    p,
                    id,
                    rect(x + 108., y + 23., w - 108., 44.),
                    "Gauge",
                    (0., 100.),
                    v as f32,
                )
            }
            Level => {
                for i in 0..32 {
                    let a = row(0., 35.).column(i, 32, 3.);
                    p.round(a, 2., if i * 100 < 32 * v { t.accent } else { t.well })
                }
                ui.precise_slider(p, id, row(53., 46.), "Level", (0., 100.), v as f32)
            }
            Events => {
                for (i, &k) in SAMPLE.iter().enumerate() {
                    let a = row(0., 45.).column(i, 16, 5.);
                    let h = k * 45.;
                    p.round(
                        rect(a.x, a.cy() - h / 2., a.w, h),
                        4.,
                        if v == 1 && k < 0.6 { t.well } else { t.accent },
                    )
                }
                ui.toggle(p, id, row(56., 45.), "Only peaks", v == 1)
            }
            Readout => {
                p.text(&format!("{v:03}.0 Hz"), x, y + 20., 31., Display, t.accent);
                ui.stepper(p, id, row(57., 46.), "frequency", "Tune")
            }
            Typography => {
                p.text(
                    "Moonrise",
                    x,
                    y + 19.,
                    30.,
                    if v == 0 { Display } else { Body },
                    t.ink,
                );
                alt(
                    p,
                    ui,
                    0,
                    row(56., 44.),
                    if v == 0 { "Space Grotesk" } else { "Outfit" },
                )
            }
            Icons => {
                for (i, g) in [Star, Cat, Moon, Bolt, Pencil, Heart].iter().enumerate() {
                    p.glyph(
                        *g,
                        row(0., 42.).column(i, 6, 0.).cx(),
                        y + 22. - 6. * hop((self.pulse * 1.7 - 0.125 * i as f32).clamp(0., 1.)),
                        if v == 0 { 18. } else { 27. },
                        t.accent,
                    )
                }
                alt(
                    p,
                    ui,
                    0,
                    row(56., 44.),
                    if v == 0 { "Enlarge" } else { "Actual size" },
                )
            }
            Badge => {
                p.badge(
                    rect(x, y, 102., 34.),
                    if v == 1 { "Published" } else { "Draft" },
                    if v == 1 {
                        t.status.success
                    } else {
                        t.secondary
                    },
                    t,
                );
                alt(
                    p,
                    ui,
                    0,
                    row(50., 46.),
                    if v == 1 { "Unpublish" } else { "Publish" },
                )
            }
            Metric => {
                ui.register(id, row(0., 98.), "Change metric", Role::Button);
                p.surface(row(0., 98.), 17., t.well, t, Layer::Button);
                let first = v == 64;
                p.text(
                    if first { "Views" } else { "Saves" },
                    x + 18.,
                    y + 27.,
                    15.,
                    Body,
                    t.secondary,
                );
                p.text(
                    if first { "8,206" } else { "1,425" },
                    x + 18.,
                    y + 63.,
                    28.,
                    Display,
                    t.ink,
                );
                let amount = ui.animate(id, 40, (!first) as u8 as f32, ui.feel.glide);
                let data = std::array::from_fn::<_, 16, _>(|i| {
                    SAMPLE[i] * (1. - amount) + SAMPLE[15 - i] * amount
                });
                p.plot(
                    rect(x + w * 0.52, y + 22., w * 0.42, 55.),
                    Plot::Line,
                    &data,
                    t,
                )
            }
            _ => unreachable!(),
        }
    }
}
