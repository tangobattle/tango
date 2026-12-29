//! The NaviCust, edited, on the page Tango shares with Nettai
//! (`@tayne-battlenetwork/navicust.slint`): a program taken from the list,
//! or off the board, is held over the board, by the keys or the pointer,
//! turned and compressed, and put down where it fits.
//!
//! The list has each program once, with the colors it comes in to choose
//! from; a save knows each color of it as a part of its own, and a ROM has
//! some of those many times over.

use super::{colors, Grid};
use crate::edit::{matches, Do, EditKey, Editor, Hints, Keys, Page, Spot};
use crate::rows::{color, list, one_line};
use crate::{BoardCell, CellKind, ColorSlot, Crossing, EditView, EditorTab, PieceCell};
use crate::{ProgramColor, ProgramDetail, ProgramRow, ProgramState, Tab};
use std::collections::{HashMap, HashSet};
use tango_gamesupport_common_dataview::model::{rules, Edit, NavicustEdit, SaveModel};
use tango_gamesupport_common_dataview::rom::{self, NavicustPartColor};
use tango_gamesupport_common_dataview::save::NavicustPart;
use tango_i18n::t;
use tango_ui::{Control, Direction, Key, Part};
use tayne_battlenetwork::navicust::{boxed, cells, edges, rotate, Cell, Pointer, Shape, Wheel};

/// The colors a NaviCust takes with no bug: the color bar's slots.
pub(super) const BAR_SLOTS: usize = 4;

/// What the programs are sorted by, by their places in the page's own
/// (`Words.program-sorts`).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Sort {
    Id,
    Name,
    Color,
    Size,
}

const SORTS: [Sort; 4] = [Sort::Id, Sort::Name, Sort::Color, Sort::Size];

/// A program: the parts that are it, by their colors, in the ROM's order.
struct Program {
    name: String,
    description: String,
    shape: Shape,
    /// (Where it is another.)
    compressed: Option<Shape>,
    colors: Vec<(NavicustPartColor, Vec<usize>)>,
}

/// A part held over the board: how it lies, where its middle is from the
/// cell it is held by, and, if it was taken off the board, how it was there.
#[derive(Clone)]
struct Held {
    id: usize,
    rot: u8,
    compressed: bool,
    middle: Cell,
    from: Option<NavicustPart>,
}

#[derive(Default)]
pub struct NavicustPage {
    /// The game's programs, read once; and which of them the list has, for
    /// what it is searched for.
    programs: Option<Vec<Program>>,
    rows: Vec<usize>,
    /// The color chosen for a program, by its place among the program's.
    chosen: HashMap<usize, usize>,
    held: Option<Held>,
    /// The cell the part held is held over.
    at: Cell,
    /// The pointer is over the list with a part held.
    over_list: bool,
    wheel: Wheel,
    /// Why the last thing asked for wasn't done.
    notice: String,
    /// What the page moves by: parts taken up, turned (and which way last)
    /// and refused, counted; the last one put down, by its cells, counted.
    lifted: i32,
    turned: i32,
    back: bool,
    refused: i32,
    dropped: Vec<PieceCell>,
    drops: i32,
    /// The part held is being moved, not taken up.
    glide: bool,
}

/// A bitmap of the ROM's, as a shape.
fn shape_of(bitmap: &rom::NavicustBitmap) -> Shape {
    bitmap.rows().into_iter().map(|row| row.to_vec()).collect()
}

/// A part's shape, as it lies.
pub(super) fn shape(model: &SaveModel, id: usize, compressed: bool, rot: u8) -> Shape {
    let Some(info) = model.assets.navicust_part(id) else {
        return vec![];
    };
    let bitmap = info
        .compressed_bitmap()
        .filter(|_| compressed)
        .unwrap_or_else(|| info.uncompressed_bitmap());
    rotate(&shape_of(&bitmap), rot)
}

/// Whether a part has another shape to be compressed to.
fn compresses(model: &SaveModel, id: usize) -> bool {
    let info = model.assets.navicust_part(id);
    info.is_some_and(|part| {
        part.compressed_bitmap()
            .is_some_and(|shape| shape != part.uncompressed_bitmap())
    })
}

fn tone(color_of: &NavicustPartColor) -> slint::Color {
    color(colors(color_of).0)
}

