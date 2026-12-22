//! The NaviCust, edited: a part taken from the list, or off the board, is
//! held over the board, by the keys or the mouse, turned and compressed,
//! and put down where it fits.

use super::{colors, grid_cells, Grid};
use crate::edit::{acts_of, matches, no_acts, set_left, Do, EditKey, Editor, Hints, Keys, Page};
use crate::rows::{color, list, one_line};
use crate::{Detail, EditPage, EditRow, EditView, GhostCell, RowActs, Tab};
use tango_gamesupport_common_dataview::model::{Edit, NavicustEdit, SaveModel};
use tango_gamesupport_common_dataview::rom::{self, NavicustPartColor};
use tango_gamesupport_common_dataview::save::NavicustPart;
use tango_i18n::t;
use tango_ui::{Control, Direction, Key};
use unic_langid::LanguageIdentifier;

/// How far the wheel goes for a quarter turn of the part held.
const NOTCH: i32 = 40;

/// What the list of parts sorts by.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sort {
    Id,
    Name,
    Color,
}

const SORTS: [Sort; 3] = [Sort::Id, Sort::Name, Sort::Color];

/// A part held over the NaviCust, by the square its middle is over; and,
/// if it was taken from the NaviCust, where it was. The mouse holds it
/// `grab` from its middle, by the square it was picked up at.
#[derive(Clone)]
struct Held {
    id: usize,
    rot: u8,
    compressed: bool,
    column: isize,
    row: isize,
    from: Option<NavicustPart>,
    grab: (isize, isize),
}

#[derive(Default)]
pub struct NavicustPage {
    held: Option<Held>,
    /// The wheel's way since its last quarter turn of the part held.
    wheel: i32,
    /// What each row of the list of parts is.
    entries: Vec<usize>,
}

impl NavicustPage {
    fn main_key(&self, ed: &Editor) -> Do {
        Do::Focus(Key::new(self.main(ed.phone), 0))
    }

    /// A part taken from the list, to be put on the NaviCust.
    fn hold(&mut self, ed: &Editor, id: usize) -> Vec<Do> {
        let Some(grid) = Grid::of(ed.model) else { return vec![] };
        let full = ed.model.save.view_navicust();
        if full.is_some_and(|v| (0..v.count()).all(|i| v.navicust_part(i).is_some())) {
            return vec![Do::Say(t!(ed.lang, "edit-navicust-full"))];
        }
        // (One held already is put away for it, or, taken again, just put
        // away.)
        if self.held.take().is_some_and(|held| held.id == id) {
            let at = ed.focus.map_or(0, |k| k.index);
            return vec![Do::Focus(Key::new(Control::EditRight, at))];
        }
        self.held = Some(Held {
            id,
            rot: 0,
            compressed: false,
            column: grid.columns as isize / 2,
            row: grid.rows as isize / 2,
            from: None,
            grab: (0, 0),
        });
        vec![Do::Focus(Key::new(Control::EditGrid, 0))]
    }

    /// The part in a slot taken off to be put elsewhere: held by its
    /// middle, or by the square the mouse took it at.
    fn pick_up(&mut self, model: &SaveModel, slot: usize, at: Option<(isize, isize)>) -> Vec<Do> {
        let Some(part) = model.save.view_navicust().and_then(|v| v.navicust_part(slot)) else {
            return vec![];
        };
        let mut done: Vec<Do> = self.drop_held().into_iter().map(Do::Edit).collect();
        done.push(Do::Edit(Edit::Navicust(NavicustEdit::RemovePart { slot })));
        let (column, row) = (part.col as isize, part.row as isize);
        self.held = Some(Held {
            id: part.id,
            rot: part.rot,
            compressed: part.compressed,
            column,
            row,
            from: Some(part),
            grab: at.map_or((0, 0), |(c, r)| (column - c, row - r)),
        });
        done.push(Do::Focus(Key::new(Control::EditGrid, 0)));
        done
    }

    /// The part held let go of: back where it was, if it was installed.
    fn drop_held(&mut self) -> Option<Edit> {
        let part = self.held.take()?.from?;
        Some(Edit::Navicust(NavicustEdit::AddPart(part)))
    }

