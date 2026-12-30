//! Compact, searchable recipes for the shared controls. Each example
//! names the public primitive it uses and supplies a small drawing call.
use super::*;

pub(super) struct Recipe {
    setup: &'static str,
    pub method: &'static str,
    pub(super) note: &'static str,
    pub(super) owner: &'static str,
    pub(super) args: &'static [&'static str],
}

// Use the same expression for the clipboard and compile check. The explicit
// parameter names keep the expressions in the caller's macro hygiene context.
macro_rules! recipes {
    ($demo:expr, |$ui:ident, $p:ident, $id:ident, $r:ident, $field:ident|
     $($kind:ident => $note:literal, $obj:ident.$method:ident($($args:expr),*);)+) => {{
        #[cfg(test)]
        let _check = |$ui:&mut Controls, $p:&mut Canvas, $id:Id, $r:Rect, $field:&mut TextField| {
            match $demo {
                $($kind => { $obj.$method($($args),*); })+
            }
        };
        match $demo {
            $($kind => Recipe {
                setup: "",
                method: stringify!($method),
                note: $note,
                owner: stringify!($obj),
                args: &[$(stringify!($args)),*],
            },)+
        }
    }}
}

impl Demo {
    pub(super) fn moon_matches(self, term: &str) -> bool {
        self.matches(term)
            || self.moon_title().to_lowercase().contains(term)
            || self.moon_recipe().matches(term)
            || self.profile_recipe(true).matches(term)
            || (self == Histogram && "histogramstyle::silk".contains(term))
    }