/// The game's programs. (Two of one name with different shapes are two.)
fn programs(model: &SaveModel) -> Vec<Program> {
    let mut out: Vec<Program> = vec![];
    let mut places = HashMap::new();
    for id in 0..model.assets.num_navicust_parts() {
        let Some(info) = model.assets.navicust_part(id) else {
            continue;
        };
        let shape = info.uncompressed_bitmap();
        let (Some(color), Some(name)) = (info.color(), info.name()) else {
            continue;
        };
        if name.trim().is_empty() || !shape.iter().any(|&on| on) {
            continue;
        }
        let what = (name.clone(), info.is_solid(), shape, info.compressed_bitmap());
        let at = *places.entry(what).or_insert_with(|| {
            let small = info
                .compressed_bitmap()
                .filter(|small| *small != info.uncompressed_bitmap());
            out.push(Program {
                name,
                description: info.description().map(|d| one_line(&d)).unwrap_or_default(),
                shape: shape_of(&info.uncompressed_bitmap()),
                compressed: small.map(|small| shape_of(&small)),
                colors: vec![],
            });
            out.len() - 1
        });
        let of = &mut out[at].colors;
        match of.iter_mut().find(|(c, _)| *c == color) {
            Some((_, ids)) => ids.push(id),
            None => of.push((color, vec![id])),
        }
    }
    out
}

/// The parts placed, with the slot each is in.
fn placed(model: &SaveModel) -> Vec<(usize, NavicustPart)> {
    let Some(view) = model.save.view_navicust() else {
        return vec![];
    };
    (0..view.count())
        .filter_map(|slot| Some((slot, view.navicust_part(slot)?)))
        .collect()
}

/// Whether a part goes where `cells` are, with its middle at `middle`: on
/// the board, on nothing, not in its cut corners, and not wholly in its ring.
fn fits(grid: &Grid, cells: &[Cell], middle: Cell) -> bool {
    let on = |(x, y): Cell| (0..grid.columns as i32).contains(&x) && (0..grid.rows as i32).contains(&y);
    if !on(middle) || !cells.iter().all(|&cell| on(cell)) {
        return false;
    }
    let mut inside = false;
    for &(x, y) in cells {
        let cell = grid.cell(x as usize, y as usize);
        if cell.hidden || cell.part.is_some() {
            return false;
        }
        inside |= !cell.outside;
    }
    inside
}

/// A piece's cells, each from `from`, with where the piece ends.
fn piece(cells: &[Cell], from: Cell) -> Vec<PieceCell> {
    let of = |&(x, y): &Cell| {
        let at = edges((x, y), |cell| cells.contains(&cell));
        PieceCell {
            x: x - from.0,
            y: y - from.1,
            top: at.top,
            right: at.right,
            bottom: at.bottom,
            left: at.left,
            corner: at.within_bottom_right,
        }
    };
    cells.iter().map(of).collect()
}

/// The board's cells, with what is on them.
pub(super) fn board(grid: &Grid) -> Vec<BoardCell> {
    let cells = (0..grid.rows).flat_map(|y| (0..grid.columns).map(move |x| (x, y)));
    let cells = cells.map(|(x, y)| {
        let cell = grid.cell(x, y);
        let at = (x as i32, y as i32);
        let slot = |(x, y): Cell| grid.slot(x as isize, y as isize);
        let ends = edges(at, |other| slot(other) == slot(at));
        let crossing = |within| match (cell.part.is_some(), within) {
            (false, _) => Crossing::None,
            (true, true) => Crossing::Within,
            (true, false) => Crossing::Edge,
        };
        let (fill, _, solid) = cell.part.unwrap_or_default();
        BoardCell {
            kind: match (cell.hidden, cell.outside) {
                (true, _) => CellKind::None,
                (_, true) => CellKind::Out,
                _ => CellKind::Board,
            },
            filled: cell.part.is_some(),
            tone: color(fill),
            plus: !solid,
            top: ends.top,
            right: ends.right,
            bottom: ends.bottom,
            left: ends.left,
            top_left: crossing(ends.within_top_left),
            top_right: crossing(ends.within_top_right),
            bottom_left: crossing(ends.within_bottom_left),
            bottom_right: crossing(ends.within_bottom_right),
        }
    });
    cells.collect()
}

/// The color bar's boxes: the colors placed, then its empty slots.
pub(super) fn color_bar(grid: &Grid) -> Vec<ColorSlot> {
    let bar: Vec<_> = grid.bar.iter().flatten().collect();
    let slot = |at: usize| ColorSlot {
        tone: bar.get(at).map(|c| color(**c)).unwrap_or_default(),
        filled: at < bar.len(),
    };
    (0..bar.len().max(BAR_SLOTS)).map(slot).collect()
}