    /// The part held brought under the mouse, at a square: whether it
    /// moved.
    fn carry(&mut self, model: &SaveModel, column: isize, row: isize) -> bool {
        let (Some(grid), Some(held)) = (Grid::of(model), &mut self.held) else {
            return false;
        };
        let to = (
            (column + held.grab.0).clamp(0, grid.columns as isize - 1),
            (row + held.grab.1).clamp(0, grid.rows as isize - 1),
        );
        if (held.column, held.row) == to {
            return false;
        }
        (held.column, held.row) = to;
        true
    }

    fn turn_held(&mut self, model: &SaveModel, compress: bool) {
        let Some(held) = &mut self.held else { return };
        if !compress {
            held.rot = (held.rot + 1) % 4;
        } else if model
            .assets
            .navicust_part(held.id)
            .is_some_and(|p| can_compress(p.as_ref()))
        {
            held.compressed = !held.compressed;
        }
    }

    /// Enter over the NaviCust: the part held put where it is, if it fits.
    fn place_held(&mut self, ed: &Editor) -> Vec<Do> {
        let Some(held) = &self.held else { return vec![] };
        let Some((_, legal)) = ghost(ed.model, held) else {
            return vec![];
        };
        if !legal {
            return vec![Do::Say(t!(ed.lang, "edit-part-doesnt-fit"))];
        }
        let part = NavicustPart {
            id: held.id,
            col: held.column as u8,
            row: held.row as u8,
            rot: held.rot,
            compressed: held.compressed,
        };
        self.held = None;
        vec![Do::Edit(Edit::Navicust(NavicustEdit::AddPart(part))), self.main_key(ed)]
    }

    /// The part held put away: taken from the NaviCust, it stays off it.
    fn put_away(&mut self, ed: &Editor) -> Vec<Do> {
        self.held = None;
        vec![self.main_key(ed)]
    }
}

/// The save's slots with a part in them, in order.
fn installed(model: &SaveModel) -> Vec<usize> {
    let Some(view) = model.save.view_navicust() else {
        return vec![];
    };
    (0..view.count()).filter(|&i| view.navicust_part(i).is_some()).collect()
}

impl Page for NavicustPage {
    fn tab(&self) -> Tab {
        Tab::Navicust
    }

    /// (A phone has no room for the parts beside the board.)
    fn main(&self, phone: bool) -> Control {
        match phone {
            true => Control::EditGrid,
            false => Control::EditRight,
        }
    }

    fn sorts(&self, ed: &Editor) -> Vec<String> {
        let name = |sort| match sort {
            Sort::Id => t!(ed.lang, "navicust-sort-id"),
            Sort::Name => t!(ed.lang, "navicust-sort-name"),
            Sort::Color => t!(ed.lang, "navicust-sort-color"),
        };
        SORTS.into_iter().map(name).collect()
    }

