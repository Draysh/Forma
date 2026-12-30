//! Two views of the same stable clip IDs. Filtering never touches the edit.
use super::*;
const ROW: f32 = 36.;
const ROOT: Id = 20000;
pub const FIRST: Id = 21000;
pub const LAST: Id = FIRST + COUNT - 1;
pub const FIND: Id = 800;
const TREE: Id = 801;
const TABLE: Id = 802;
const NAME: Id = 803;
const NUMBER: Id = 804;
const CLEAR: Id = 805;
const BACK: Id = 806;
const FORWARD: Id = 807;

#[derive(Default)]
pub struct Index {
    pub table: bool,
    tree: TreeIndex,
    flat: TreeIndex,
    sort: Option<(Id, bool)>,
    query: String,
    pub list: ScrollArea,
    pub bounds: Rect,
    ready: bool,
}
impl Index {
    fn prepare(&mut self) {
        if self.ready {
            return;
        }
        self.ready = true;
        self.tree = TreeIndex::new((0..8).flat_map(|group| {
            std::iter::once((ROOT + group, 0, title(group))).chain(
                (group..COUNT)
                    .step_by(8)
                    .map(|id| (FIRST + id, 1, title(id))),
            )
        }));
        self.list.edge_fade = 12.;
        self.sort(NUMBER, false);
    }
    fn sort(&mut self, id: Id, descending: bool) {
        let mut rows: Vec<_> = (0..COUNT)
            .map(|file| (FIRST + file, 0, title(file)))
            .collect();
        if id == NAME {
            // Order takes numerically within each named series.
            let series = (0..8).map(title).collect::<Vec<_>>();
            rows.sort_unstable_by_key(|row| (&series[((row.0 - FIRST) % 8) as usize], row.0))
        }
        if descending {
            rows.reverse()
        }
        self.flat = TreeIndex::new(rows);
        self.sort = Some((id, descending));
        self.list.seek_row(0, ROW);
    }
    fn index(&mut self) -> &mut TreeIndex {
        if self.table {
            &mut self.flat
        } else {
            &mut self.tree
        }
    }
    pub fn first(&mut self, query: &str) -> Option<Id> {
        self.prepare();
        self.index()
            .rows(query)
            .iter()
            .find_map(|&(id, _)| id.checked_sub(FIRST))
    }
    pub fn activate(&mut self, id: Id) -> bool {
        match id {
            TREE | TABLE => {
                self.table = id == TABLE;
                self.list.seek_row(0, ROW);
            }
            NAME | NUMBER => self.sort(id, self.sort == Some((id, false))),
            BACK | FORWARD => {
                self.list
                    .scroll(self.bounds.h * if id == BACK { -1. } else { 1. });
            }
            ROOT..=20007 => self.tree.toggle(id),
            _ => return false,
        }
        true
    }
    pub fn page_size(&self) -> i32 {
        (self.bounds.h / ROW).max(1.) as i32
    }
    pub fn step(&mut self, focus: Id, delta: i32) -> Option<Id> {
        let rows = if self.table {
            self.flat.rows(&self.query)
        } else {
            self.tree.rows(&self.query)
        };
        let i = rows.iter().position(|&(id, _)| id == focus)?;
        let mut j = i.saturating_add_signed(delta as isize).min(rows.len() - 1);
        if !self.query.trim().is_empty() && rows[j].0 < FIRST {
            let from = if delta < 0 { 0..j } else { j..rows.len() };
            j = if delta < 0 {
                from.rev().find(|&k| rows[k].0 >= FIRST)
            } else {
                from.into_iter().find(|&k| rows[k].0 >= FIRST)
            }
            .unwrap_or_else(|| rows.iter().position(|&(id, _)| id >= FIRST).unwrap_or(i));
        }
        let y = j as f32 * ROW;
        if y < self.list.offset() {
            self.list.seek_row(j, ROW)
        } else if y + ROW > self.list.offset() + self.bounds.h {
            self.list
                .seek_row((j + 1).saturating_sub((self.bounds.h / ROW) as usize), ROW)
        }
        Some(rows[j].0)
    }
    pub fn paint(
        &mut self,
        ui: &mut Controls,
        p: &mut Canvas,
        r: Rect,
        field: &mut TextField,
        current: Id,
    ) {
        self.prepare();
        let t = ui.theme;
        let query = field.value();
        if query != self.query {
            self.query = query.to_string();
            self.list.seek_row(0, ROW);
        }
        let clear = !query.is_empty();
        let filtering = !query.trim().is_empty();
        let w = if clear { r.w - 37. } else { r.w };
        ui.text_input(
            p,
            FIND,
            rect(r.x, r.y + 3., w, 34.),
            Item::new("Filter files", Glyph::Search),
            field,
            false,
        );
        if clear {
            media_action(
                ui,
                p,
                CLEAR,
                rect(r.right() - 34., r.y + 3., 34., 34.),
                Item::new("Clear filter", Glyph::Close),
                None,
            )
        }
        let rows = if self.table {
            self.flat.rows(&self.query)
        } else {
            self.tree.rows(&self.query)
        };
        let y = r.y + 46.;
        for (i, id, label, g) in [
            (
                2.,
                TREE,
                "Folder tree",
                if ui.couture() {
                    Glyph::FileTree
                } else {
                    Glyph::Folder
                },
            ),
            (
                1.,
                TABLE,
                "File table",
                if ui.couture() {
                    Glyph::DataTable
                } else {
                    Glyph::MenuBars
                },
            ),
        ] {
            media_action(
                ui,
                p,
                id,
                rect(r.right() - i * 36., y, 36., 34.),
                Item::new(label, g),
                Some(self.table == (id == TABLE)),
            )
        }
        let top = y + if self.table { 68. } else { 38. };
        let area = rect(r.x, top, r.w, ((r.bottom() - top) / ROW).floor() * ROW);
        let count = rows.len();
        let scroll = count as f32 * ROW > area.h;
        let offset = self.list.offset();
        let first = (offset / ROW).floor() as usize;
        let last = (first + (area.h / ROW) as usize).min(count);
        let summary = if count == 0 {
            "0".into()
        } else if scroll {
            format!("{}–{last}", (first + 1).min(last))
        } else if self.table && count == 1 {
            "1 file".into()
        } else if self.table {
            format!("{count} files")
        } else {
            "Folders".into()
        };
        p.text(&summary, r.x + 6., y + 17., 13., Label, t.secondary);
        if scroll {
            for (i, id, label, g, enabled) in [
                (4., BACK, "Previous page", Glyph::Left, offset > 0.1),
                (
                    3.,
                    FORWARD,
                    "Next page",
                    Glyph::Right,
                    offset + area.h + 0.1 < count as f32 * ROW,
                ),
            ] {
                ui.with_state(view::state(enabled), |ui| {
                    media_action(
                        ui,
                        p,
                        id,
                        rect(r.right() - i * 36., y, 36., 34.),
                        Item::new(label, g),
                        None,
                    )
                });
            }
        }
        if self.table {
            let sort = self.sort.unwrap();
            let right = r.right() - 10. - if scroll { 12. } else { 0. };
            for (id, label, b) in [
                (NAME, "Name", rect(r.x, top - 32., r.w - 68., 32.)),
                (NUMBER, "ID", rect(r.right() - 68., top - 32., 68., 32.)),
            ] {
                ui.register(id, b, &format!("Sort by {label}"), Role::Button);
                let ink = if sort.0 == id { t.accent } else { t.secondary };
                let x = if id == NAME {
                    r.x + if ui.couture() { 21. } else { 8. }
                } else {
                    right - p.width(label, 13., Label)
                };
                let end = p.text(label, x, b.cy(), 13., Label, ink);
                if id == sort.0 {
                    p.glyph(
                        if sort.1 { Glyph::Down } else { Glyph::Up },
                        if id == NAME { end + 11. } else { x - 11. },
                        b.cy(),
                        11.,
                        ink,
                    );
                    ui.describe(id, if sort.1 { "Descending" } else { "Ascending" });
                }
            }
        }
        self.bounds = area;
        if rows.is_empty() {
            p.center("No matching files", area, 15., Label, t.secondary)
        }
        let table = self.table;
        self.list
            .show_rows(ui, p, area, rows.len(), ROW, |ui, p, i, row| {
                let (id, depth) = rows[i];
                let folder = id < FIRST;
                let file = id - if folder { ROOT } else { FIRST };
                let active = if folder {
                    rows.get(i + 1).is_some_and(|v| v.1 > depth)
                } else {
                    file == current
                };
                let name = title(file);
                let b = row.inset(1.);
                if folder && filtering {
                    ui.with_state(ControlState::ReadOnly, |ui| {
                        ui.register(id, b, &format!("{name} folder"), Role::Choice(active))
                    })
                } else {
                    let label = if folder {
                        format!("{name} folder")
                    } else {
                        name.clone()
                    };
                    ui.register(id, b, &label, Role::Choice(active))
                }
                let h = ui.hover_amount(id);
                let emphasis = if folder {
                    0.
                } else {
                    ui.selection_amount(id, active)
                };
                if emphasis > 0.001 || h > 0.001 {
                    let tint = emphasis * 0.16 + (1. - emphasis) * h * 0.08;
                    if ui.couture() {
                        p.round(b, 8., mix(t.paper, t.ink, tint * 0.54));
                    } else {
                        p.round(b, 9., mix(t.paper, t.accent, tint));
                    }
                }
                let ink = if ui.couture() {
                    if table && emphasis > 0.005 {
                        p.dot(b.x + 9., b.cy(), 3. * emphasis, t.accent);
                    }
                    t.ink
                } else {
                    mix(t.ink, t.accent, emphasis)
                };
                let x = if folder {
                    p.glyph(
                        if active { Glyph::Down } else { Glyph::Right },
                        b.x + 10.,
                        b.cy(),
                        11.,
                        t.secondary,
                    );
                    ui.animated_glyph(p, id, Glyph::Folder, b.x + 33., b.cy(), 17., t.accent);
                    if !clear {
                        let count = (COUNT / 8).to_string();
                        p.text(
                            &count,
                            b.right() - 9. - p.width(&count, 13., Body),
                            b.cy(),
                            13.,
                            Body,
                            t.secondary,
                        );
                    }
                    b.x + 50.
                } else if table {
                    let serial = (file + 1).to_string();
                    p.text(
                        &serial,
                        b.right() - 9. - p.width(&serial, 13., Body),
                        b.cy(),
                        13.,
                        Body,
                        t.secondary,
                    );
                    ui.describe(id, format!("File {}", file + 1));
                    b.x + if ui.couture() { 20. } else { 7. }
                } else {
                    ui.animated_glyph(
                        p,
                        id,
                        Glyph::Hills,
                        b.x + 36.,
                        b.cy(),
                        15.,
                        mix(t.secondary, t.accent, emphasis),
                    );
                    b.x + 52.
                };
                p.text(
                    &name,
                    x,
                    b.cy(),
                    14.,
                    if folder || (ui.couture() && active) {
                        Label
                    } else {
                        Body
                    },
                    ink,
                );
            });
    }
}

impl Studio {
    pub(crate) fn submit_filter(&mut self) {
        if let Some(file) = self
            .reel
            .room
            .files
            .first(self.components.file_filter.value())
        {
            self.reel.open_clip(file);
            self.ui.focus = Some(PLAY);
            self.scroll = Some(0.);
        }
    }
    pub(crate) fn file_action(&mut self, action: Action) -> bool {
        let Action::Activate(id) = action else {
            return false;
        };
        if id == CLEAR {
            let f = &mut self.components.file_filter;
            f.select(0, usize::MAX);
            f.replace("");
            self.ui.focus = Some(FIND);
            return true;
        }
        if id == FIND {
            self.ui.focus = Some(FIND);
            return true;
        }
        if (FIRST..=LAST).contains(&id) {
            self.reel.open_clip(id - FIRST);
            return true;
        }
        self.reel.room.files.activate(id)
    }
}