impl NavicustPage {
    /// Where the focus begins, and goes back to.
    fn main_key(&self, ed: &Editor) -> Do {
        Do::Focus(Key::new(self.main(ed.upright), 0))
    }

    fn index(grid: &Grid, (x, y): Cell) -> i32 {
        y * grid.columns as i32 + x
    }

    /// The focus on a cell, if it is one (BN6's corners aren't).
    fn focus_cell(grid: &Grid, at: Cell) -> Option<Do> {
        let real = !grid.cell(at.0 as usize, at.1 as usize).hidden;
        real.then(|| Do::Focus(Key::new(Control::Cell, NavicustPage::index(grid, at))))
    }

    /// The cell the focus is on.
    fn focused_cell(ed: &Editor, grid: &Grid) -> Option<Cell> {
        let at = ed.focus.filter(|key| key.id == Control::Cell)?.index;
        Some((at % grid.columns as i32, at / grid.columns as i32))
    }

    /// The program part `id` is, and the place of its color among its.
    fn program_of(&self, id: usize) -> Option<(usize, usize)> {
        self.programs.as_ref()?.iter().enumerate().find_map(|(at, program)| {
            let color = program.colors.iter().position(|(_, ids)| ids.contains(&id))?;
            Some((at, color))
        })
    }

    /// The color a program is in: the one chosen, or else a placed one's.
    fn color(&self, model: &SaveModel, program: usize) -> usize {
        self.chosen.get(&program).copied().unwrap_or_else(|| {
            let of = |(_, part): &(usize, NavicustPart)| self.program_of(part.id).filter(|(at, _)| *at == program);
            placed(model).iter().find_map(of).map_or(0, |(_, color)| color)
        })
    }

    /// The parts that are row `row`'s program, in the color it is in.
    fn parts(&self, model: &SaveModel, row: usize) -> Option<&[usize]> {
        let at = *self.rows.get(row)?;
        let (_, ids) = self.programs.as_ref()?.get(at)?.colors.get(self.color(model, at))?;
        Some(ids)
    }

    /// The slot of the last placed copy of row `row`'s program, in its color.
    fn last_copy(&self, model: &SaveModel, row: usize) -> Option<usize> {
        let ids = self.parts(model, row)?;
        let mut copies = placed(model).into_iter().filter(|(_, part)| ids.contains(&part.id));
        copies.next_back().map(|(slot, _)| slot)
    }

    /// The slot of the placed part the focus is on, or of its row's last copy.
    fn under_focus(&self, ed: &Editor) -> Option<usize> {
        let at = ed.focus?;
        if at.id == Control::Programs {
            return self.last_copy(ed.model, at.row());
        }
        let grid = Grid::of(ed.model)?;
        let (x, y) = NavicustPage::focused_cell(ed, &grid)?;
        grid.slot(x as isize, y as isize)
    }

    fn colors_of(&self, row: usize) -> usize {
        let program = self.rows.get(row).and_then(|&at| self.programs.as_ref()?.get(at));
        program.map_or(0, |program| program.colors.len())
    }

    fn choose_color(&mut self, row: usize, color: usize) -> bool {
        let there = color < self.colors_of(row);
        if there {
            self.chosen.insert(self.rows[row], color);
        }
        there
    }

    fn refuse(&mut self, why_not: String) -> Vec<Do> {
        self.refused += 1;
        self.notice = why_not;
        vec![]
    }

    /// A part held now, over `at`.
    fn lift(&mut self, held: Held, at: Cell) {
        self.held = Some(held);
        self.at = at;
        self.over_list = false;
        self.glide = false;
        self.lifted += 1;
        self.notice.clear();
    }

    /// Row `row`'s program taken, to be put on the board. (One held already
    /// is let go of for it.)
    fn take(&mut self, ed: &Editor, row: usize) -> Vec<Do> {
        let Some(grid) = Grid::of(ed.model) else { return vec![] };
        let Some(ids) = self.parts(ed.model, row).map(<[usize]>::to_vec) else {
            return vec![];
        };
        let back = self.drop_held();
        let on: Vec<usize> = placed(ed.model)
            .iter()
            .map(|(_, part)| part.id)
            .chain(back.as_ref().and_then(added))
            .collect();
        let slots = ed.model.save.view_navicust().map_or(0, |view| view.count());
        let mut done: Vec<Do> = back.into_iter().map(Do::Edit).collect();
        // (A save has only so many of one part: past that, one just like it.)
        let room = |id: &&usize| on.iter().filter(|on| on == id).count() < rules::MAX_COPIES_PER_PART;
        let Some(&id) = ids.iter().find(room).filter(|_| on.len() < slots) else {
            done.extend(self.refuse(t!(ed.lang, "edit-navicust-full")));
            return done;
        };
        let at = (grid.columns as i32 / 2, grid.rows as i32 / 2);
        let held = Held {
            id,
            rot: 0,
            compressed: false,
            middle: (0, 0),
            from: None,
        };
        self.lift(held, at);
        done.push(Do::Programs(false));
        done.extend(NavicustPage::focus_cell(&grid, at));
        done
    }