    fn show(&mut self, ed: &Editor, view: &EditView) {
        let (lang, model) = (ed.lang, ed.model);
        view.set_page(EditPage::Navicust);
        view.set_holding(self.held.is_some());
        let Some(grid) = Grid::of(model) else { return };
        let Some(parts) = model.save.view_navicust() else {
            return;
        };
        view.set_columns(grid.columns as i32);
        view.set_rows(grid.rows as i32);
        view.set_command_line(grid.command_line as i32);
        view.set_cells(list(grid_cells(&grid)));
        match self.held.as_ref().and_then(|held| Some((held, ghost(model, held)?))) {
            Some((held, (cells, legal))) => {
                let has = |c: isize, r: isize| cells.contains(&(c, r));
                let squares = cells.iter().map(|&(c, r)| GhostCell {
                    column: c as i32,
                    row: r as i32,
                    top: !has(c, r - 1),
                    right: !has(c + 1, r),
                    bottom: !has(c, r + 1),
                    left: !has(c - 1, r),
                    corner: has(c + 1, r) && has(c, r + 1) && has(c + 1, r + 1),
                });
                view.set_ghost(list(squares.collect()));
                view.set_ghost_legal(legal);
                let info = model.assets.navicust_part(held.id);
                let (fill, line) = info
                    .as_ref()
                    .and_then(|p| p.color())
                    .map(|c| colors(&c))
                    .unwrap_or_default();
                view.set_ghost_color(color(fill));
                view.set_ghost_shade(color(line));
                view.set_can_compress(info.as_ref().is_some_and(|p| can_compress(p.as_ref())));
                view.set_compressed(held.compressed);
                view.set_ghost_plus(info.is_some_and(|p| !p.is_solid()));
            }
            None => view.set_ghost(list(vec![])),
        }
        let placed = (0..parts.count()).filter_map(|i| parts.navicust_part(i));
        let rows: Vec<EditRow> = placed.map(|part| part_row(lang, model, part.id)).collect();
        let count = rows.len();
        set_left(view, rows);
        view.set_left_title(t!(lang, "navicust-edit-grid").into());
        view.set_left_count(t!(lang, "navicust-edit-count", count = count as i64).into());
        view.set_left_short(false);
        view.set_counts(list(vec![]));

        let found = matches(ed.search);
        let mut ids: Vec<(usize, String)> = vec![];
        let mut per_name: std::collections::HashMap<String, usize> = Default::default();
        for id in 0..model.assets.num_navicust_parts() {
            let Some(info) = model.assets.navicust_part(id) else {
                continue;
            };
            if info.color().is_none() || !info.uncompressed_bitmap().iter().any(|&set| set) {
                continue;
            }
            let Some(name) = info.name().filter(|n| !n.trim().is_empty()) else {
                continue;
            };
            if !found(&name) {
                continue;
            }
            // (A ROM has many look-alikes of a part: a few are enough.)
            let seen = per_name.entry(name.clone()).or_default();
            if *seen >= 9 {
                continue;
            }
            *seen += 1;
            ids.push((id, name));
        }
        match SORTS.get(ed.sort).copied().unwrap_or(Sort::Id) {
            Sort::Name => ids.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0))),
            Sort::Color => {
                let rank = |id: usize| {
                    model
                        .assets
                        .navicust_part(id)
                        .and_then(|p| p.color())
                        .map_or(u8::MAX, |c| color_rank(&c))
                };
                ids.sort_by_key(|&(id, _)| (rank(id), id));
            }
            Sort::Id => {}
        }
        view.set_right(list(ids.iter().map(|(id, _)| part_row(lang, model, *id)).collect()));
        view.set_right_title(t!(lang, "edit-parts").into());
        self.entries = ids.into_iter().map(|(id, _)| id).collect();
    }

    fn detail(&self, ed: &Editor, at: Key) -> Option<Detail> {
        match at.id {
            Control::EditRight => self.entries.get(at.row()).map(|id| part_detail(ed.model, *id)),
            _ => self.held.as_ref().map(|held| part_detail(ed.model, held.id)),
        }
    }

    fn acts(&self, ed: &Editor, at: Key) -> RowActs {
        match at.id == Control::EditInstalled && at.row() < installed(ed.model).len() {
            true => RowActs {
                remove: true,
                ..acts_of(at)
            },
            false => no_acts(),
        }
    }

    fn does(&self, ed: &Editor, at: Key) -> Option<String> {
        match at.id {
            Control::EditInstalled => Some(t!(ed.lang, "hint-pick-up")),
            Control::EditRight => Some(t!(ed.lang, "hint-take")),
            _ => None,
        }
    }

    fn hints(&self, ed: &Editor) -> Hints {
        let Some(held) = &self.held else {
            return Hints::Row(crate::edit::row_hints(self, ed));
        };
        let lang = ed.lang;
        let compress = match held.compressed {
            true => t!(lang, "navicust-edit-uncompress"),
            false => t!(lang, "navicust-edit-compress"),
        };
        Hints::Only(vec![
            (Keys::Arrows, t!(lang, "hint-move")),
            (Keys::Enter, t!(lang, "hint-place")),
            (Keys::Edit(EditKey::Regular), t!(lang, "navicust-edit-rotate")),
            (Keys::Edit(EditKey::Compress), compress),
            (Keys::Edit(EditKey::Remove), t!(lang, "hint-remove")),
            (Keys::Back, t!(lang, "hint-cancel")),
        ])
    }

    fn activate(&mut self, ed: &Editor, at: Key) -> Vec<Do> {
        match at.id {
            Control::EditTurn | Control::EditCompress => {
                self.turn_held(ed.model, at.id == Control::EditCompress);
                vec![Do::Focus(Key::new(Control::EditGrid, 0))]
            }
            Control::EditPutAway => self.put_away(ed),
            Control::EditInstalled => match installed(ed.model).get(at.row()) {
                Some(&slot) => self.pick_up(ed.model, slot, None),
                None => vec![],
            },
            Control::EditRight => match self.entries.get(at.row()) {
                Some(&id) => self.hold(ed, id),
                None => vec![],
            },
            Control::EditGrid => self.place_held(ed),
            _ => vec![],
        }
    }

    fn key(&mut self, ed: &Editor, key: EditKey) -> Option<Vec<Do>> {
        match key {
            EditKey::Regular | EditKey::Compress => {
                self.turn_held(ed.model, key == EditKey::Compress);
                Some(vec![])
            }
            EditKey::Remove if ed.on(Control::EditGrid) => Some(self.put_away(ed)),
            EditKey::Remove if ed.on(Control::EditInstalled) => {
                let at = ed.focus.map_or(0, Key::row);
                let slot = installed(ed.model).get(at).copied();
                let remove = slot.map(|slot| Do::Edit(Edit::Navicust(NavicustEdit::RemovePart { slot })));
                Some(remove.into_iter().collect())
            }
            _ => None,
        }
    }

    /// (The part held goes with the keys.)
    fn go(&mut self, ed: &Editor, dir: Direction) -> Option<Vec<Do>> {
        if !ed.on(Control::EditGrid) {
            return None;
        }
        let held = self.held.as_mut()?;
        let (dc, dr) = match dir {
            Direction::Up => (0, -1),
            Direction::Down => (0, 1),
            Direction::Left => (-1, 0),
            Direction::Right => (1, 0),
        };
        let (columns, rows) = Grid::of(ed.model)
            .map(|g| (g.columns as isize, g.rows as isize))
            .unwrap_or((7, 7));
        held.column = (held.column + dc).clamp(0, columns - 1);
        held.row = (held.row + dr).clamp(0, rows - 1);
        Some(vec![])
    }

    /// (What is held put back; on a phone, the library left.)
    fn escape(&mut self, ed: &Editor) -> Option<Vec<Do>> {
        if self.held.is_some() {
            let back = self.drop_held().map(Do::Edit);
            return Some(back.into_iter().chain([self.main_key(ed)]).collect());
        }
        ed.adding.then(|| vec![self.main_key(ed)])
    }

    /// (Esc on the page leaves the editor.)
    fn home(&mut self, _ed: &Editor) -> Option<Key> {
        None
    }

    fn clear(&mut self, _ed: &Editor) -> Option<Edit> {
        Some(Edit::Navicust(NavicustEdit::ClearAll))
    }

    fn put_back(&mut self) -> Vec<Edit> {
        self.drop_held().into_iter().collect()
    }

    /// (The part held follows the mouse, and a click puts it down; with
    /// none held, a click picks up the part under it; a right click puts the
    /// part held away, or takes off the part under it.)
    fn grid_pointer(&mut self, ed: &Editor, what: i32, column: i32, row: i32) -> Option<Vec<Do>> {
        let (column, row) = (column as isize, row as isize);
        let slot = || Grid::of(ed.model)?.slot(column, row);
        // (The focus comes to the board with the part.)
        let grid = (!ed.on(Control::EditGrid)).then(|| Do::Focus(Key::new(Control::EditGrid, 0)));
        match (what, self.held.is_some()) {
            (0, true) => {
                let moved = self.carry(ed.model, column, row);
                (moved || grid.is_some()).then(|| grid.into_iter().collect())
            }
            (1, true) => {
                self.carry(ed.model, column, row);
                Some(grid.into_iter().chain(self.place_held(ed)).collect())
            }
            (1, false) => Some(self.pick_up(ed.model, slot()?, Some((column, row)))),
            // (Let go of where the pointer is: the focus stays on the board.)
            (2, true) => {
                self.held = None;
                Some(vec![])
            }
            (2, false) => Some(vec![Do::Edit(Edit::Navicust(NavicustEdit::RemovePart {
                slot: slot()?,
            }))]),
            _ => None,
        }
    }

    /// (The part held turned a quarter at each notch.)
    fn grid_wheel(&mut self, by: i32) -> bool {
        let Some(held) = &mut self.held else { return false };
        self.wheel += by;
        let mut turned = false;
        while self.wheel.abs() >= NOTCH {
            let back = self.wheel > 0;
            self.wheel -= NOTCH * self.wheel.signum();
            held.rot = (held.rot + if back { 3 } else { 1 }) % 4;
            turned = true;
        }
        turned
    }

    /// (The left button puts it back where it was, the right puts it away.)
    fn off_press(&mut self, ed: &Editor, button: i32) -> Vec<Do> {
        match button {
            2 => self.put_away(ed),
            _ => {
                let back = self.drop_held().map(Do::Edit);
                back.into_iter().chain([self.main_key(ed)]).collect()
            }
        }
    }
}

