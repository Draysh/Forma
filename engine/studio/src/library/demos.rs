use super::*;
mod charts;
mod notices;
const SNIPPET: &str =
    "let spring = Spring::new(320., 12.);\nlet y = ui.animate(id, 4, goal, spring);";
const WEEKDAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];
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
    fn load_progress(&self) -> Option<f32> {
        (self.active || self.clock >= 3.).then_some((self.clock / 3.).min(1.))
    }

    fn start(&mut self) {
        self.active = true;
        self.clock = 0.
    }
    pub(super) fn activate(&mut self, k: usize) {
        let v = self.value;
        if matches!(
            self.kind,
            Empty
                | Slides
                | Trend
                | Cloud
                | Heat
                | Radial
                | Parts
                | Candles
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
            | Tiles => self.bits ^= 1 << k,
            Documents if k < 4 => {
                let file = k / 2;
                if k % 2 == 1 {
                    self.bits |= 1 << file;
                    if v == file {
                        self.value = 1 - file
                    }
                } else {
                    self.value = file
                }
            }
            Documents => {
                // Reopen selects the missing file. Reopening both starts at the first.
                self.value = usize::from(self.bits == 2);
                self.bits = 0;
            }
            Tooltip | Hover => self.value = if v == 1 { 2 } else { 1 },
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
            Task | Pipeline | Loading | Loaders | SpringLab => {
                self.start();
                self.value = 0
            }
            Player | Scope | Counter => {
                if self.active {
                    self.active = false;
                    if matches!(self.kind, Scope | Counter) {
                        self.clock = 0.;
                    }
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
            }
            Range => {
                let day = k + 1;
                if self.month == self.selected_month && self.bits == 0 && day >= v {
                    self.bits = day as u64
                } else {
                    self.selected_month = self.month;
                    self.value = day;
                    self.bits = 0
                }
            }
            Date => {
                self.selected_month = self.month;
                self.value = k + 1
            }
            Time => {}
            Pages | Slides | People | Avatar | Readout => {
                self.value = offset(v, k, if self.kind == Readout { 999 } else { 4 })
            }
            Stepper => self.value = k,
            Crumbs => self.value = if k == 3 { (v + 1).min(2) } else { k },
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
            | Badge | Metric | Log | Events | Matrix | Uptime => self.value = v ^ 1,
            Icons => match k {
                0 => self.value ^= 1,
                1 => self.value = (v + 2) % (2 * Glyph::FAMILIES.len()),
                _ => {}
            },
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
    pub(super) fn scale_readout(&self) -> Option<String> {
        let v = self.value;
        Some(match self.kind {
            Ratio => format!("{} : {}", v, 100 - v),
            Steps => format!("{} of 7", v + 1),
            Ruler => format!("{v} px"),
            Histogram => format!("Bin {}   ·   {:.0}%", v + 1, SAMPLE[v] * 100.),
            Slider | Gradient => format!("{v}%"),
            _ => return None,
        })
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
            Segments if ui.couture() => {
                ui.couture_modes(p, id, row(-5., 68.), &["Soft", "Snap", "Bounce"], v);
                text(
                    p,
                    70.,
                    ["Long, gentle return", "Quick release", "Extra spring"][v],
                )
            }
            Segments => {
                ui.segments_with_icons(
                    p,
                    id,
                    row(0., 52.),
                    &["Soft", "Snap", "Bounce"],
                    if ui.moonrise() {
                        &[Glyph::Fluid, Bolt, Bounce]
                    } else {
                        &[Feather, Bolt, Bounce]
                    },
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
                text(
                    p,
                    70.,
                    &format!(
                        "{} of 5   ·   {}",
                        v + 1,
                        ["Poor", "Fair", "Good", "Great", "Excellent"][v]
                    ),
                )
            }
            Buttons => {
                ui.action_button(
                    p,
                    id,
                    rect(x, y, w - 62., 48.),
                    Item::new(
                        if ui.moonrise() && copied == "Copy" {
                            "Copy Moonrise"
                        } else {
                            copied
                        },
                        if copied == "Copied" { Done } else { Copy },
                    ),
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
                if !ui.moonrise() {
                    text(p, 66., "Moonrise")
                }
            }
            Reactions => {
                for (i, g) in [Heart, Star, Bolt].into_iter().enumerate() {
                    let a = row(0., 50.).column(i, 3, 8.);
                    let on = self.flag(i);
                    let face = ui.keycap(
                        p,
                        id + i as Id,
                        a,
                        ["Love", "Star", "Energy"][i],
                        false,
                        ui.feel.release,
                    );
                    let count = ([12, 8, 2][i] + on as usize).to_string();
                    ui.hits.last_mut().unwrap().role = Role::Toggle(on);
                    ui.describe(id + i as Id, format!("{count} reactions"));
                    let f = ui
                        .animate(id + i as Id, 5, on as u8 as f32, ui.feel.glide)
                        .clamp(0., 1.);
                    let x = face.cx() - 13.;
                    let y = face.cy() - 6. * f * (1. - f);
                    let ink = mix(t.ink, t.accent, f);
                    ui.animated_glyph(
                        p,
                        id + i as Id,
                        if g == Heart && !on { HeartOutline } else { g },
                        x,
                        y,
                        18.,
                        ink,
                    );
                    if ui.couture() {
                        // A filled counter keeps selection legible with a neutral
                        // accent too. Reserve its bounds even for one digit.
                        let badge = rect(face.cx() - 1., face.cy() - 12., 28., 24.);
                        let ink = if on {
                            let fill = mix(t.accent, t.ink, (1. - f) * 0.3);
                            p.round(badge, 12., fill);
                            forma_engine::tokens::readable(
                                t.paper,
                                fill,
                                forma_engine::tokens::TEXT_CONTRAST,
                            )
                        } else {
                            t.ink
                        };
                        p.center(&count, badge, 15., Label, ink);
                    } else {
                        p.text(&count, face.cx() + 3., face.cy(), 16., Label, t.ink);
                    }
                }
            }
            Confirm => {
                alt(
                    p,
                    ui,
                    0,
                    row(0., 48.),
                    ["Archive preset", "Press again to archive", "Restore preset"][v],
                );
                if self.active {
                    p.progress(row(59., 5.), 1. - self.clock / 4., t);
                    ui.describe(id, "Confirmation expires in four seconds.");
                    text(p, 72., "Confirmation expires in 4 s")
                } else if v == 0 && self.clock >= 4. {
                    ui.describe(id, "Confirmation expired. Preset kept.");
                    text(p, 62., "Time expired · Preset kept")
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
                if self.active && ui.couture() {
                    // The title starts at the left edge of an ivory action.
                    // Keep the spinner with the status instead of obscuring it.
                    p.moonrise_spinner(
                        rect(r.right() - 23., y + 79., 22., 22.),
                        phase_for(ui, self.clock),
                        t,
                    );
                } else if self.active {
                    let a = rect(x + 12., y + 11., 26., 26.);
                    let phase = phase_for(ui, self.clock);
                    if ui.moonrise() {
                        p.moonrise_spinner(
                            a.inset(2.),
                            phase,
                            Theme {
                                accent: t.paper,
                                ..t
                            },
                        );
                    } else {
                        p.spinner(
                            a,
                            phase,
                            Theme {
                                accent: t.on_accent(),
                                ..t
                            },
                        );
                    }
                }
                if self.active || v == 1 {
                    if ui.moonrise() {
                        ui.task_progress(p, id, row(64., 7.), self.clock / 2.);
                    } else {
                        p.progress(row(64., 7.), self.clock / 2., t);
                    }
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
                for (i, s) in ["Bold", "Icon", "Underline"].iter().enumerate() {
                    ui.choice(
                        p,
                        id + i as Id,
                        row(0., 43.).column(i, 3, 6.),
                        s,
                        self.flag(i),
                        Page,
                    )
                }
                if ui.moonrise() {
                    let f = ui
                        .animate(id + 1, 44, self.flag(1) as u8 as f32, ui.feel.glide)
                        .clamp(0., 1.);
                    if f > 0.01 {
                        p.glyph(Star, x + 11., y + 79., 18. * f, t.accent)
                    }
                } else if self.flag(1) {
                    p.glyph(Star, x + 9., y + 79., 18., t.accent)
                }
                let left = if self.flag(1) || ui.moonrise() {
                    x + 28.
                } else {
                    x
                };
                let end = p.text(
                    "Moonrise",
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
                if ui.moonrise() {
                    // One silhouette and two independently focusable, pressure-sensitive faces.
                    p.round(row(0., 46.), t.design.radius(10.), t.ink);
                }
                ui.button(
                    p,
                    id,
                    rect(x, y, w - 51., 46.),
                    &format!("Prepare {}", modes[v]),
                );
                let format = if self.flag(0) {
                    Item::new("Hide export formats", Glyph::Up)
                } else {
                    Item::new("Choose export format", Glyph::Down)
                };
                let menu = rect(r.right() - 46., y, 46., 46.);
                if ui.moonrise() {
                    let face = ui.keycap(p, id + 1, menu, format.label, true, ui.feel.release);
                    let edge = menu.x - 2.5;
                    p.line(
                        &[(edge, y + 11.), (edge, y + 35.)],
                        1.,
                        mix(t.ink, t.paper, 0.28),
                    );
                    ui.animated_glyph(p, id + 1, format.glyph, face.cx(), face.cy(), 17., t.paper);
                } else {
                    ui.icon_button(p, id + 1, menu, format);
                }
                ui.hits.last_mut().unwrap().role = Role::Dropdown(self.flag(0));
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
                ui.icon_button(
                    p,
                    id,
                    rect(x, y, 44., 50.),
                    Item::new("Decrease frames", Glyph::Minus),
                );
                ui.icon_button(
                    p,
                    id + 1,
                    rect(r.right() - 44., y, 44., 50.),
                    Item::new("Increase frames", Glyph::Plus),
                );
                edit(
                    p,
                    ui,
                    rect(x + 52., a.y, w - 104., 50.),
                    Item::new("Frames", Hash),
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
                let full = self.items.len() >= 3;
                ui.with_state(
                    if full {
                        ControlState::Disabled
                    } else {
                        ControlState::Ready
                    },
                    |ui| {
                        ui.icon_button(
                            p,
                            id,
                            rect(r.right() - 46., y, 46., 46.),
                            Item::new("Add tag", Glyph::Plus),
                        );
                    },
                );
                let mut next = x;
                for (i, s) in self.items.iter().enumerate() {
                    let key = id + 1 + i as Id;
                    let mut a = row(58., 40.).column(i, self.items.len(), 6.);
                    if ui.moonrise() {
                        a.x = next;
                        a.w = a.w.min((p.width(s, 15., Label) + 44.).max(60.));
                        next = a.right() + 6.;
                    }
                    let face = ui.keycap(p, key, a, &format!("Remove {s}"), false, ui.feel.release);
                    let shown = if p.width(s, 15., Label) > a.w - 30. {
                        format!("{}…", s.chars().take(3).collect::<String>())
                    } else {
                        s.clone()
                    };
                    fit(
                        p,
                        rect(face.x + 9., face.y, face.w - 31., face.h),
                        &shown,
                        15.,
                        t.ink,
                    );
                    ui.animated_glyph(
                        p,
                        key,
                        Glyph::Close,
                        face.right() - 14.,
                        face.cy(),
                        12.,
                        t.secondary,
                    );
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
                    Item::new("Find a city", Glyph::Search),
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
                    if ui.moonrise() {
                        let cx = x + (i as f32 + 0.5) * w / 24.;
                        p.round(
                            rect(cx - 1.6, y + 84. - h / 2., 3.2, h),
                            1.6,
                            mix(t.secondary, t.accent, h / 36.),
                        )
                    } else {
                        p.round(
                            rect(x + i as f32 * w / 24., y + 84. - h / 2., w / 32., h),
                            2.,
                            t.accent,
                        )
                    }
                }
            }
            Slider if ui.couture() => {
                ui.couture_intensity(p, id, row(-9., 100.), "Slider", v as f32)
            }
            Slider | Steps | Ratio | Gradient | Histogram | Ruler => {
                let moon = ui.moonrise();
                if !moon {
                    p.text(
                        &self.scale_readout().unwrap(),
                        x,
                        y + 11.,
                        17.,
                        Label,
                        t.ink,
                    );
                }
                if self.kind == Slider {
                    ui.precise_slider(
                        p,
                        id,
                        row(if moon { 17. } else { 55. }, 42.),
                        "Slider",
                        (0., 100.),
                        v as f32,
                    )
                } else {
                    let track = match self.kind {
                        Ratio => ScaleTrack::Ratio,
                        Steps => ScaleTrack::Steps(7),
                        Gradient => ScaleTrack::Gradient,
                        Histogram => ScaleTrack::Histogram(&SAMPLE),
                        _ => ScaleTrack::Ruler,
                    };
                    let bounds = match (moon, self.kind) {
                        (true, Histogram) => row(-3., 94.),
                        (true, _) => row(16., 44.),
                        (false, Histogram) => row(63., 44.),
                        (false, _) => row(42., 44.),
                    };
                    ui.scale_slider(p, id, bounds, self.kind.title(), track, v)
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
                    if self.month != self.selected_month {
                        (0, 0)
                    } else {
                        (
                            v,
                            if self.kind == Range {
                                self.bits as usize
                            } else {
                                v
                            },
                        )
                    },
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
                ui.animated_glyph(p, accent::CATALOG, Glyph::Swatches, x + 10., b.cy(), 18., c);
                p.text("Accent mixer", x + 28., b.cy(), 16., Label, c);
            }
            Time => {
                let height = (r.h - 52.).min(180.);
                ui.time_picker(p, id, row(0., height), "Time", (v as u8, self.bits as u8));
                let jump = format!(
                    "{}12 h  ·  {:02}:{:02}",
                    if v < 12 { "+" } else { "−" },
                    (v + 12) % 24,
                    self.bits
                );
                let a = rect(x, y + height + 6., w * 0.49, 40.);
                let b = rect(a.right() + 4., a.y, w * 0.51 - 4., 40.);
                ui.register(
                    id + 3,
                    b,
                    &format!("Switch to {:02}:{:02}", (v + 12) % 24, self.bits),
                    Role::Button,
                );
                let over = ui.hover_amount(id + 3);
                let press = ui.animate(id + 3, 5, ui.pressed(id + 3) as u8 as f32, ui.feel.release);
                p.center(
                    &jump,
                    b.shift(0., 2. * press),
                    14.,
                    Label,
                    mix(t.accent, t.ink, over),
                );
                ui.register(crate::id::QUIET, a, "Open quiet hours", Role::Button);
                let ink = mix(t.secondary, t.accent, ui.hover_amount(crate::id::QUIET));
                let right = p.text("Quiet hours", x, a.cy(), 16., Label, ink);
                ui.animated_glyph(
                    p,
                    crate::id::QUIET,
                    Glyph::Open,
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
fn edit_message(
    ui: &mut Controls,
    p: &mut Canvas,
    id: Id,
    r: Rect,
    chat: bool,
    field: &mut TextField,
) {
    let item = if chat {
        Item::new("Message", Pencil)
    } else {
        Item::new(
            if ui.moonrise() {
                "Write a reply…"
            } else {
                "Reply"
            },
            Glyph::Undo,
        )
    };
    ui.text_input(
        p,
        id + FIELD,
        rect(r.x, r.y + 62., r.w - 74., 45.),
        item,
        field,
        false,
    );
    secondary(
        ui,
        p,
        id,
        rect(r.right() - 66., r.y + 62., 66., 45.),
        if chat { "Send" } else { "Reply" },
    )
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
    fn interface(&mut self, ui: &mut Controls, p: &mut Canvas, id: Id, r: Rect) {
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
                for (i, label) in labels.iter().enumerate().take(v + 1) {
                    let a = row(0., 44.).column(i, 3, 14.);
                    if ui.moonrise() {
                        let key = id + i as Id;
                        ui.register(key, a, label, Role::Choice(i == v));
                        let ink = if i == v {
                            t.ink
                        } else {
                            mix(t.secondary, t.ink, ui.hover_amount(key))
                        };
                        p.center(label, a, 16., if i == v { Label } else { Body }, ink);
                    } else {
                        ui.choice(p, id + i as Id, a, label, i == v, Tab);
                    }
                    if i < v {
                        p.glyph(Glyph::Right, a.right() + 7., a.cy(), 11., t.secondary)
                    }
                }
                if v < 2 {
                    secondary(
                        ui,
                        p,
                        id + 3,
                        row(57., 42.),
                        &format!("Open {}", labels[v + 1]),
                    )
                } else {
                    msg(p, "Field recordings")
                }
            }
            Pages => {
                ui.pager(p, id, row(0., 50.), "page", &format!("Page {} of 5", v + 1));
                msg(
                    p,
                    &format!("Showing {} to {} of 50", v * 10 + 1, v * 10 + 10),
                )
            }
            Stepper => ui.steps(p, id, row(0., 80.), &["Pick", "Edit", "Review", "Send"], v),
            Documents => {
                let names = ["night.rs", "lake.rs"];
                let mut col = 0;
                for (i, name) in names.iter().enumerate() {
                    if !self.flag(i) {
                        ui.document_tab(
                            p,
                            id + 2 * i as Id,
                            row(0., 46.).column(col, 2, 8.),
                            name,
                            v == i,
                        );
                        col += 1;
                    }
                }
                if col == 0 {
                    msg(p, "No open files")
                } else {
                    msg(p, ["Night sky", "Lake reflection"][v])
                }
                if col < 2 {
                    secondary(
                        ui,
                        p,
                        id + 4,
                        row(0., 46.).column(col, 2, 8.),
                        if col == 0 { "Reopen files" } else { "Reopen" },
                    );
                    if col == 1 {
                        ui.describe(id + 4, names[1 - v])
                    }
                }
            }
            Toolbar => {
                ui.toolbar(
                    p,
                    id,
                    row(0., 46.),
                    &[
                        Item::new("Draw", Pencil),
                        Item::new("Grid", Glyph::Grid),
                        Item::new("Bookmark", Star),
                        Item::new("Like", if self.flag(3) { Heart } else { HeartOutline }),
                        Item::new(
                            "Soften edges",
                            if ui.moonrise() { Glyph::Fluid } else { Feather },
                        ),
                    ],
                    self.bits,
                );
                if ui.moonrise() {
                    let target = [ui.hover, ui.focus]
                        .into_iter()
                        .flatten()
                        .find(|key| (id..id + 5).contains(key));
                    if let Some(key) = target {
                        let label = &ui.hit(key).unwrap().label;
                        let state = if self.flag((key - id) as usize) {
                            "On"
                        } else {
                            "Off"
                        };
                        msg(p, &format!("{label} · {state}"));
                        return;
                    }
                }
                let count = self.bits.count_ones();
                msg(
                    p,
                    &format!(
                        "{count} {} active",
                        if count == 1 { "tool" } else { "tools" }
                    ),
                )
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
                    } else if ui.moonrise() && !ui.couture() {
                        "Export Moonrise"
                    } else {
                        "Export settings"
                    },
                );
                if self.kind == Dialog || v != 0 || !ui.moonrise() {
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
            }
            Popover | Menu => {
                let (trigger, action) = match (self.kind, v) {
                    (Menu, 0) => (
                        Item::new("Mira · Personal", Glyph::Account),
                        Item::new("Use Studio", Glyph::ArrowRight),
                    ),
                    (Menu, _) => (
                        Item::new("Mira · Studio", Glyph::Account),
                        Item::new("Use Personal", Glyph::ArrowRight),
                    ),
                    (_, 0) => (
                        Item::new("Remove from list", Glyph::Remove),
                        Item::new("Remove", Glyph::Remove),
                    ),
                    _ => (
                        Item::new("Restore item", Glyph::Undo),
                        Item::new("Restore", Glyph::Undo),
                    ),
                };
                ui.action_popover(p, id, row(0., 98.), trigger, action, self.flag(0));
            }
            Hover | Tooltip => {
                let mut a = row(0., 43.);
                if ui.moonrise() {
                    a.w = if self.kind == Hover { 126. } else { 164. };
                }
                secondary(
                    ui,
                    p,
                    id,
                    a,
                    if self.kind == Hover {
                        "Mira Chen"
                    } else {
                        if v == 1 {
                            "Unpin hint"
                        } else {
                            "Tap to pin a hint"
                        }
                    },
                );
                let over = ui.hover == Some(id) || ui.focus == Some(id);
                if !over && v == 2 {
                    self.value = 0;
                }
                if self.kind == Tooltip {
                    ui.describe(
                        id,
                        if v == 2 {
                            "Hint dismissed"
                        } else {
                            "Use Tab to move between controls. Escape dismisses the hint."
                        },
                    )
                } else {
                    ui.describe(id, "Designer in Copenhagen")
                }
                if (over && v != 2) || v == 1 {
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
                            "Tab moves focus",
                            t.accent,
                            t,
                        )
                    }
                }
            }
            Toast | Banner | Empty if ui.couture() => self.notice(ui, p, id, r),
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
                    p.progress(
                        row(57., if ui.moonrise() { 2.5 } else { 5. }),
                        1. - self.clock / 4.,
                        t,
                    );
                    ui.describe(
                        id + 1,
                        "File archived. Undo timer pauses on hover or focus.",
                    );
                }
            }
            Banner => {
                if v == 0 {
                    p.glyph(Glyph::Download, r.x + 10., r.y + 19., 18., t.accent);
                    p.text("Update available", r.x + 32., r.y + 19., 17., Label, t.ink);
                    ui.describe(id, "Update available");
                }
                if ui.moonrise() && v == 0 {
                    ui.icon_button(
                        p,
                        id,
                        rect(r.right() - 42., r.y - 2., 42., 42.),
                        Item::new("Dismiss", Glyph::Close),
                    );
                } else {
                    secondary(
                        ui,
                        p,
                        id,
                        row(51., 43.),
                        if v == 0 { "Dismiss" } else { "Show update" },
                    )
                }
            }
            Progress if ui.couture() => {
                let dial = rect(r.right() - 80., r.y + 12., 80., 80.);
                let width = r.w - 97.;
                let done = v == 100;
                let label = if done { "Uploaded" } else { "Upload progress" };
                let value = format!("{v}%");
                let settle = ui
                    .animate(id, 38, u8::from(done) as f32, Spring::new(720., 48.))
                    .clamp(0., 1.);
                let accent = forma_engine::tokens::readable(
                    t.accent,
                    t.paper,
                    forma_engine::tokens::CONTROL_CONTRAST,
                );
                p.moonrise_progress_ring(dial, v as f32 / 100., 5., t);
                p.moonrise_glyph(
                    if done { Glyph::Done } else { Glyph::ArrowUp },
                    dial.cx(),
                    dial.cy(),
                    24. + 5. * settle * (1. - settle),
                    mix(t.secondary, accent, settle),
                );
                fit(p, rect(r.x, r.y, width, 20.), label, 15., t.secondary);
                p.couture_text(rect(r.x, r.y + 26., width, 32.), &value, t.ink);
                ui.precise_slider(
                    p,
                    id,
                    rect(r.x, r.y + 63., width, 44.),
                    "Upload progress",
                    (0., 100.),
                    v as f32,
                );
                ui.describe(id, format!("{label} · {value}"));
            }
            Loading if ui.couture() => {
                let state = match self.load_progress() {
                    Some(1.) => LoadState::Ready,
                    Some(f) => LoadState::Running {
                        elapsed: self.clock,
                        fraction: Some(f),
                    },
                    None if self.value == 1 => LoadState::Cancelled,
                    None => LoadState::Idle,
                };
                ui.preset_loader(p, id, row(0., 104.), "Nocturne", state);
            }
            Progress => {
                let a = rect(r.x, r.y, r.w - 74., 48.);
                ui.precise_slider(p, id, a, "Upload progress", (0., 100.), v as f32);
                let b = rect(r.right() - 54., r.y + 2., 50., 50.);
                if ui.moonrise() {
                    p.moonrise_progress_ring(b, v as f32 / 100., 5., t);
                } else {
                    p.progress_ring(b, v as f32 / 100., 5., t);
                }
                p.center(&format!("{v}%"), b, 14., Label, t.ink);
                msg(p, "Upload progress")
            }
            Loading if ui.moonrise() => {
                let progress = self.load_progress();
                let a = rect(r.x, r.y + 1., 43., 43.);
                let status = match progress {
                    None if self.value == 1 => "Loading cancelled".to_string(),
                    None => "Preset".to_string(),
                    Some(1.) => "Preset loaded".to_string(),
                    Some(f) => format!("Loading · {}%", (f * 100.) as u32),
                };
                if progress == Some(1.) {
                    let f = if ui.reduced {
                        1.
                    } else {
                        (0.12 + 3. * self.pulse).min(1.)
                    };
                    p.moonrise_check(a.cx(), a.cy(), 35., f, t.accent);
                } else {
                    let phase = phase_for(ui, self.clock);
                    let size = if ui.reduced || !self.active {
                        1.
                    } else {
                        1. - ((phase - 2.85) / 0.15).clamp(0., 1.).powi(2)
                    };
                    p.moonrise_spinner(a.inset(0.5 * a.w * (1. - size)), phase, t);
                }
                p.text("Nocturne", r.x + 55., r.y + 10., 19., Label, t.ink);
                fit(
                    p,
                    rect(r.x + 55., r.y + 21., r.w - 55., 24.),
                    &status,
                    15.,
                    t.secondary,
                );
                secondary(
                    ui,
                    p,
                    id,
                    row(57., 40.),
                    if self.active {
                        "Cancel"
                    } else if progress.is_none() {
                        "Load preset"
                    } else {
                        "Replay"
                    },
                );
                ui.describe(id, format!("Nocturne. {status}"));
            }
            Loading => {
                let f = if ui.reduced { 0. } else { self.clock };
                let rows = rect(r.x + 58., r.y, r.w - 62., 46.);
                p.spinner(rect(r.x, r.y, 39., 39.), f, t);
                p.skeleton(rows, 3, f, t);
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
                    r.y + 18. - 3. * hop(self.pulse),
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
        let accent = || {
            forma_engine::tokens::readable(t.accent, t.paper, forma_engine::tokens::TEXT_CONTRAST)
        };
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
                    &[
                        "Name",
                        if ui.moonrise() { "Size (kB)" } else { "Size" },
                        "State",
                    ],
                    &[&rows[0], &rows[1], &rows[2]],
                    (v, self.flag(0)),
                );
            }
            Tree if ui.couture() => {
                ui.tree_branch(p, id, row(0., 38.), "Studio", self.flag(0));
                if self.flag(0) {
                    ui.tree_branch(
                        p,
                        id + 1,
                        rect(x + 25., y + 40., w - 25., 36.),
                        "Presets",
                        self.flag(1),
                    );
                    if self.flag(1) {
                        ui.describe(id + 1, "Contains Moonrise.json");
                        p.moonrise_glyph(Glyph::Brackets, x + 87., y + 94., 16., t.secondary);
                        fit(
                            p,
                            rect(x + 105., y + 78., w - 105., 32.),
                            "Moonrise.json",
                            15.,
                            t.secondary,
                        );
                    }
                }
            }
            Tree => {
                ui.animated_glyph(p, id, Glyph::Folder, x + 10., y + 20., 18., t.accent);
                ui.disclosure(
                    p,
                    id,
                    rect(x + 28., y, w - 28., 41.),
                    "Studio",
                    self.flag(0),
                );
                if self.flag(0) {
                    ui.disclosure(
                        p,
                        id + 1,
                        rect(x + 48., y + 47., w - 48., 34.),
                        "Presets",
                        self.flag(1),
                    );
                    ui.animated_glyph(p, id + 1, Glyph::Folder, x + 30., y + 64., 18., t.secondary);
                    if self.flag(1) {
                        ui.describe(id + 1, "Contains Moonrise.json");
                        p.text(
                            "Moonrise.json",
                            x + if ui.moonrise() { 84. } else { 64. },
                            y + 98.,
                            14.,
                            Body,
                            t.secondary,
                        );
                    }
                }
            }
            Accordion | Reason | Tools | Sources | Expandable => {
                let (title, details): (&str, &[&str]) = match self.kind {
                    Accordion => ("Keyboard shortcuts", &["Tab to move, space to activate."]),
                    Reason => (
                        if ui.moonrise() && v != 0 {
                            "Hide steps"
                        } else {
                            "Show steps"
                        },
                        &["Read sample", "Normalize", "Plot"],
                    ),
                    Tools => (
                        "Read file",
                        &["Read complete", "Moonrise.json  ·  184 bytes"],
                    ),
                    Sources => (
                        if ui.moonrise() {
                            "2 sources · Lake survey"
                        } else {
                            "Sample sources"
                        },
                        &["Lake survey  ·  June 14", "Field notes  ·  June 18"],
                    ),
                    _ => (
                        "Night at the lake",
                        &["Dusk  ·  Soft motion", "68% amplitude"],
                    ),
                };
                ui.disclosure(p, id, row(0., 43.), title, v != 0);
                if v != 0 {
                    ui.describe(id, details.join(". "));
                }
                let f = ui.animate(id, 40, v as f32, ui.feel.glide).clamp(0., 1.);
                if f > 0.01 && (!ui.moonrise() || r.h >= 70.) {
                    let ink = mix(t.paper, t.secondary, f);
                    let left = if self.kind == Expandable {
                        62.
                    } else if ui.moonrise() {
                        16.
                    } else {
                        0.
                    };
                    if self.kind == Expandable {
                        let a = rect(x, y + 57., 51., 35.);
                        if ui.moonrise() {
                            p.moonrise_scene(a, t, 1, f)
                        } else {
                            chrome::ridge(p, a, t, 1, f)
                        }
                    }
                    for (i, line) in details.iter().enumerate() {
                        let dy = y + 47. + (1. - f) * 5. + i as f32 * 20.;
                        if self.kind == Reason {
                            p.text(
                                &(i + 1).to_string(),
                                x + left,
                                dy + 11.,
                                14.,
                                Label,
                                mix(t.paper, t.accent, f),
                            );
                            fit(
                                p,
                                rect(x + left + 21., dy, w - left - 21., 22.),
                                line,
                                15.,
                                ink,
                            );
                        } else {
                            fit(p, rect(x + left, dy, w - left, 22.), line, 15., ink);
                        }
                    }
                }
            }
            Timeline => {
                let stages = ["Design", "Build", "Release"];
                p.timeline(rect(x, y, w * 0.42, 108.), &stages, v, t);
                let b = rect(x + w * 0.44, y + 45., w * 0.56, 44.);
                if ui.moonrise() {
                    secondary(
                        ui,
                        p,
                        id,
                        b.shift(0., -13.),
                        &format!("Next · {}", stages[(v + 1) % 3]),
                    )
                } else {
                    p.center(stages[v], b.shift(0., -37.), 16., Label, t.ink);
                    secondary(ui, p, id, b, "Next milestone");
                }
                ui.describe(
                    id,
                    format!(
                        "Current milestone {}. Next {}",
                        stages[v],
                        stages[(v + 1) % 3]
                    ),
                );
            }
            Order => ui.reorder_list(p, id, row(0., 108.), &self.items),
            Filter => {
                ui.choices(p, id, row(0., 39.), &["All", "Open", "Closed"], v, Chip);
                msg(p, 54., ["3 items · 2 open", "Sketch, polish", "Ship"][v])
            }
            Trend | Cloud | Heat | Radial | Parts | Candles => self.chart(ui, p, id, r),
            Week => {
                ui.weekdays(p, id, row(0., 64.), 8, v);
                // The sample schedule has a fixed reference day, separate from selection.
                for (i, day) in WEEKDAYS.iter().enumerate() {
                    let hit = ui.hits.iter_mut().find(|h| h.id == id + i as Id).unwrap();
                    hit.label = format!("{day}, June {}, 2026", 8 + i);
                    if i == 2 {
                        hit.label.push_str(", today in sample");
                        p.dot(hit.rect.cx(), hit.rect.bottom() + 5., 2., t.accent);
                    }
                }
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
                let destination = labels[(v + 1) % 3];
                ui.register(
                    id,
                    row(0., 108.),
                    &format!("Move Logo to {destination}"),
                    Role::Button,
                );
                ui.describe(id, format!("Currently {}", labels[v]));
                for (i, s) in labels.iter().enumerate() {
                    let a = row(0., 28.).column(i, 3, 7.);
                    p.center(
                        s,
                        a,
                        14.,
                        Label,
                        if i == v { t.accent } else { t.secondary },
                    );
                    let lane = rect(a.x, y + 34., a.w, 56.);
                    if ui.moonrise() {
                        p.round(lane, 10., t.well)
                    } else {
                        p.surface(lane, 10., t.well, t, Layer::Field);
                    }
                }
                let a = row(39., 46.).column(0, 3, 7.);
                let f = ui.animate(id, 2, v as f32, ui.feel.glide);
                let b = a.shift((a.w + 7.) * f, 0.).inset(4.);
                p.round(b, 8., t.accent);
                p.center("Logo", b, 15., Label, t.on_accent());
                p.glyph(
                    if v == 2 {
                        Glyph::Undo
                    } else {
                        Glyph::ArrowRight
                    },
                    x + 8.,
                    y + 102.,
                    14.,
                    t.accent,
                );
                p.text(
                    &format!("Move to {destination}"),
                    x + 24.,
                    y + 102.,
                    14.,
                    Label,
                    t.secondary,
                );
            }
            Gantt => {
                let u = (w - 60.) / 14.;
                for day in [1, 4, 7, 10, 14] {
                    p.center(
                        &day.to_string(),
                        rect(x + 60. + u * (day - 1) as f32, y - 6., u, 15.),
                        12.,
                        Label,
                        t.secondary,
                    );
                }
                let shift = ui.animate(id, 40, v as f32, ui.feel.glide).clamp(0., 4.);
                for (i, (task, start, dur)) in
                    [("Design", 0., 5.), ("Build", 3., 4.), ("Test", 7., 3.)]
                        .into_iter()
                        .enumerate()
                {
                    let top = y + 13. + 16. * i as f32;
                    p.text(task, x, top + 5., 13., Label, t.ink);
                    p.round(
                        rect(x + 60. + (shift + start) * u, top, u * dur, 10.),
                        4.,
                        mix(t.secondary, t.accent, 0.35 + 0.32 * i as f32),
                    )
                }
                ui.stepper(
                    p,
                    id,
                    row(65., 44.),
                    "project start day",
                    &if ui.moonrise() {
                        format!("Start · June {}", v + 1)
                    } else {
                        format!("June {}", v + 1)
                    },
                );
                for key in [id, id + 1] {
                    ui.describe(
                        key,
                        format!(
                            "Design starts June {}. Build June {}. Test June {}.",
                            v + 1,
                            v + 4,
                            v + 8
                        ),
                    )
                }
            }
            Schedule => {
                for (i, s) in ["M", "T", "W", "T", "F", "S", "S"].iter().enumerate() {
                    let on = self.flag(i);
                    ui.choice(p, id + i as Id, row(0., 44.).column(i, 7, 4.), s, on, Page);
                    ui.describe(
                        id + i as Id,
                        format!("{} selected days", self.bits.count_ones()),
                    );
                    ui.hits.last_mut().unwrap().label = WEEKDAYS[i].into();
                    if on && !ui.moonrise() {
                        let a = row(0., 44.).column(i, 7, 4.);
                        p.round(rect(a.cx() - 4., a.bottom() - 7., 8., 2.), 1., t.accent)
                    }
                }
                let count = self.bits.count_ones();
                msg(
                    p,
                    62.,
                    &format!("{count} {} a week", if count == 1 { "day" } else { "days" }),
                )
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
                let clock = format!("00:{left:02}");
                if ui.couture() {
                    let urgency = if self.active && left <= 5 {
                        accent()
                    } else {
                        t.ink
                    };
                    p.couture_text(rect(x, y + 4., w - 136., 36.), &clock, urgency);
                } else {
                    p.text(&clock, x, y + 22., 31., Display, t.ink);
                }
                let finished = self.clock >= 30.;
                alt(
                    p,
                    ui,
                    0,
                    rect(r.right() - 122., y, 122., 44.),
                    if self.active {
                        "Stop & reset"
                    } else if finished {
                        "Restart"
                    } else {
                        "Start 30 s"
                    },
                );
                let track = if ui.moonrise() && !self.active {
                    Theme {
                        accent: t.rail,
                        ..t
                    }
                } else {
                    t
                };
                p.progress(
                    if ui.couture() {
                        row(64., 3.)
                    } else {
                        row(62., 7.)
                    },
                    1. - self.clock / 30.,
                    track,
                );
                if finished {
                    msg(p, 79., "Time’s up");
                    ui.describe(id, "Countdown finished")
                } else {
                    ui.describe(id, format!("{left} seconds remaining"))
                }
            }
            Chat | Comment => {
                let chat = self.kind == Chat;
                let last = self.items.last().unwrap();
                let parent = if chat {
                    &self.items[self.items.len() - 2]
                } else {
                    &self.items[0]
                };
                let reply = if !chat && self.items.len() == 1 {
                    "Thanks, Mira!"
                } else {
                    last
                };
                if chat {
                    for (i, s) in [parent, reply].iter().enumerate() {
                        let width = (p.width(s, 14., Body) + 24.).min(w - 16.);
                        let left = if i == 0 { x } else { r.right() - width };
                        let a = rect(left, y - 3. + i as f32 * 30., width, 27.);
                        p.round(
                            a,
                            12.,
                            if i == 0 {
                                mix(t.well, t.secondary, 0.12)
                            } else {
                                mix(t.well, t.accent, 0.21)
                            },
                        );
                        fit(p, rect(left + 11., a.y, width - 22., a.h), s, 14., t.ink);
                    }
                } else {
                    p.avatar(x + 12., y + 11., 12., "MC", t);
                    fit(p, rect(x + 34., y - 2., w - 34., 25.), parent, 15., t.ink);
                    p.glyph(Glyph::Undo, x + 39., y + 39., 14., t.secondary);
                    fit(
                        p,
                        rect(x + 56., y + 26., w - 56., 26.),
                        reply,
                        15.,
                        t.secondary,
                    );
                }
                edit_message(ui, p, id, r, chat, &mut self.field);
                ui.describe(id, format!("{parent} {reply}"));
            }
            People | Avatar => {
                let people = self.kind == People;
                let names = ["Mira", "Jules", "Aki", "Ren", "Liv"];
                let visible = if people { v + 1 } else { (v + 1).min(3) };
                for (i, s) in ["MC", "JD", "AK", "RW", "LG"]
                    .iter()
                    .take(visible)
                    .enumerate()
                {
                    let x = x + 18. + i as f32 * 30.;
                    let arrive = (self.pulse * 1.6 - i as f32 * 0.14).clamp(0., 1.);
                    let y = y + 16. - hop(arrive) * 2.;
                    p.avatar(x, y, 16., s, t);
                    if people {
                        if ui.moonrise() {
                            p.dot(x + 11., y + 11., 5., t.paper);
                            p.dot(x + 11., y + 11., 3., t.ink)
                        } else {
                            p.dot(x + 11., y + 11., 5., t.accent)
                        }
                    }
                }
                if !people && v >= 3 {
                    p.avatar(x + 108., y + 16., 16., &format!("+{}", v - 2), t)
                }
                let list = names[..=v].join(", ");
                fit(p, row(34., 20.), &list, 14., t.secondary);
                let summary = format!(
                    "{} {}",
                    v + 1,
                    if people {
                        "online"
                    } else if v == 0 {
                        "member"
                    } else {
                        "members"
                    }
                );
                ui.stepper(p, id, row(62., 44.), "demo group size", &summary);
                for key in [id, id + 1] {
                    ui.describe(key, format!("{summary}. {list}"))
                }
            }
            Slides => {
                if ui.moonrise() {
                    p.moonrise_scene(row(-8., 69.), t, v, self.pulse)
                } else {
                    chrome::ridge(p, row(-8., 74.), t, v, self.pulse);
                }
                ui.pager(
                    p,
                    id,
                    row(61., 45.),
                    "slide",
                    &format!("Slide {} of 5", v + 1),
                )
            }
            Player | Scope => {
                let f = self.clock / if self.kind == Player { 12. } else { 3. };
                let data: Vec<_> = (0..48)
                    .map(|i| {
                        ((i as f32 * 0.45 + phase * 2.).sin() * 0.23 + 0.6)
                            * (1. - ((i as f32 - 24.) / 27.).abs())
                    })
                    .collect();
                if ui.couture() {
                    let clock = format!("0:{:02}", self.clock.floor() as u32);
                    let width = w.min(320.) * 0.3;
                    p.couture_text(rect(x, y + 7., width, 30.), &clock, t.ink);
                    p.waveform(rect(x + width + 15., y, w - width - 15., 44.), &data, f, t);
                } else {
                    p.waveform(row(0., 44.), &data, f, t);
                }
                let action = match (self.kind == Player, self.active) {
                    (true, false) => Item::new("Play waveform", Play),
                    (true, true) => Item::new("Pause", Pause),
                    (false, false) => Item::new("Sweep", Play),
                    (false, true) => Item::new("Stop", Stop),
                };
                ui.action_button(p, id, row(57., 45.), action, ui.couture(), None)
            }
            Compare => {
                let a = row(0., 68.);
                if ui.moonrise() {
                    p.moonrise_scene(a, t, 1, 1.)
                } else {
                    chrome::ridge(p, a, t, 1, 1.);
                }
                let cut = x + 13. + (w - 26.) * v as f32 / 100.;
                p.tint_right(a, cut, t);
                p.line(&[(cut, y), (cut, y + 65.)], 1.7, t.ink);
                ui.precise_slider(p, id, row(67., 39.), "Compare tint", (0., 100.), v as f32);
                // The image divider and the rail share one value and one focus stop.
                // Keep the rail's horizontal mapping while extending pickup over the image.
                if let Some(hit) = ui.hits.last_mut().filter(|hit| hit.id == id) {
                    hit.rect = row(0., 106.);
                }
                ui.describe(id, format!("{v}% original, {}% tinted", 100 - v))
            }
            Roll => {
                let spring = if ui.couture() {
                    Spring::new(240., 31.)
                } else {
                    Spring::new(52., 15.)
                };
                let f = ui.animate(id, 4, v as f32, spring);
                let number = format!("{:04}", f.round() as usize);
                if ui.couture() {
                    let heat = ((v as f32 - f).abs() / 10.).min(1.);
                    p.couture_text(
                        rect(x, y + 3., w - 122., 42.),
                        &number,
                        mix(t.ink, accent(), heat),
                    );
                    ui.describe(id, format!("Count {v}"));
                } else {
                    p.text(&number, x, y + 24., 39., Display, t.ink);
                }
                alt(p, ui, 0, rect(r.right() - 108., y, 108., 48.), "Add 27")
            }
            Loaders if ui.moonrise() => {
                let progress = self.load_progress();
                let status = match progress {
                    None if self.value == 1 => "Loading cancelled".to_string(),
                    None => "Audio preview".to_string(),
                    Some(1.) => "Preview ready".to_string(),
                    Some(f) => format!("Loading preview · {}%", (f * 100.) as u32),
                };
                // Fixed peaks from the demo preview. The reveal never regenerates them.
                const PEAKS: [f32; 60] = [
                    0.07, 0.12, 0.2, 0.11, 0.32, 0.51, 0.41, 0.31, 0.43, 0.76, 0.94, 0.71, 0.83,
                    0.42, 0.25, 0.15, 0.24, 0.13, 0.35, 0.52, 0.46, 0.69, 0.54, 0.36, 0.39, 0.22,
                    0.16, 0.13, 0.08, 0.12, 0.17, 0.25, 0.45, 0.37, 0.64, 0.83, 0.72, 0.97, 0.69,
                    0.51, 0.44, 0.23, 0.32, 0.18, 0.25, 0.39, 0.54, 0.63, 0.48, 0.56, 0.42, 0.32,
                    0.18, 0.29, 0.24, 0.13, 0.18, 0.12, 0.09, 0.06,
                ];
                p.moonrise_wave_preview(row(-9., 37.), &PEAKS, progress, ui.reduced, t);
                fit(p, row(30., 23.), &status, 15., t.secondary);
                alt(
                    p,
                    ui,
                    0,
                    row(59., 43.),
                    if self.active {
                        "Cancel"
                    } else if progress.is_none() {
                        "Load preview"
                    } else {
                        "Replay"
                    },
                );
                ui.describe(id, status);
            }
            Loaders => {
                p.spinner(rect(x, y, 44., 44.), phase * 1.6, t);
                for i in 0..7 {
                    let k = (i as f32 * 0.55 - phase * 6.).cos();
                    p.dot(
                        x + 76. + i as f32 * 17.,
                        y + 22. + 3. * k,
                        4.,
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
                p.dot(
                    first.cx() + (first.w + 6.) * marker,
                    first.bottom() + 8.,
                    2.,
                    t.accent,
                );
                for (i, g) in [Moon, Hills, Star, Pencil, Glyph::Settings]
                    .iter()
                    .enumerate()
                {
                    let a = row(8., 59.).column(i, 5, 6.);
                    let key = id + i as Id;
                    let name = ["Night", "Scenes", "Saved", "Write", "Settings"][i];
                    ui.register(key, a, name, Role::Choice(v == i));
                    let h = ui.hover_amount(key);
                    let neighbor = hover.is_some_and(|j| j.abs_diff(i as Id) == 1);
                    let adjacent = ui.animate(key, 41, neighbor as u8 as f32, ui.feel.hover);
                    let lift = if ui.reduced {
                        0.
                    } else {
                        4. * h + 1.5 * adjacent
                    };
                    let color = if i == v { t.accent } else { t.ink };
                    let mut face = a.shift(0., -lift);
                    if ui.moonrise() {
                        let d = ui
                            .animate(key, 42, ui.pressed(key) as u8 as f32, ui.feel.release)
                            .clamp(0., 1.);
                        face = face.shift(0., 2. * d);
                        p.round(face, 16., mix(t.well, t.ink, 0.06 * h));
                        if d > 0.02 && t.glass {
                            moonrise_contact(p, face, 16., t, d, 0.16);
                        }
                    } else {
                        p.surface(face, 12., mix(t.well, t.accent, 0.1 * h), t, Layer::Button);
                    }
                    ui.animated_glyph(p, key, *g, face.cx(), face.cy(), 22., color);
                }
            }
            Tiles => {
                for (i, label) in ["Focus", "Audio", "Sync"].iter().enumerate() {
                    let a = row(0., 85.).column(i, 3, 7.);
                    let b = ui.keycap(p, id + i as Id, a, label, false, ui.feel.release);
                    let on = self.flag(i);
                    ui.hits.last_mut().unwrap().role = Role::Toggle(on);
                    ui.animated_glyph(
                        p,
                        id + i as Id,
                        [Moon, Sine, Bolt][i],
                        b.cx(),
                        b.cy() - 12.,
                        21.,
                        if on { t.accent } else { t.secondary },
                    );
                    if on && !ui.moonrise() {
                        p.round(rect(b.cx() - 4., b.bottom() - 8., 8., 3.), 1.5, t.accent);
                    }
                    let face = if ui.moonrise() && !on { Body } else { Label };
                    p.center(label, b.shift(0., 18.), 15., face, t.ink)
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
                let spring = Spring::new(320., 12.);
                let a = rect(x, y, w, 55.);
                ui.register(id, a, "Replay spring", Role::Button);
                let pos = if self.active && !ui.reduced {
                    self.clock
                } else {
                    1.
                };
                let point = |u: f32| (x + 6. + u * (w - 12.), y + 47. - spring.sample(u) * 29.);
                if ui.moonrise() {
                    let points: [_; 97] = std::array::from_fn(|i| point(i as f32 / 96.));
                    p.line(&points, 1.8, t.rail);
                    let end = (pos * 96.).round() as usize;
                    if end > 0 {
                        p.line(&points[..=end], 1.8, t.accent);
                    }
                } else {
                    for i in 0..=48 {
                        let u = i as f32 / 48.;
                        let (x, y) = point(u);
                        p.dot(x, y, 1.5, if u <= pos { t.accent } else { t.secondary });
                    }
                }
                p.dot(
                    x + 6. + pos * (w - 12.),
                    y + 47. - spring.sample(pos) * 29.,
                    6.,
                    t.ink,
                );
                secondary(
                    ui,
                    p,
                    MOTION,
                    row(65., 44.).column(0, 2, 8.),
                    "Compare motion",
                );
                secondary(
                    ui,
                    p,
                    if ui.moonrise() { KEYBOARD_DEMO } else { PANEL },
                    row(65., 44.).column(1, 2, 8.),
                    "Open keyboard",
                );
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
                        if ui.moonrise() {
                            "Choose a suggested prompt"
                        } else {
                            "Choose a local prompt"
                        }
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
                if self.kind == Coverage {
                    for (i, (name, percent)) in [("Total", 87), ("Web", 73), ("Core", 95)]
                        .into_iter()
                        .enumerate()
                    {
                        let cy = if ui.moonrise() {
                            let hit = row(i as f32 * 36., 35.);
                            let key = id + i as Id;
                            ui.register(key, hit, name, Role::Choice(i == v));
                            let h = ui.hover_amount(key);
                            if h > 0.01 {
                                p.round(hit, 9., mix(t.paper, t.well, h));
                            }
                            hit.cy()
                        } else {
                            y + 8. + i as f32 * 21.
                        };
                        p.text(
                            name,
                            x,
                            cy,
                            14.,
                            Label,
                            if i == v { t.ink } else { t.secondary },
                        );
                        p.progress(
                            rect(x + 47., cy - 3., w - 92., 6.),
                            percent as f32 / 100.,
                            Theme {
                                accent: if i == v { t.accent } else { t.secondary },
                                ..t
                            },
                        );
                        let amount = format!("{percent}%");
                        if ui.couture() && i == v {
                            p.couture_text(
                                rect(r.right() - 39., cy - 7., 39., 14.),
                                &amount,
                                t.ink,
                            );
                        } else {
                            p.text(&amount, r.right() - 37., cy, 14., Label, t.ink);
                        }
                        ui.describe(id + i as Id, format!("{percent}% covered"));
                    }
                    if !ui.moonrise() {
                        ui.choices(p, id, row(69., 39.), &["Total", "Web", "Core"], v, Tab)
                    }
                } else {
                    let left = (100 - v) * 100;
                    let summary = if ui.moonrise() && left >= 1000 {
                        format!("{},{:03} of 10,000 tokens left", left / 1000, left % 1000)
                    } else {
                        format!("{left} of 10,000 tokens left")
                    };
                    if ui.couture() {
                        p.couture_text(row(0., 21.), &format!("{v}% used"), t.ink);
                    } else {
                        p.text(&format!("{v}% used"), x, y + 11., 18., Label, t.ink);
                    }
                    fit(p, row(26., 22.), &summary, 15., t.secondary);
                    ui.precise_slider(p, id, row(56., 44.), "Context used", (0., 100.), v as f32);
                    ui.describe(id, format!("{v}% used. {summary}"));
                }
            }
            Snippet => {
                for (i, line) in SNIPPET.lines().enumerate() {
                    fit(p, row(22. * i as f32, 21.), line, 14., t.ink)
                }
                let b = if ui.moonrise() {
                    rect(x, y + 57., 106., 42.)
                } else {
                    row(57., 46.)
                };
                alt(p, ui, 0, b, copied)
            }
            Log => {
                ui.disclosure(p, id, row(0., 42.), "Build output", v != 0);
                if v == 1 {
                    for (i, line) in [
                        "Compiled forma-engine",
                        "Warning · unused import",
                        "Build succeeded in 0.8 s",
                    ]
                    .iter()
                    .enumerate()
                    {
                        fit(
                            p,
                            if ui.moonrise() {
                                rect(x + 16., y + 45. + 21. * i as f32, w - 16., 20.)
                            } else {
                                row(45. + 21. * i as f32, 20.)
                            },
                            line,
                            14.,
                            if i == 1 { t.accent } else { t.secondary },
                        );
                    }
                    ui.describe(
                        id,
                        "Build succeeded in 0.8 seconds. One warning, unused import.",
                    );
                }
            }
            Pipeline => {
                let stage = if self.active {
                    (self.clock * 1.5) as usize
                } else if v == 1 {
                    3
                } else {
                    0
                };
                ui.describe(
                    id,
                    if self.active || v == 1 {
                        [
                            "Building",
                            "Build passed. Testing",
                            "Tests passed. Publishing",
                            "Build, tests and publish complete",
                        ][stage]
                    } else {
                        "Ready to simulate"
                    },
                );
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
                let n = if v == 0 { 24 } else { 28 };
                for i in 0..n {
                    let a = row(0., 25.).column(i, n, 3.);
                    let outage = i == 7 || (v == 1 && i == 19);
                    if ui.moonrise() {
                        if outage {
                            p.round(a, 2., t.accent)
                        } else {
                            p.round(
                                rect(a.x, a.cy() - 4., a.w, 8.),
                                2.,
                                mix(t.rail, t.secondary, 0.45),
                            );
                        }
                    } else if outage {
                        p.round(rect(a.x, a.cy() - 2., a.w, 4.), 1., t.secondary)
                    } else {
                        p.round(a, 2., t.accent)
                    }
                }
                let summary = if v == 0 {
                    "24 h  ·  1 outage  ·  1 h down"
                } else {
                    "7 days  ·  2 outages  ·  12 h down"
                };
                fit(p, row(30., 22.), summary, 15., t.ink);
                alt(
                    p,
                    ui,
                    0,
                    row(59., 45.),
                    if v == 0 {
                        "Show last 7 days"
                    } else {
                        "Show last 24 hours"
                    },
                );
                ui.describe(
                    id,
                    format!(
                        "{summary}. {} bars show downtime.",
                        if ui.moonrise() { "Tall" } else { "Short" }
                    ),
                );
            }
            Matrix => {
                let mut data = SAMPLE;
                if v == 1 {
                    data.reverse()
                }
                if ui.moonrise() {
                    p.moonrise_plot(row(0., 65.), Plot::Dots, &data, t)
                } else {
                    p.plot(row(0., 65.), Plot::Dots, &data, t);
                }
                alt(p, ui, 0, row(73., 36.), "Reverse")
            }
            Gauge => {
                let a = rect(x + 10., y + 9., 80., 80.);
                p.arc(a, 0.375, 0.75, 7., t.well);
                p.arc(a, 0.375, 0.75 * v as f32 / 100., 7., t.accent);
                if ui.couture() {
                    let value = format!("{v}%");
                    let width = p.couture_width(&value, 18.).min(54.);
                    p.couture_text(
                        rect(a.cx() - width / 2., a.cy() - 9., width, 18.),
                        &value,
                        t.ink,
                    );
                } else if ui.moonrise() {
                    p.center(&format!("{v}%"), a, 21., Display, t.ink);
                } else {
                    p.center(&v.to_string(), a, 24., Display, t.ink);
                }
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
                let peak = v.max(82);
                if ui.moonrise() {
                    ui.task_progress(p, id, row(20., 9.), v as f32 / 100.);
                    let px = x + (w - 2.) * peak as f32 / 100.;
                    p.round(rect(px, y + 13., 2., 23.), 1., t.ink);
                } else {
                    p.level_meter(row(7., 32.), v as f32 / 100., t);
                    let px = x + (w - 8.) * peak as f32 / 100.;
                    p.round(rect(px, y - 2., 8., 4.), 1., t.ink);
                }
                ui.precise_slider(p, id, row(54., 46.), "Level", (0., 100.), v as f32);
                ui.describe(id, format!("{v}%. Peak {peak}%"));
            }
            Events => {
                p.round(
                    rect(x, y + if ui.moonrise() { 41. } else { 20. }, w, 2.),
                    1.,
                    t.rail,
                );
                let mut count = 0;
                for (i, &k) in SAMPLE.iter().enumerate() {
                    let a = row(0., 42.).column(i, 16, 5.);
                    let h = k * 42.;
                    if v == 0 || k >= 0.6 {
                        if ui.moonrise() {
                            p.round(
                                rect(a.cx() - 1.25, a.bottom() - h, 2.5, h),
                                1.25,
                                if k >= 0.6 { t.accent } else { t.secondary },
                            )
                        } else {
                            p.round(rect(a.x, a.cy() - h / 2., a.w, h), 4., t.accent);
                        }
                        count += 1;
                    }
                }
                ui.toggle(
                    p,
                    id,
                    row(60., 44.),
                    &format!("Only peaks  ·  {count} events"),
                    v == 1,
                )
            }
            Readout => {
                if ui.couture() {
                    let digits = v.to_string();
                    let width = p.couture_width(&digits, 38.).min(w - 46.);
                    p.couture_text(rect(x, y + 1., width, 38.), &digits, accent());
                    p.text("Hz", x + width + 9., y + 29., 17., Label, t.secondary);
                } else if ui.moonrise() {
                    let digits = v.to_string();
                    let cell = p.width("0", 31., Display);
                    for (i, digit) in digits.chars().enumerate() {
                        p.center(
                            &digit.to_string(),
                            rect(x + i as f32 * cell, y, cell, 40.),
                            31.,
                            Display,
                            t.accent,
                        );
                    }
                    p.text(
                        "Hz",
                        x + digits.len() as f32 * cell + 7.,
                        y + 24.,
                        19.,
                        Label,
                        t.secondary,
                    );
                } else {
                    p.text(&format!("{v} Hz"), x, y + 20., 31., Display, t.accent);
                }
                ui.stepper(p, id, row(57., 46.), "frequency", "Tune");
                for key in [id, id + 1] {
                    ui.describe(key, format!("{v} Hz"))
                }
            }
            Typography => {
                if ui.couture() && v == 0 {
                    p.couture_text(row(0., 38.), "Moonrise", t.ink);
                } else {
                    p.text(
                        "Moonrise",
                        x,
                        y + 19.,
                        30.,
                        if v == 0 { Display } else { Body },
                        t.ink,
                    );
                }
                alt(
                    p,
                    ui,
                    0,
                    row(56., 44.),
                    if ui.moonrise() {
                        if v == 0 {
                            "Switch to Outfit"
                        } else if ui.couture() {
                            "Switch to Moonrise Display"
                        } else {
                            "Switch to Space Grotesk"
                        }
                    } else if v == 0 {
                        "Space Grotesk"
                    } else {
                        "Outfit"
                    },
                )
            }
            Icons => {
                let enlarged = v & 1 != 0;
                let family = v / 2;
                let (_, marks) = Glyph::FAMILIES[family];
                for (i, &g) in marks.iter().enumerate() {
                    let size = if enlarged { 28. } else { 18. };
                    let elapsed = (self.pulse * (Glyph::MOTION_STEPS + 10) as f32) as usize;
                    p.glyph_frame(
                        g,
                        row(0., 42.).column(i, 6, 0.).cx(),
                        y + 22.,
                        size,
                        t.accent,
                        if ui.playful() {
                            elapsed.saturating_sub(i * 2)
                        } else {
                            0
                        },
                    )
                }
                let actions = row(56., 44.);
                alt(
                    p,
                    ui,
                    0,
                    actions.column(0, 2, 8.),
                    if enlarged { "Actual size" } else { "Enlarge" },
                );
                alt(
                    p,
                    ui,
                    1,
                    actions.column(1, 2, 8.),
                    Glyph::FAMILIES[(family + 1) % Glyph::FAMILIES.len()].0,
                )
            }
            Badge => {
                if ui.moonrise() {
                    let a = rect(x, y, 102., 34.);
                    p.round(a, 17., t.well);
                    p.center(
                        if v == 1 { "Published" } else { "Draft" },
                        a,
                        15.,
                        Label,
                        if v == 1 { t.ink } else { t.secondary },
                    );
                } else {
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
                }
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
                if ui.moonrise() {
                    let h = ui.hover_amount(id);
                    let d = ui.animate(id, 42, ui.pressed(id) as u8 as f32, ui.feel.release);
                    let a = row(0., 98.).inset(d);
                    p.round(a, 17., mix(t.well, t.ink, 0.04 * h));
                    if d > 0.02 && t.glass {
                        moonrise_contact(p, a, 17., t, d, 0.16);
                    }
                    p.glyph(Glyph::Right, x + 78., y + 27., 13., t.secondary);
                } else {
                    p.surface(row(0., 98.), 17., t.well, t, Layer::Button);
                }
                let first = v == 64;
                let delta = if first { "+12%" } else { "−6%" };
                let title = if first { "8,206 views" } else { "1,425 saves" };
                ui.describe(
                    id,
                    format!("{title} over 16 days. {delta} against the previous period."),
                );
                p.text(
                    &format!("16 days  ·  {delta}"),
                    x + w * 0.52,
                    y + 77.,
                    14.,
                    Label,
                    t.secondary,
                );
                p.text(
                    if first { "Views" } else { "Saves" },
                    x + 18.,
                    y + 27.,
                    15.,
                    Body,
                    t.secondary,
                );
                let amount = ui.animate(id, 40, (!first) as u8 as f32, ui.feel.glide);
                let value = if first { "8,206" } else { "1,425" };
                if ui.couture() {
                    let phase = amount.clamp(0., 1.);
                    let heat = 4. * phase * (1. - phase);
                    p.couture_text(
                        rect(x + 18., y + 44., w * 0.52 - 30., 35.),
                        value,
                        mix(t.ink, accent(), heat),
                    );
                } else {
                    p.text(value, x + 18., y + 63., 28., Display, t.ink);
                }
                let data = std::array::from_fn::<_, 16, _>(|i| {
                    SAMPLE[i] * (1. - amount) + SAMPLE[15 - i] * amount
                });
                p.plot(
                    rect(x + w * 0.52, y + 14., w * 0.42, 44.),
                    Plot::Line,
                    &data,
                    t,
                )
            }
            _ => unreachable!(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn icon_gallery_cycles_without_losing_zoom() {
        let mut demo = Example::new(Icons);
        demo.activate(0);
        for family in 0..Glyph::FAMILIES.len() {
            assert_eq!(demo.value, family * 2 + 1);
            demo.activate(1);
        }
        assert_eq!(demo.value, 1);
        demo.activate(0);
        assert_eq!(demo.value, 0);
    }

    #[test]
    fn pause_preserves_position_but_stop_resets_the_sweep() {
        for kind in [Player, Scope] {
            let mut demo = Example::new(kind);
            demo.activate(0);
            demo.clock = 1.25;
            demo.activate(0);
            assert!(!demo.active);
            let position = if kind == Player { 1.25 } else { 0. };
            assert_eq!(demo.clock, position);
            demo.activate(0);
            assert!(demo.active);
            assert_eq!(demo.clock, position);
        }
    }
}