    /// The part on a cell taken off the board, held by that cell.
    fn pick_up(&mut self, model: &SaveModel, grid: &Grid, at: Cell) -> Vec<Do> {
        let Some(slot) = grid.slot(at.0 as isize, at.1 as isize) else {
            return vec![];
        };
        let Some(part) = model.save.view_navicust().and_then(|v| v.navicust_part(slot)) else {
            return vec![];
        };
        let held = Held {
            id: part.id,
            rot: part.rot,
            compressed: part.compressed,
            middle: (i32::from(part.col) - at.0, i32::from(part.row) - at.1),
            from: Some(part),
        };
        self.lift(held, at);
        let off = Do::Edit(Edit::Navicust(NavicustEdit::RemovePart { slot }));
        [off].into_iter().chain(NavicustPage::focus_cell(grid, at)).collect()
    }

    /// The part held let go of: back where it was, if it was on the board.
    fn drop_held(&mut self) -> Option<Edit> {
        self.over_list = false;
        let part = self.held.take()?.from?;
        Some(Edit::Navicust(NavicustEdit::AddPart(part)))
    }

    /// The part held back where it was, and the focus on the programs.
    fn let_go(&mut self, ed: &Editor) -> Vec<Do> {
        let back = self.drop_held().map(Do::Edit);
        self.notice.clear();
        back.into_iter().chain([self.main_key(ed)]).collect()
    }

    /// The part held put away: taken off the board, it stays off it.
    fn put_away(&mut self, ed: &Editor) -> Vec<Do> {
        self.held = None;
        self.over_list = false;
        self.notice.clear();
        vec![self.main_key(ed)]
    }

    /// The part held brought over a cell.
    fn carry(&mut self, grid: &Grid, at: Cell) -> Vec<Do> {
        self.at = at;
        self.glide = true;
        self.notice.clear();
        NavicustPage::focus_cell(grid, at).into_iter().collect()
    }

    /// The part held turned a quarter about the cell it is held by.
    fn turn(&mut self, clockwise: bool) {
        let Some(held) = &mut self.held else { return };
        let (x, y) = held.middle;
        (held.rot, held.middle) = match clockwise {
            true => ((held.rot + 1) % 4, (-y, x)),
            false => ((held.rot + 3) % 4, (y, -x)),
        };
        self.turned += 1;
        self.back = !clockwise;
        self.notice.clear();
    }

    fn compress(&mut self, model: &SaveModel) {
        if let Some(held) = self.held.as_mut().filter(|held| compresses(model, held.id)) {
            held.compressed = !held.compressed;
            self.glide = false;
            self.notice.clear();
        }
    }

    /// The part held put down where it is, if it fits.
    fn place(&mut self, ed: &Editor) -> Vec<Do> {
        let (Some(grid), Some(held)) = (Grid::of(ed.model), &self.held) else {
            return vec![];
        };
        let middle = (self.at.0 + held.middle.0, self.at.1 + held.middle.1);
        let on = cells(&shape(ed.model, held.id, held.compressed, held.rot), middle);
        if !fits(&grid, &on, middle) {
            return self.refuse(t!(ed.lang, "edit-part-doesnt-fit"));
        }
        let part = NavicustPart {
            id: held.id,
            col: middle.0 as u8,
            row: middle.1 as u8,
            rot: held.rot,
            compressed: held.compressed,
        };
        self.dropped = piece(&on, (0, 0));
        self.drops += 1;
        self.held = None;
        self.notice.clear();
        vec![Do::Edit(Edit::Navicust(NavicustEdit::AddPart(part)))]
    }