/// Where a part's color sorts: as the game's own palette lists them.
fn color_rank(color: &NavicustPartColor) -> u8 {
    use NavicustPartColor as C;
    match color {
        C::White => 0,
        C::Yellow => 1,
        C::Pink => 2,
        C::Red => 3,
        C::Blue => 4,
        C::Green => 5,
        C::Orange => 6,
        C::Purple => 7,
        C::Gray => 8,
    }
}

fn part_row(lang: &LanguageIdentifier, model: &SaveModel, id: usize) -> EditRow {
    let info = model.assets.navicust_part(id);
    let name = info
        .as_ref()
        .and_then(|p| p.name())
        .unwrap_or_else(|| t!(lang, "build-navicust-part-unknown", id = id as i64));
    let swatch = info.as_ref().and_then(|p| p.color()).map(|c| colors(&c).0);
    EditRow {
        swatch: swatch.map(color).unwrap_or_default(),
        plus: info.as_ref().is_some_and(|p| !p.is_solid()),
        name: name.into(),
        ..Default::default()
    }
}

fn part_detail(model: &SaveModel, id: usize) -> Detail {
    let info = model.assets.navicust_part(id);
    let text = info.as_ref().and_then(|p| p.description());
    Detail {
        name: info.and_then(|p| p.name()).unwrap_or_default(),
        text: text.map(|d| one_line(&d)).unwrap_or_default(),
        ..Default::default()
    }
}