    pub(super) fn moon_title(self) -> &'static str {
        match self {
            Loading => "Preset loading",
            Loaders => "Waveform reveal",
            _ => self.title(),
        }
    }

    pub(super) fn profile_recipe(self, couture: bool) -> Recipe {
        let mut r = self.moon_recipe();
        if couture {
            r.setup = "    ui.set_couture(true);\n";
            match self {
                Histogram => {
                    r.setup = "    ui.set_couture(true);\n    ui.histogram_style = HistogramStyle::Silk;\n";
                    r.note = "Allow 94 px height. Bin 10 returns index 9.";
                }
                Loading => {
                    r.owner = "ui";
                    r.method = "preset_loader";
                    r.args = &[
                        "p",
                        "id",
                        "r",
                        r#""Nocturne""#,
                        "LoadState::Running { elapsed: 1.2, fraction: Some(0.4) }",
                    ];
                    r.note="Allow 104 px. Use None for unknown progress. The host starts, cancels or replays the job.";
                }
                Tree => {
                    r.method = "tree_branch";
                    r.note =
                        "Indent child rows and keep their expansion state when a parent closes.";
                }
                Popover | Menu => {
                    r.method = "action_popover";
                    r.args = if self == Menu {
                        &[
                            "p",
                            "id",
                            "r",
                            r#"Item::new("Mira · Personal", Glyph::Account)"#,
                            r#"Item::new("Use Studio", Glyph::ArrowRight)"#,
                            "true",
                        ]
                    } else {
                        &[
                            "p",
                            "id",
                            "r",
                            r#"Item::new("Remove from list", Glyph::Remove)"#,
                            r#"Item::new("Remove", Glyph::Remove)"#,
                            "true",
                        ]
                    };
                    r.note="Allow 98 px height. Use id for the trigger, id + 1 to cancel and id + 2 to confirm.";
                }
                Typography => {
                    r.method = "couture_text";
                    r.args = &["r", r#""Moonrise""#, "ui.theme.ink"];
                    r.note = "For short titles, set the bounds to the capital height.";
                }
                Roll => {
                    r.args = &["id", "4", "27.", "Spring::new(240., 31.)"];
                }
                Segments => {
                    r.method = "couture_modes";
                    r.args = &["p", "id", "r", r#"&["Soft", "Snap", "Bounce"]"#, "1"];
                    r.note = "Use consecutive IDs and keep the selected index in your model.";
                }
                Slider => {
                    r.method = "couture_intensity";
                    r.args = &["p", "id", "r", r#""Slider""#, "64."];
                    r.note = "Allow 100 pixels of height for the percentage and track.";
                }
                _ => {}
            }
        }
        r
    }
    pub(super) fn moon_recipe(self) -> Recipe {
        let mut r = self.recipe();
        match self {
            Segments => {
                r.args = &[
                    "p",
                    "id",
                    "r",
                    r#"&["Soft", "Snap", "Bounce"]"#,
                    "&[Glyph::Fluid, Glyph::Bolt, Glyph::Bounce]",
                    "Some(1)",
                ];
            }
            Progress => r.method = "moonrise_progress_ring",
            Task | Loading => {
                r.method = "moonrise_spinner";
                r.note = "Pass elapsed seconds. Hold the mark still for reduced motion and show the current status alongside.";
                r.args = &["r", "0.25", "ui.theme"];
            }
            Loaders => {
                r.method = "moonrise_wave_preview";
                r.note = "Use None for idle and Some(1.) for ready. Keep a text status alongside.";
                r.args = &[
                    "r",
                    "&[0.2, 0.8, 0.4, 0.6]",
                    "Some(0.93)",
                    "ui.reduced",
                    "ui.theme",
                ];
            }
            Trend | Cloud | Heat | Radial | Parts | Candles | Matrix => {
                r.method = "moonrise_plot";
                if self == Cloud {
                    r.note = "One reading sets both height and bubble size for each run.";
                }
            }
            _ => {}
        }
        r
    }

    pub(super) fn recipe(self) -> Recipe {
        recipes!(self, |ui,p,id,r,field|
            Segments => "Reserve one ID per option. Use None for a custom value.", ui.segments_with_icons(p, id, r, &["Soft", "Snap", "Bounce"], &[Glyph::Feather, Glyph::Bolt, Glyph::Bounce], Some(1));
            Chips => "Keep a flag per filter so several chips can stay active.", ui.choice(p, id, r, "Music", true, ChoiceStyle::Chip);
            Aspect => "Supply width and height pairs, then the selected index.", ui.aspect_ratios(p, id, r, &[(1, 1), (4, 3), (16, 9)], 1);
            Rating => "Reserve five IDs. The first selects one star.", ui.rating(p, id, r, 4);
            Radios => "Bind a single index to a row of mutually exclusive cards.", ui.choices(p, id, r, &["Personal", "Team"], 1, ChoiceStyle::Card);
            Switches => "Flip the stored flag on Activate. A checkbox uses the same inputs.", ui.toggle(p, id, r, "Notifications", true);

            Buttons => "Use None for a labeled action or Some for an icon toggle.", ui.action_button(p, id, r, Item::new("Copy", Glyph::Copy), true, None);
            Reactions => "Draw the count on the returned face so it follows the press.", ui.keycap(p, id, r, "Love", false, ui.feel.release);
            Confirm => "Arm on the first click and expire the second action after a delay.", ui.button(p, id, r, "Archive preset");
            Task => "Use a phase in turns. Stop requesting frames when work ends.", p.spinner(r, 0.25, ui.theme);
            Toggles => "Store each formatting switch separately to combine styles.", ui.choice(p, id, r, "Bold", true, ChoiceStyle::Page);
            Split => "Give the default action and format picker separate IDs.", ui.button(p, id, r, "Prepare PNG");

            Name => "Keep TextField in your model. The final flag shows its count.", ui.text_input(p, id, r, Item::new("Preset name", Glyph::Pencil), field, true);
            Number => "Parse on commit. Clamp the value before updating the model.", ui.text_input(p, id, r, Item::new("Frames", Glyph::Hash), field, false);
            Tags => "On Enter, trim the field and append a removable chip.", ui.text_input(p, id, r, Item::new("Add a tag", Glyph::Hash), field, false);
            Code => "Use a six-character field and validate digits on submission.", ui.code_input(p, id, r, "One-time code", field);
            Search => "Filter as the field changes. Keep each result ID stable.", ui.text_input(p, id, r, Item::new("Find a city", Glyph::Search), field, false);
            Seed => "Keep the numeric seed to reproduce the same pattern.", ui.text_input(p, id, r, Item::new("Seed", Glyph::Hash), field, false);

            Slider => "Apply the Set value to your model during each drag.", ui.precise_slider(p, id, r, "Volume", (0., 100.), 64.);
            Steps => "Use one index per stop, starting at zero.", ui.scale_slider(p, id, r, "Step", ScaleTrack::Steps(7), 3);
            Ratio => "The two portions always add up to 100.", ui.scale_slider(p, id, r, "Ratio", ScaleTrack::Ratio, 64);
            Gradient => "Use a value from 0 to 100 to sample the theme ramp.", ui.scale_slider(p, id, r, "Tint", ScaleTrack::Gradient, 64);
            Histogram => "Use one index per bin. Normalize the heights from 0 to 1.", ui.scale_slider(p, id, r, "Bin", ScaleTrack::Histogram(&[0.24,0.42,0.38,0.54,0.67,0.45,0.32,0.45,0.64,0.54,0.49,0.65,0.84,0.72,0.69,0.88]), 9);
            Ruler => "The ruler covers 0 to 100 pixels.", ui.scale_slider(p, id, r, "Scale", ScaleTrack::Ruler, 64);

            Date => "Day one uses the first ID. Start the week on Monday.", ui.calendar(p, id, r, Month { label: "June 2026", first_weekday: 0, days: 30 }, (14, 14));
            Range => "Pass inclusive start and end days within the visible month.", ui.calendar(p, id, r, Month { label: "June 2026", first_weekday: 0, days: 30 }, (14, 20));
            Palette => "Choose a named RGB swatch and update the theme accent.", ui.swatches(p, id, r, &[("Crimson", 0xff1744), ("Mint", 0x00e597)], 0);
            Time => "Three IDs. Use time_change to bind the wheels and 12-hour jump.", ui.time_picker(p, id, r, "Time", (9, 30));

            Tabs => "Match the active panel to the selected tab index.", ui.choices(p, id, r, &["Inbox", "Saved", "Sent"], 0, ChoiceStyle::Tab);
            Crumbs => "Give each ancestor a stable ID to restore its location.", ui.choice(p, id, r, "Studio", true, ChoiceStyle::Tab);
            Pages => "Use the first ID to go back and the second to advance.", ui.pager(p, id, r, "page", "Page 2 of 5");
            Stepper => "Pass the active stage as a zero-based index.", ui.steps(p, id, r, &["Pick", "Edit", "Review", "Send"], 1);
            Documents => "Reserve two IDs per file. Select at id and close at id + 1.", ui.document_tab(p, id, r, "night.rs", true);
            Toolbar => "Use one bit per tool. The lowest bit controls the first.", ui.toolbar(p, id, r, &[Item::new("Draw", Glyph::Pencil), Item::new("Like", Glyph::Heart)], 1);

            Dialog => "Limit focus to both actions. Return it to the opener on close.", ui.dialog(p, id, r, "Archive preset?", "You can restore it later.", "Archive");
            Sheet => "Anchor the dialog to the visible lower edge when scrolling.", ui.dialog(p, id, r, "Export settings", "Use the current palette.", "Apply settings");
            Popover => "Keep the trigger fixed as confirm and cancel actions appear.", ui.disclosure(p, id, r, "Remove from list", true);
            Tooltip => "Reveal hints on keyboard focus as well as hover.", p.badge(r, "Tap to pin this hint", ui.theme.accent, ui.theme);
            Hover => "Pair initials with a name. Let a tap pin the card.", p.avatar(r.cx(), r.cy(), 17., "MC", ui.theme);
            Menu => "Keep the current account visible while the menu is open.", ui.disclosure(p, id, r, "Mira · Personal", false);

            Toast => "Show remaining undo time as a fraction from one to zero.", p.progress(r, 0.75, ui.theme);
            Banner => "Store the dismissed state and keep a way to restore it.", p.badge(r, "Update available", ui.theme.accent, ui.theme);
            Progress => "Use a square area. Both bar and ring expect a fraction.", p.progress_ring(r, 0.64, 5., ui.theme);
            Loading => "Match placeholder rows to content. Freeze phase for reduced motion.", p.skeleton(r, 3, 0.25, ui.theme);
            Checklist => "Use a bit per task. A value of five checks the first and third.", ui.checklist(p, id, r, &["Create", "Invite", "Publish"], 5);
            Empty => "Provide one clear action to create the first item.", ui.button(p, id, r, "Save first preset");

            Table => "Sort rows in your model. Pass the column and reverse flag.", ui.table(p, id, r, &["Name", "Size"], &[&["Orbit", "32"], &["Lunar", "18"]], (1, true));
            Tree => "Keep child expansion state when collapsing the parent.", ui.disclosure(p, id, r, "Presets", true);
            Accordion => "Keep a single expanded ID for exclusive sections.", ui.disclosure(p, id, r, "Keyboard shortcuts", false);
            Timeline => "Set the current milestone with a zero-based index.", p.timeline(r, &["Design", "Build", "Release"], 1, ui.theme);
            Order => "Move the selected row in your list and redraw the new order.", ui.reorder_list(p, id, r, &["Sketch".into(), "Polish".into(), "Ship".into()]);
            Filter => "Use one selected index to filter the visible collection.", ui.choices(p, id, r, &["All", "Open", "Closed"], 0, ChoiceStyle::Chip);

            Trend => "Use normalized samples in time order. Reuse them for bars.", p.plot(r, Plot::Line, &[0.2, 0.6, 0.3, 0.9], ui.theme);
            Cloud => "Samples set height. The next sample sets bubble size.", p.plot(r, Plot::Bubbles, &[0.2, 0.6, 0.3, 0.9], ui.theme);
            Heat => "Use seven rows of intensity samples, starting from the bottom.", p.plot(r, Plot::Heatmap, &[0.4;196], ui.theme);
            Radial => "Provide one value per axis, starting at twelve o'clock.", p.plot(r, Plot::Radar, &[0.8, 0.4, 0.6, 0.5, 0.9], ui.theme);
            Parts => "A split bar divides the width by the sum of all samples.", p.plot(r, Plot::Split, &[1., 0.74, 0.55, 0.29, 0.16], ui.theme);
            Candles => "This miniature chart uses consecutive values and stylized wicks.", p.plot(r, Plot::Candles, &[0.4, 0.8, 0.5, 0.9], ui.theme);

            Week => "Supply the first day number and a selected weekday index.", ui.weekdays(p, id, r, 8, 2);
            Board => "Animate the card position and leave its hit area fixed.", ui.animate(id, 40, 1., ui.feel.glide);
            Gantt => "Move the start date and keep each task duration fixed.", ui.stepper(p, id, r, "start day", "Start June 8");
            Schedule => "One flag per weekday lets several days stay selected.", ui.choice(p, id, r, "Monday", true, ChoiceStyle::Page);
            Plan => "Bind the checked mask to the current project.", ui.checklist(p, id, r, &["Sketch", "Test", "Share"], 1);
            Counter => "Divide remaining seconds by total time for the progress bar.", p.progress(r, 0.5, ui.theme);

            Chat => "Retain the draft until the reply is accepted.", ui.text_input(p, id, r, Item::new("Reply", Glyph::Pencil), field, false);
            Comment => "Keep one draft per thread and clear it after submission.", ui.text_input(p, id, r, Item::new("Comment", Glyph::Pencil), field, false);
            People => "Give each member a stable ID when animating presence.", p.avatar(r.cx(), r.cy(), 19., "MC", ui.theme);
            Slides => "Advance with the two stepper IDs and clamp to the slide count.", ui.pager(p, id, r, "slide", "1 / 5");
            Player => "Pass sample heights and a playback fraction for a silent view.", p.waveform(r, &[0.2, 0.8, 0.4, 0.6], 0.5, ui.theme);
            Compare => "Map the normalized slider value to the image split point.", ui.precise_slider(p, id, r, "Compare tint", (0., 100.), 64.);

            Roll => "Round only when drawing so the spring retains its velocity.", ui.animate(id, 40, 27., Spring::new(52., 15.));
            Loaders => "Drive phase from elapsed time and stop updates at completion.", p.spinner(r, 0.5, ui.theme);
            Dock => "Move icons on hover while keeping their interactive bounds fixed.", ui.keycap(p, id, r, "Night", false, ui.feel.release);
            Tiles => "Center the icon and label on the same moving face.", ui.keycap(p, id, r, "Focus", false, ui.feel.release);
            Keys => "Reserve one ID per key. Send both key down and release.", ui.key_row(p, id, r, &["A", "S", "D", "F"], KeyStyle::default());
            SpringLab => "Pair stiffness and damping to tune the return.", ui.animate(id, 40, 1., Spring::new(320., 12.));

            Reason => "Keep optional steps behind a disclosure.", ui.disclosure(p, id, r, "Show steps", false);
            Tools => "Reveal the operation and its result on request.", ui.disclosure(p, id, r, "Read file", false);
            Sources => "Let readers expand references in place.", ui.disclosure(p, id, r, "View sources", true);
            Model => "Keep the model index separate from the displayed label.", ui.segments(p, id, r, &["Small", "Medium", "Large"], Some(1));
            Suggest => "Bind each suggestion to its own editable prompt.", ui.choices(p, id, r, &["Shorten", "Explain", "Retry"], 0, ChoiceStyle::Chip);
            Context => "Divide used capacity by the model limit.", p.progress(r, 0.64, ui.theme);

            Snippet => "Send the source string to the platform clipboard on activation.", ui.button(p, id, r, "Copy");
            Log => "Reveal the most recent output when the log opens.", ui.disclosure(p, id, r, "Build output", true);
            Pipeline => "Advance the active stage only when the previous task finishes.", p.timeline(r, &["Build", "Test", "Publish"], 1, ui.theme);
            Flags => "Commit each feature flag on Activate.", ui.toggle(p, id, r, "Instant search", true);
            Coverage => "Bind the bar to the selected report's coverage fraction.", p.progress(r, 0.87, ui.theme);
            Uptime => "Space samples evenly by dividing the available width.", p.round(r.column(0, 32, 3.), 2., ui.theme.accent);

            Matrix => "Each normalized sample generates one column of dots.", p.plot(r, Plot::Dots, &[0.1, 0.5, 0.8, 0.4], ui.theme);
            Gauge => "Angles use turns. Multiply a three-quarter arc by the value.", p.arc(r, 0.375, 0.75 * 0.64, 7., ui.theme.accent);
            Level => "Use equal columns to display the active share of the scale.", p.round(r.column(0, 32, 3.), 2., ui.theme.accent);
            Events => "Keep sample order fixed when dimming values below a threshold.", ui.toggle(p, id, r, "Only peaks", true);
            Readout => "Pair a formatted frequency with two tuning buttons.", ui.stepper(p, id, r, "frequency", "Tune");
            Scope => "Sweep across the samples by varying progress from zero to one.", p.waveform(r, &[0.1, 0.5, 0.9, 0.3], 0.6, ui.theme);

            Typography => "Use Display for titles and Body for longer labels.", p.text("Moonrise", r.x, r.cy(), 30., FontStyle::Display, ui.theme.ink);
            Icons => "Use Canvas::glyph for the same outlines at any scale. Browse Glyph::FAMILIES for the full set.", p.glyph(Glyph::Play, r.cx(), r.cy(), 20., ui.theme.accent);
            Badge => "Pair the status color with a readable label.", p.badge(r, "Published", ui.theme.accent, ui.theme);
            Avatar => "Draw the last member on top to preserve the outline.", p.avatar(r.cx(), r.cy(), 19., "MC", ui.theme);
            Metric => "Use the same sample order for the total and its trend.", p.plot(r, Plot::Line, &[0.2, 0.6, 0.3, 0.9], ui.theme);
            Expandable => "Keep the summary visible in both disclosure states.", ui.disclosure(p, id, r, "Night at the lake", false);
        )
    }

    pub(super) fn matches(self, term: &str) -> bool {
        self.title().to_lowercase().contains(term) || self.recipe().matches(term)
    }
}

impl Recipe {
    fn matches(&self, term: &str) -> bool {
        self.method.contains(term)
            || term.split_once("::").is_some_and(|(owner, method)| {
                let target = if self.owner == "ui" {
                    "controls"
                } else {
                    "canvas"
                };
                target == owner && self.method.starts_with(method)
            })
    }

    pub(super) fn snippet(&self) -> String {
        let mut params = vec![];
        if !self.setup.is_empty()
            || self.owner == "ui"
            || self.args.iter().any(|arg| arg.starts_with("ui."))
        {
            params.push("ui: &mut Controls");
        }
        for (name, ty) in [
            ("p", "p: &mut Canvas<'_>"),
            ("id", "id: Id"),
            ("r", "r: Rect"),
            ("field", "field: &mut TextField"),
        ] {
            if self.owner == name
                || self
                    .args
                    .iter()
                    .any(|arg| *arg == name || arg.starts_with(&format!("{name}.")))
            {
                params.push(ty);
            }
        }
        let args = self.args.join(", ");
        let args = if args.len() + self.method.len() > 86 {
            format!("\n        {},\n    ", self.args.join(",\n        "))
        } else {
            args
        };
        format!(
            "use forma_engine::*;\n\nfn draw_{}({}) {{\n{}    {}.{}({});\n}}\n",
            self.method,
            params.join(", "),
            self.setup,
            self.owner,
            self.method,
            args
        )
    }
    pub(super) fn paint(
        &self,
        ui: &mut Controls,
        p: &mut Canvas,
        id: Id,
        r: Rect,
        title: &str,
        notice: Option<(Id, bool, f32)>,
    ) {
        let t = ui.theme;
        let size = 15.;
        let mut y = r.y + 3.;
        let mut line = String::new();
        for word in self.note.split_whitespace() {
            if !line.is_empty()
                && p.width(&line, size, Body) + p.width(" ", size, Body) + p.width(word, size, Body)
                    > r.w
            {
                p.text(&line, r.x, y, size, Body, t.secondary);
                line.clear();
                y += 20.;
            }
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(word);
        }
        p.text(&line, r.x, y, size, Body, t.secondary);
        let b = rect(r.x, r.y + 62., r.w, 40.);
        let method = format!(
            "{}::{}",
            if self.owner == "ui" {
                "Controls"
            } else {
                "Canvas"
            },
            self.method
        );
        let label = format!("Copy Rust for {title}. {method}. {}", self.note);
        let face = ui.keycap(p, id, b, &label, false, ui.feel.release);
        let (shown, glyph) = match notice {
            Some((key, true, age)) if key == id && age > 0. => ("Copied", Done),
            Some((key, false, age)) if key == id && age > 0. => ("Try again", Copy),
            _ => (method.as_str(), Copy),
        };
        let size = 15_f32.min(15. * (face.w - 55.) / p.width(shown, 15., Label).max(1.));
        p.text(shown, face.x + 14., face.cy(), size, Label, t.accent);
        p.glyph(glyph, face.right() - 22., face.cy(), 18., t.ink);
    }
}

#[test]
fn couture_recipes_enable_the_profile_without_changing_classic_copies() {
    for (_, _, demos) in GROUPS {
        for demo in *demos {
            let code = demo.profile_recipe(true).snippet();
            assert!(code.contains("ui.set_couture(true);"));
            assert!(code.contains("ui: &mut Controls"));
            assert!(!demo.recipe().snippet().contains("set_couture"));
        }
    }
    assert!(Histogram
        .profile_recipe(true)
        .snippet()
        .contains("HistogramStyle::Silk"));
    assert!(Histogram.moon_matches("silk"));
    assert!(Segments.moon_matches("controls::couture_modes"));
    assert_eq!(Slider.profile_recipe(true).method, "couture_intensity");
    assert_eq!(Slider.recipe().method, "precise_slider");
}