    fn show_board(&self, ed: &Editor, grid: &Grid) {
        let (view, model) = (&ed.navicust, ed.model);
        let on = placed(model);
        view.set_board(true);
        view.set_columns(grid.columns as i32);
        view.set_cells(list(board(grid)));
        view.set_command(grid.command_line as i32);
        let ring = i32::from(grid.has_ring());
        view.set_ring(grid.has_ring());
        view.set_board_x(ring);
        view.set_board_y(ring);
        view.set_board_columns(grid.columns as i32 - 2 * ring);
        view.set_board_rows(grid.rows as i32 - 2 * ring);
        view.set_placed(on.len() as i32);
        view.set_clearable(!on.is_empty() || self.held.as_ref().is_some_and(|held| held.from.is_some()));
        view.set_color_bar(list(color_bar(grid)));
        view.set_bar_slots(BAR_SLOTS as i32);
        let all = self.programs.iter().flatten().flat_map(|program| &program.colors);
        let all: HashSet<_> = all.map(|(color, _)| color).collect();
        view.set_bar_room(all.len().max(BAR_SLOTS) as i32);

        if let Some(held) = &self.held {
            let middle = (self.at.0 + held.middle.0, self.at.1 + held.middle.1);
            let on = cells(&shape(model, held.id, held.compressed, held.rot), middle);
            let info = model.assets.navicust_part(held.id);
            view.set_held_fits(fits(grid, &on, middle));
            view.set_held(list(piece(&on, self.at)));
            view.set_held_tone(
                info.as_ref()
                    .and_then(|p| p.color())
                    .map(|c| tone(&c))
                    .unwrap_or_default(),
            );
            view.set_held_plus(info.is_some_and(|p| !p.is_solid()));
            view.set_held_compresses(compresses(model, held.id));
            view.set_held_compressed(held.compressed);
            view.set_grab_x(self.at.0);
            view.set_grab_y(self.at.1);
            view.set_glide(self.glide);
        }
        view.set_holding(self.held.is_some());
        view.set_over_list(self.held.is_some() && self.over_list);
        view.set_lifted(self.lifted);
        view.set_turn_way(if self.back { -1 } else { 1 });
        view.set_turned(self.turned);
        view.set_refused_seq(self.refused);
        view.set_notice(self.notice.as_str().into());
        view.set_dropped(list(self.dropped.clone()));
        view.set_dropped_seq(self.drops);
    }

    fn show_list(&mut self, ed: &Editor, grid: &Grid) {
        let (view, model) = (&ed.navicust, ed.model);
        let found = matches(ed.search);
        let all = self.programs.as_deref().unwrap_or_default();
        let mut rows: Vec<usize> = (0..all.len()).filter(|&at| found(&all[at].name)).collect();
        let cells = |at: usize| all[at].shape.iter().flatten().filter(|&&on| on).count();
        // (By their first color; and by their order where they are alike.)
        match SORTS.get(ed.sort).copied().unwrap_or(Sort::Id) {
            Sort::Id => {}
            Sort::Name => rows.sort_by(|&a, &b| all[a].name.cmp(&all[b].name)),
            Sort::Color => rows.sort_by_key(|&at| all[at].colors[0].0.clone() as usize),
            Sort::Size => rows.sort_by_key(|&at| cells(at)),
        }
        if ed.descending {
            rows.reverse();
        }
        self.rows = rows;
        // (The parts partly in the ring.)
        let every = (0..grid.rows).flat_map(|y| (0..grid.columns).map(move |x| (x, y)));
        let outside: HashSet<usize> = every
            .filter(|&(x, y)| grid.cell(x, y).outside)
            .filter_map(|(x, y)| grid.slot(x as isize, y as isize))
            .collect();
        let on = placed(model);
        let row = |&at: &usize| {
            let program = &all[at];
            let color = self.color(model, at);
            let (shown, ids) = &program.colors[color];
            let copies: Vec<usize> = on
                .iter()
                .filter(|(_, p)| ids.contains(&p.id))
                .map(|(slot, _)| *slot)
                .collect();
            let held = self.held.as_ref().and_then(|held| self.program_of(held.id));
            let (shape, columns) = boxed(&program.shape);
            let (compressed, compressed_columns) = program.compressed.as_ref().map(boxed).unwrap_or_default();
            ProgramRow {
                name: program.name.as_str().into(),
                tone: tone(shown),
                plus: model.assets.navicust_part(ids[0]).is_some_and(|p| !p.is_solid()),
                state: match () {
                    _ if held.is_some_and(|(program, _)| program == at) => ProgramState::Held,
                    _ if copies.iter().any(|slot| outside.contains(slot)) => ProgramState::Out,
                    _ if !copies.is_empty() => ProgramState::Placed,
                    _ => ProgramState::None,
                },
                copies: copies.len() as i32,
                colors: list(
                    program
                        .colors
                        .iter()
                        .map(|(c, _)| ProgramColor { tone: tone(c) })
                        .collect(),
                ),
                color: color as i32,
                flagged: false,
                description: program.description.as_str().into(),
                shape: list(shape),
                columns,
                compressed: list(compressed),
                compressed_columns,
            }
        };
        view.set_programs(list(self.rows.iter().map(row).collect()));
        view.set_search(ed.search.into());
        view.set_sort(ed.sort as i32);
        view.set_descending(ed.descending);
    }