/// Whether a part has another shape to be compressed to.
fn can_compress(part: &dyn rom::NavicustPart) -> bool {
    part.compressed_bitmap()
        .is_some_and(|shape| shape != part.uncompressed_bitmap())
}

/// The squares the part held covers (some may be off the board), and
/// whether it can go there: on the board, on nothing, not in its cut
/// corners, and not wholly in its ring.
fn ghost(model: &SaveModel, held: &Held) -> Option<(Vec<(isize, isize)>, bool)> {
    let grid = Grid::of(model)?;
    let info = model.assets.navicust_part(held.id)?;
    let bitmap = info
        .compressed_bitmap()
        .filter(|_| held.compressed)
        .unwrap_or_else(|| info.uncompressed_bitmap());
    let (h, w) = bitmap.dim();
    let mut offsets = vec![];
    for by in 0..h {
        for bx in 0..w {
            if bitmap[[by, bx]] {
                offsets.push((by, bx));
            }
        }
    }
    // (A quarter turn clockwise on a square: (y, x) to (x, n - 1 - y).)
    for _ in 0..held.rot % 4 {
        for o in offsets.iter_mut() {
            *o = (o.1, h - 1 - o.0);
        }
    }
    let middle = (h / 2) as isize;
    let mut cells = vec![];
    let mut legal = held.column >= 0 && held.row >= 0;
    let mut on_board = true;
    for (by, bx) in offsets {
        let column = held.column + bx as isize - middle;
        let row = held.row + by as isize - middle;
        cells.push((column, row));
        if column < 0 || row < 0 || column >= grid.columns as isize || row >= grid.rows as isize {
            legal = false;
            continue;
        }
        let cell = grid.cell(column as usize, row as usize);
        if cell.hidden || cell.part.is_some() {
            legal = false;
        }
        on_board &= cell.outside;
    }
    // (Wholly in the ring is off the board.)
    if grid.has_ring() && on_board {
        legal = false;
    }
    Some((cells, legal))
}