    /// The part the strip has: the one held, the row's the pointer is on, or
    /// what the focus is on.
    fn described(&self, ed: &Editor, shown: Option<Key>) -> Option<usize> {
        if let Some(held) = &self.held {
            return Some(held.id);
        }
        let at = shown?;
        match at.id {
            Control::Programs => self.parts(ed.model, at.row())?.first().copied(),
            Control::Cell => {
                let slot = self.under_focus(ed)?;
                Some(ed.model.save.view_navicust()?.navicust_part(slot)?.id)
            }
            _ => None,
        }
    }
}

/// The part an edit puts on the board.
fn added(edit: &Edit) -> Option<usize> {
    match edit {
        Edit::Navicust(NavicustEdit::AddPart(part)) => Some(part.id),
        _ => None,
    }
}

impl Page for NavicustPage {
    fn tab(&self) -> Tab {
        Tab::Navicust
    }

    /// (With one column, the programs are on a sheet, which a button opens.)
    fn main(&self, upright: bool) -> Control {
        match upright {
            true => Control::OpenPrograms,
            false => Control::Programs,
        }
    }

    fn sorts(&self, ed: &Editor) -> Vec<String> {
        let name = |sort| match sort {
            Sort::Id => t!(ed.lang, "folder-sort-id"),
            Sort::Name => t!(ed.lang, "folder-sort-name"),
            Sort::Color => t!(ed.lang, "navicust-color"),
            Sort::Size => t!(ed.lang, "navicust-size"),
        };
        SORTS.into_iter().map(name).collect()
    }

    fn show(&mut self, ed: &Editor, view: &EditView) {
        view.set_page(EditorTab::Navicust);
        // (Tango doesn't work out what a NaviCust does.)
        ed.navicust.set_has_effects(false);
        let Some(grid) = Grid::of(ed.model) else { return };
        if self.programs.is_none() {
            self.programs = Some(programs(ed.model));
        }
        self.show_board(ed, &grid);
        self.show_list(ed, &grid);
    }

    /// (Why something wasn't done is said until the focus moves.)
    fn focused(&mut self, ed: &Editor, at: Key) -> bool {
        ed.navicust.set_in_list(at.id.part() == Some(Part::Programs));
        if self.held.is_some() || self.notice.is_empty() {
            return false;
        }
        self.notice.clear();
        true
    }

    fn aside(&self, ed: &Editor, shown: Option<Key>) {
        let (view, model) = (&ed.navicust, ed.model);
        let under = self.held.is_none().then(|| self.under_focus(ed)).flatten();
        view.set_on_piece(under.is_some());
        let row = ed.focus.filter(|at| at.id == Control::Programs).map(Key::row);
        view.set_on_colors(self.held.is_none() && row.is_some_and(|row| self.colors_of(row) > 1));
        let part = self.described(ed, shown);
        let Some((id, info)) = part.and_then(|id| Some((id, model.assets.navicust_part(id)?))) else {
            view.set_detail(ProgramDetail::default());
            return;
        };
        view.set_detail(ProgramDetail {
            there: true,
            name: info
                .name()
                .unwrap_or_else(|| t!(ed.lang, "build-navicust-part-unknown", id = id as i64))
                .into(),
            tone: info.color().map(|c| tone(&c)).unwrap_or_default(),
            plus: !info.is_solid(),
            description: info.description().map(|d| one_line(&d)).unwrap_or_default().into(),
        });
    }

    fn hints(&self, ed: &Editor) -> Hints {
        let lang = ed.lang;
        let Some(held) = &self.held else {
            let under = self.under_focus(ed).is_some();
            let mut out = vec![];
            match ed.focus {
                Some(at) if at.id == Control::Programs => {
                    if self.colors_of(at.row()) > 1 {
                        out.push((Keys::LeftRight, t!(lang, "navicust-color")));
                    }
                    out.push((Keys::Enter, t!(lang, "hint-take")));
                }
                Some(at) if at.id == Control::Cell && !under => {}
                Some(at) if at.id == Control::Cell => out.push((Keys::Enter, t!(lang, "hint-pick-up"))),
                _ => out.push((Keys::Enter, t!(lang, "hint-choose"))),
            }
            if under {
                out.push((Keys::Edit(EditKey::Remove), t!(lang, "hint-remove")));
            }
            return Hints::Row(out);
        };
        let mut out = vec![
            (Keys::Arrows, t!(lang, "hint-move")),
            (Keys::Enter, t!(lang, "hint-place")),
            (Keys::Edit(EditKey::Regular), t!(lang, "navicust-edit-rotate")),
        ];
        if compresses(ed.model, held.id) {
            let compress = match held.compressed {
                true => t!(lang, "navicust-edit-uncompress"),
                false => t!(lang, "navicust-edit-compress"),
            };
            out.push((Keys::Edit(EditKey::Compress), compress));
        }
        out.push((Keys::Edit(EditKey::Remove), t!(lang, "navicust-put-away")));
        out.push((Keys::Back, t!(lang, "hint-cancel")));
        Hints::Only(out)
    }

    fn activate(&mut self, ed: &Editor, at: Key) -> Vec<Do> {
        match at.id {
            Control::Programs => self.take(ed, at.row()),
            Control::Cell if self.held.is_some() => self.place(ed),
            Control::Cell => match Grid::of(ed.model) {
                Some(grid) => {
                    let columns = grid.columns as i32;
                    self.pick_up(ed.model, &grid, (at.index % columns, at.index / columns))
                }
                None => vec![],
            },
            Control::OpenPrograms if self.held.is_some() => self.put_away(ed),
            Control::OpenPrograms => vec![Do::Programs(true)],
            Control::Turn | Control::TurnBack => {
                self.turn(at.id == Control::Turn);
                vec![]
            }
            Control::Compress => {
                self.compress(ed.model);
                vec![]
            }
            Control::Clear => {
                self.held = None;
                self.notice.clear();
                vec![Do::Edit(Edit::Navicust(NavicustEdit::ClearAll)), self.main_key(ed)]
            }
            _ => vec![],
        }
    }

    fn key(&mut self, ed: &Editor, key: EditKey) -> Option<Vec<Do>> {
        match key {
            EditKey::Regular => self.turn(true),
            EditKey::Compress => self.compress(ed.model),
            EditKey::Remove if self.held.is_some() => return Some(self.put_away(ed)),
            EditKey::Remove => {
                let off = self.under_focus(ed);
                let off = off.map(|slot| Do::Edit(Edit::Navicust(NavicustEdit::RemovePart { slot })));
                return Some(off.into_iter().collect());
            }
            _ => return None,
        }
        Some(vec![])
    }

    /// (The part held goes with the keys; on a program's row, Left and Right
    /// choose its color, and past the first or the last the focus moves on.)
    fn go(&mut self, ed: &Editor, dir: Direction) -> Option<Vec<Do>> {
        if self.held.is_some() && ed.on(Control::Cell) {
            let grid = Grid::of(ed.model)?;
            let (dx, dy) = match dir {
                Direction::Up => (0, -1),
                Direction::Down => (0, 1),
                Direction::Left => (-1, 0),
                Direction::Right => (1, 0),
            };
            let to = (
                (self.at.0 + dx).clamp(0, grid.columns as i32 - 1),
                (self.at.1 + dy).clamp(0, grid.rows as i32 - 1),
            );
            return Some(self.carry(&grid, to));
        }
        let row = ed
            .focus
            .filter(|at| at.id == Control::Programs && self.held.is_none())?
            .row();
        let color = self.color(ed.model, *self.rows.get(row)?);
        let to = match dir {
            Direction::Left => color.checked_sub(1)?,
            Direction::Right => color + 1,
            _ => return None,
        };
        self.choose_color(row, to).then(Vec::new)
    }

    /// (What is held put back.)
    fn escape(&mut self, ed: &Editor) -> Option<Vec<Do>> {
        self.held.is_some().then(|| self.let_go(ed))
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

    /// (The part held follows the pointer, and a click puts it down; with
    /// none held, a click picks up the part under it. A right click puts the
    /// part held away, or takes off the part under it.)
    fn pointer(&mut self, ed: &Editor, did: Pointer, spot: Spot) -> Option<Vec<Do>> {
        let grid = Grid::of(ed.model)?;
        if matches!(did, Pointer::PressRow(_) | Pointer::PressBoard(_)) {
            self.wheel = Wheel::default();
        }
        match (did, self.held.is_some()) {
            (Pointer::PressRow(row), false) => Some(self.take(ed, row.max(0) as usize)),
            (Pointer::PressRow(_), true) => Some(self.put_away(ed)),
            (Pointer::PressBoard(_), true) => match spot.cell {
                Some(at) => {
                    let mut done = self.carry(&grid, at);
                    done.extend(self.place(ed));
                    Some(done)
                }
                None => Some(self.let_go(ed)),
            },
            (Pointer::PressBoard(_), false) => Some(self.pick_up(ed.model, &grid, spot.cell?)),
            (Pointer::PressOff(_), true) if spot.on_list => Some(self.put_away(ed)),
            (Pointer::PressOff(_), true) => Some(self.let_go(ed)),
            (Pointer::PressRight(_), true) => Some(self.put_away(ed)),
            (Pointer::PressRight(_), false) => {
                let at = spot.cell?;
                let slot = grid.slot(at.0 as isize, at.1 as isize)?;
                let off = Do::Edit(Edit::Navicust(NavicustEdit::RemovePart { slot }));
                Some([off].into_iter().chain(NavicustPage::focus_cell(&grid, at)).collect())
            }
            (Pointer::Over(_), true) => {
                let over_list = spot.cell.is_none() && spot.on_list;
                let lit = std::mem::replace(&mut self.over_list, over_list) != over_list;
                match spot.cell.filter(|&at| at != self.at) {
                    Some(at) => Some(self.carry(&grid, at)),
                    None => lit.then(Vec::new),
                }
            }
            (Pointer::Wheel(by), true) => {
                let clockwise = self.wheel.turned(by)?;
                self.turn(clockwise);
                Some(vec![])
            }
            _ => None,
        }
    }

    fn chose(&mut self, ed: &Editor, id: Control, row: usize, what: i32) -> Vec<Do> {
        match id {
            Control::Color => {
                self.choose_color(row, what.max(0) as usize);
                vec![]
            }
            // (A right click on a program's row takes its last copy off.)
            Control::Remove => {
                let off = self.last_copy(ed.model, row);
                let off = off.map(|slot| Do::Edit(Edit::Navicust(NavicustEdit::RemovePart { slot })));
                off.into_iter().collect()
            }
            _ => vec![],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::navicust::tests::grid;

    /// (The board there is BN6's, with a part at (1, 1) and (2, 1) and
    /// another at (2, 2).)
    #[test]
    fn a_part_goes_where_nothing_is_and_not_wholly_in_the_ring() {
        let grid = grid();
        assert!(fits(&grid, &[(3, 3), (4, 3)], (3, 3)));
        assert!(!fits(&grid, &[(2, 1), (3, 1)], (3, 1)), "on another part");
        assert!(fits(&grid, &[(6, 3), (5, 3)], (5, 3)), "partly in the ring");
        assert!(!fits(&grid, &[(6, 3), (6, 4)], (6, 3)), "wholly in the ring");
        assert!(!fits(&grid, &[(0, 0), (1, 0), (1, 1)], (1, 0)), "in a cut corner");
        assert!(!fits(&grid, &[(6, 3), (7, 3)], (6, 3)), "off the board");
    }

    #[test]
    fn the_board_shows_where_each_part_ends() {
        let cells = board(&grid());
        assert_eq!(cells[0].kind, CellKind::None);
        assert_eq!(cells[1].kind, CellKind::Out);
        assert_eq!(cells[8].kind, CellKind::Board);
        let (left, right) = (&cells[8], &cells[9]);
        assert!(left.filled && left.left && !left.right && !right.left && right.right && right.bottom);
        assert_eq!(cells[24].top_left, Crossing::None);
    }

    /// A part turns about the cell it is held by: that cell stays its own.
    #[test]
    fn a_part_held_turns_about_the_cell_it_is_held_by() {
        let ell: Shape = ["010", "010", "011"]
            .map(|r| r.chars().map(|c| c == '1').collect())
            .to_vec();
        for clockwise in [true, false] {
            let held = Held {
                id: 0,
                rot: 0,
                compressed: false,
                middle: (-1, -1),
                from: None,
            };
            let mut page = NavicustPage {
                held: Some(held),
                at: (3, 3),
                ..Default::default()
            };
            for _ in 0..4 {
                let held = page.held.as_ref().unwrap();
                let on = cells(&rotate(&ell, held.rot), (3 + held.middle.0, 3 + held.middle.1));
                assert!(on.contains(&page.at), "{clockwise} {}", held.rot);
                page.turn(clockwise);
            }
            assert_eq!(page.held.unwrap().middle, (-1, -1));
        }
    }
}
