//! Focus and navigation.
//!
//! There is one focus, and it is here. Every focusable control tells this
//! module where it is in the window (the [`Registry`], which the UI's
//! `Focusable`, `ScrollPage` and `ListView` fill), so the neighbor in a
//! direction is found from the rectangles: no screen writes key handling
//! of its own, and a control added to a screen is reachable by being
//! there. Tab goes through the same rectangles in reading order. While a
//! dialog or a list is open over a screen, the keys reach nothing but what
//! is part of it ([`Nav::open`]).
//!
//! What a key does to the focused control is decided here too; the app is
//! told what happened ([`Did`]).

use slint::{ComponentHandle, Model, ModelRc, ModelTracker};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::{Rc, Weak};
use tango_ui::Part;
use tango_ui::{Control, NavKind, Screen};
pub use tango_ui::{Direction, Key};
use tango_window::AppWindow;

/// A rectangle in the window, in the UI's units.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn right(&self) -> f32 {
        self.x + self.w
    }

    pub fn bottom(&self) -> f32 {
        self.y + self.h
    }

    fn center(&self) -> (f32, f32) {
        (self.x + self.w / 2.0, self.y + self.h / 2.0)
    }
}

/// Whether the keys reach control `id` while `scope` is open.
fn within(id: Control, scope: Option<Part>) -> bool {
    scope.is_none_or(|part| id.part() == Some(part))
}

/// What a control does with the keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Button,
    Field,
    /// A row of a list (`ListView`).
    Row,
}

struct Item {
    rect: Rect,
    kind: Kind,
    enabled: bool,
    /// How many of it exist (a row made again exists twice for a moment).
    alive: u32,
}

/// What scrolls: where its view is, how tall what it holds is, and how
/// far it is scrolled.
#[derive(Clone, Copy, Default)]
struct View {
    rect: Rect,
    content: f32,
    scroll: f32,
}

/// A scrolling page. Its controls say they are on it ([`Control::page`]).
#[derive(Default)]
struct Page {
    view: View,
    alive: u32,
}

#[derive(Default)]
struct List {
    view: View,
    rows: i32,
    pitch: f32,
    row_height: f32,
    row_width: f32,
    alive: u32,
}

impl List {
    /// Where row `index` is in the window, in view or not.
    fn row(&self, index: i32) -> Rect {
        Rect {
            x: self.view.rect.x,
            y: self.view.rect.y + index as f32 * self.pitch - self.view.scroll,
            w: self.row_width,
            h: self.row_height,
        }
    }
}

/// How far from a thing the pointer is still over it, for a row being
/// dragged there.
const NEAR: f32 = 16.0;

/// Where every focusable thing on screen is. The UI fills it; a control
/// leaves it when it is destroyed ([`Token`]).
#[derive(Default)]
pub struct Registry {
    items: HashMap<Key, Item>,
    pages: HashMap<Control, Page>,
    lists: HashMap<Control, List>,
    /// Asked for whenever something here changed: the focus may have to
    /// move, and the cursor with it.
    wake: Option<Rc<dyn Fn()>>,
}

/// What a registered thing holds while it exists: a model of no rows,
/// which the UI keeps in a property and drops with the control. (Slint
/// tells nothing when an element is destroyed; a property's value being
/// dropped is the one sign there is.)
struct Token {
    registry: Weak<RefCell<Registry>>,
    key: Key,
    kind: NavKind,
}

impl Model for Token {
    type Data = i32;

    fn row_count(&self) -> usize {
        0
    }

    fn row_data(&self, _: usize) -> Option<i32> {
        None
    }

    fn model_tracker(&self) -> &dyn ModelTracker {
        &()
    }
}

/// One fewer of `key` exists; at none, it is out of the map.
fn gone<K: std::hash::Hash + Eq, V>(map: &mut HashMap<K, V>, key: &K, alive: impl Fn(&mut V) -> &mut u32) {
    if let Some(v) = map.get_mut(key) {
        *alive(v) -= 1;
        if *alive(v) == 0 {
            map.remove(key);
        }
    }
}

impl Drop for Token {
    fn drop(&mut self) {
        let Some(registry) = self.registry.upgrade() else {
            return;
        };
        {
            let Ok(mut r) = registry.try_borrow_mut() else { return };
            match self.kind {
                NavKind::Page => gone(&mut r.pages, &self.key.id, |p| &mut p.alive),
                NavKind::List => gone(&mut r.lists, &self.key.id, |l| &mut l.alive),
                NavKind::Button | NavKind::Field => gone(&mut r.items, &self.key, |i| &mut i.alive),
            }
        }
        Registry::changed(&registry);
    }
}

impl Registry {
    /// A control (or a page, or a list) exists: the token to keep while it
    /// does.
    pub fn register(registry: &Rc<RefCell<Registry>>, id: Control, index: i32, kind: NavKind) -> ModelRc<i32> {
        let key = Key::new(id, index);
        {
            let mut r = registry.borrow_mut();
            match kind {
                NavKind::Page => r.pages.entry(id).or_default().alive += 1,
                NavKind::List => r.lists.entry(id).or_default().alive += 1,
                NavKind::Button | NavKind::Field => {
                    let kind = match kind {
                        NavKind::Field => Kind::Field,
                        _ => Kind::Button,
                    };
                    let item = r.items.entry(key).or_insert(Item {
                        rect: Rect::default(),
                        kind,
                        enabled: true,
                        alive: 0,
                    });
                    item.alive += 1;
                    item.kind = kind;
                }
            }
        }
        Registry::changed(registry);
        ModelRc::new(Token {
            registry: Rc::downgrade(registry),
            key,
            kind,
        })
    }

    fn changed(registry: &Rc<RefCell<Registry>>) {
        let wake = registry.borrow().wake.clone();
        if let Some(wake) = wake {
            wake();
        }
    }

    /// Where a control is, and whether the focus can go to it.
    pub fn place(registry: &Rc<RefCell<Registry>>, id: Control, index: i32, rect: Rect, enabled: bool) {
        if let Some(item) = registry.borrow_mut().items.get_mut(&Key::new(id, index)) {
            item.rect = rect;
            item.enabled = enabled;
        }
        Registry::changed(registry);
    }

    /// Where a page's (or a list's) view is, how tall what it holds is,
    /// and how far it is scrolled.
    pub fn page(registry: &Rc<RefCell<Registry>>, id: Control, rect: Rect, content: f32, scroll: f32) {
        let view = View { rect, content, scroll };
        {
            let mut r = registry.borrow_mut();
            if let Some(p) = r.pages.get_mut(&id) {
                p.view = view;
            }
            if let Some(l) = r.lists.get_mut(&id) {
                l.view = view;
            }
        }
        Registry::changed(registry);
    }

    /// A list's rows.
    pub fn list(
        registry: &Rc<RefCell<Registry>>,
        id: Control,
        rows: i32,
        pitch: f32,
        row_height: f32,
        scroll: f32,
        row_width: f32,
    ) {
        if let Some(l) = registry.borrow_mut().lists.get_mut(&id) {
            (l.rows, l.pitch, l.row_height, l.row_width) = (rows, pitch, row_height, row_width);
            l.view.scroll = scroll;
        }
        Registry::changed(registry);
    }

    fn kind(&self, key: &Key) -> Option<Kind> {
        match self.lists.get(&key.id) {
            Some(_) => Some(Kind::Row),
            None => self.items.get(key).map(|i| i.kind),
        }
    }

    /// Whether the focus can be on `key`: it exists, it is enabled and
    /// laid out; a list's row is one of its rows.
    fn holds(&self, key: &Key) -> bool {
        match self.lists.get(&key.id) {
            Some(l) => (0..l.rows).contains(&key.index),
            None => self
                .items
                .get(key)
                .is_some_and(|i| i.enabled && i.rect.w > 0.0 && i.rect.h > 0.0),
        }
    }

    /// Where `key` is: a control's rectangle, or what of a list's row is
    /// in the list's view.
    fn rect(&self, key: &Key) -> Option<Rect> {
        match self.lists.get(&key.id) {
            Some(l) => {
                let row = l.row(key.index);
                let top = row.y.max(l.view.rect.y);
                let bottom = row.bottom().min(l.view.rect.bottom());
                Some(Rect {
                    y: top,
                    h: (bottom - top).max(0.0),
                    ..row
                })
            }
            None => self.items.get(key).map(|i| i.rect),
        }
    }

    /// Whether a point is over control or list `id`, or near it.
    pub fn over(&self, id: Control, (x, y): (f32, f32)) -> bool {
        let list = self.lists.get(&id).map(|l| l.view.rect);
        let rect = list.or_else(|| self.items.get(&Key::new(id, 0)).map(|i| i.rect));
        rect.is_some_and(|r| {
            (r.x - NEAR..=r.right() + NEAR).contains(&x) && (r.y - NEAR..=r.bottom() + NEAR).contains(&y)
        })
    }

    /// The row of list `id` at a point, which may be past its last; over or
    /// under the list, the one at that edge of its view. Or the control of
    /// that kind the point is on.
    pub fn row_at(&self, id: Control, (x, y): (f32, f32)) -> Option<usize> {
        let Some(l) = self.lists.get(&id) else {
            let on = |r: Rect| (r.x..r.right()).contains(&x) && (r.y..r.bottom()).contains(&y);
            let (key, _) = self.items.iter().find(|(k, i)| k.id == id && on(i.rect))?;
            return usize::try_from(key.index).ok();
        };
        let view = l.view.rect;
        if l.pitch <= 0.0 || !(view.x - NEAR..=view.right() + NEAR).contains(&x) {
            return None;
        }
        let down = (y - view.y).min(view.h - 1.0).max(0.0);
        Some(((down + l.view.scroll) / l.pitch) as usize)
    }

    /// The page `id` is on, and its view.
    fn page_of(&self, id: Control) -> Option<(Control, Rect)> {
        let page = id.page()?;
        Some((page, self.pages.get(&page)?.view.rect))
    }

    /// The control a direction moves the focus to from `key` (not a
    /// list's next row), under `scope`. Up and Down in a scrolling page go
    /// through its controls, those scrolled out of view too, before they
    /// leave it for what is beside it.
    fn next(&self, key: &Key, dir: Direction, scope: Option<Part>, row_of: &dyn Fn(Control) -> i32) -> Option<Key> {
        let from = self.rect(key)?;
        let candidates = self.candidates(scope, Some(key), row_of);
        let within = match (self.page_of(key.id), dir) {
            (Some((page, _)), Direction::Up | Direction::Down) => {
                let inside: Vec<(Key, Rect)> = candidates
                    .iter()
                    .filter(|(k, _)| self.page_of(k.id).is_some_and(|(on, _)| on == page))
                    .cloned()
                    .collect();
                neighbor(from, dir, &inside)
            }
            _ => None,
        };
        within.or_else(|| neighbor(from, dir, &candidates))
    }

    /// What the focus can go to under `scope` from `from`: every control
    /// that holds it, and each list with rows, as its view (it is entered
    /// at the row `row_of` says). A page's controls scrolled out of its
    /// view are passed by, unless the focus is in that page already.
    fn candidates(&self, scope: Option<Part>, from: Option<&Key>, row_of: &dyn Fn(Control) -> i32) -> Vec<(Key, Rect)> {
        let from_page = from.and_then(|k| self.page_of(k.id)).map(|(page, _)| page);
        let mut out = Vec::new();
        for (key, item) in &self.items {
            if !within(key.id, scope) || !self.holds(key) || from == Some(key) {
                continue;
            }
            if let Some((_, view)) = self.page_of(key.id).filter(|(page, _)| from_page != Some(*page)) {
                let middle = item.rect.center().1;
                if middle < view.y || middle > view.bottom() {
                    continue;
                }
            }
            out.push((*key, item.rect));
        }
        for (&id, list) in &self.lists {
            if !within(id, scope) || list.rows == 0 || from.is_some_and(|k| k.id == id) {
                continue;
            }
            out.push((Key::new(id, row_of(id).clamp(0, list.rows - 1)), list.view.rect));
        }
        // (In an order that doesn't change from one call to the next:
        // equal scores go to the same one.)
        out.sort_by(|a, b| {
            (a.1.y, a.1.x)
                .partial_cmp(&(b.1.y, b.1.x))
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| a.0.id.cmp(&b.0.id))
        });
        out
    }
}

/// The neighbor of `from` in direction `dir` among `candidates`. One that
/// lies in `from`'s beam (it overlaps `from` across the direction: beside
/// it, for Up and Down) is taken before any that doesn't; among those in
/// the beam the nearest along the direction, among the others the nearest
/// counting the way across twice; of two equally near, the one whose
/// leading edge is nearest `from`'s.
pub fn neighbor(from: Rect, dir: Direction, candidates: &[(Key, Rect)]) -> Option<Key> {
    const EDGE: f32 = 0.5;
    let mut best: Option<(bool, f32, f32, &Key)> = None;
    for (key, c) in candidates {
        let (fx, fy) = from.center();
        let (cx, cy) = c.center();
        // Past `from` in the direction: its middle beyond `from`'s middle,
        // its far edge beyond `from`'s.
        let (ahead, gap) = match dir {
            Direction::Down => (cy > fy + EDGE && c.bottom() > from.bottom() + EDGE, c.y - from.bottom()),
            Direction::Up => (cy < fy - EDGE && c.y < from.y - EDGE, from.y - c.bottom()),
            Direction::Right => (cx > fx + EDGE && c.right() > from.right() + EDGE, c.x - from.right()),
            Direction::Left => (cx < fx - EDGE && c.x < from.x - EDGE, from.x - c.right()),
        };
        if !ahead {
            continue;
        }
        let gap = gap.max(0.0);
        // How far apart the two are across the direction (0: they overlap,
        // it is in the beam); and how far their leading edges are.
        let (across, off) = match dir {
            Direction::Up | Direction::Down => (
                (c.x - from.right()).max(from.x - c.right()).max(0.0),
                (c.x - from.x).abs(),
            ),
            Direction::Left | Direction::Right => (
                (c.y - from.bottom()).max(from.y - c.bottom()).max(0.0),
                (c.y - from.y).abs(),
            ),
        };
        let beam = across <= 0.0;
        let score = if beam { gap } else { gap + 2.0 * across };
        let better = match best {
            None => true,
            Some((b, s, o, _)) => {
                (beam && !b) || (beam == b && (score < s - 0.01 || ((score - s).abs() <= 0.01 && off < o - 0.01)))
            }
        };
        if better {
            best = Some((beam, score, off, key));
        }
    }
    best.map(|(_, _, _, key)| *key)
}

/// `candidates` in reading order: by rows from the top, each row from its
/// left. Two are in one row when the second's middle is within the
/// first's height.
pub fn reading_order(mut candidates: Vec<(Key, Rect)>) -> Vec<Key> {
    candidates.sort_by(|a, b| a.1.center().1.total_cmp(&b.1.center().1));
    let mut rows: Vec<Vec<(Key, Rect)>> = Vec::new();
    for (key, rect) in candidates {
        match rows.last_mut() {
            Some(row) if rect.center().1 < row[0].1.bottom() && rect.y < row[0].1.bottom() => row.push((key, rect)),
            _ => rows.push(vec![(key, rect)]),
        }
    }
    for row in &mut rows {
        row.sort_by(|a, b| a.1.x.total_cmp(&b.1.x));
    }
    rows.into_iter().flatten().map(|(key, _)| key).collect()
}

/// What a key did to the focused control, for the app to act on.
#[derive(Clone, Debug, PartialEq)]
pub enum Did {
    Nothing,
    /// Enter, or a click.
    Activate(Key),
    /// A field's text: as it is typed (`done` false), then as it is left
    /// (confirmed, or restored).
    Edit {
        key: Key,
        text: String,
        done: bool,
    },
}

/// A text field being edited: the text it had (Esc restores it) and the
/// text it has.
struct Edit {
    key: Key,
    before: String,
    text: String,
}

/// What is open over the screen (a dialog, a list of choices), its main
/// control, and where the focus was under it.
struct Scope {
    part: Part,
    main: Key,
    under: Option<Key>,
}

/// The focus: where it is, where it was on each view, and what is open
/// over the screen.
pub struct Nav {
    registry: Rc<RefCell<Registry>>,
    focus: Option<Key>,
    /// The focus is only somewhere: neither what is wanted nor the main
    /// control exists yet. It goes to either as soon as it does.
    stands_in: bool,
    /// Where the focus should be once that control exists (a screen just
    /// shown, a dialog just opened).
    wanted: Option<Key>,
    screen: Option<Screen>,
    main: Option<Key>,
    memory: HashMap<Screen, Key>,
    /// Each list's last focused row.
    rows: HashMap<Control, i32>,
    scopes: Vec<Scope>,
    edit: Option<Edit>,
    edit_seq: i32,
    reveal_seq: i32,
    press_seq: i32,
    /// A keyboard or a pad was the last thing used (the cursor shows), and
    /// which.
    shown: bool,
    pad: bool,
    /// The focus was put somewhere by the app: it is scrolled into view
    /// once it is there.
    reveal_due: bool,
    /// The next reveal puts the control at its page's top, `top_room`
    /// below it, rather than just in view.
    reveal_top: Option<f32>,
    /// Where what has the focus was as the screen began to be laid out
    /// another way: it is scrolled into view once it has moved.
    moving: Option<Rect>,
    /// A dialog opened on its text field: the edit begins once the focus
    /// is on it.
    edit_due: bool,
}

impl Nav {
    /// `wake` is called whenever a control came, went or moved:
    /// [`Nav::settle`] is due then.
    pub fn new(wake: impl Fn() + 'static) -> Nav {
        Nav {
            registry: Rc::new(RefCell::new(Registry {
                wake: Some(Rc::new(wake)),
                ..Default::default()
            })),
            focus: None,
            stands_in: false,
            wanted: None,
            screen: None,
            main: None,
            memory: HashMap::new(),
            rows: HashMap::new(),
            scopes: Vec::new(),
            edit: None,
            edit_seq: 0,
            reveal_seq: 0,
            press_seq: 0,
            shown: false,
            pad: false,
            reveal_due: false,
            reveal_top: None,
            moving: None,
            edit_due: false,
        }
    }

    /// The registry, for the UI's callbacks to fill.
    pub fn registry(&self) -> Rc<RefCell<Registry>> {
        self.registry.clone()
    }

    pub fn focused(&self) -> Option<&Key> {
        self.focus.as_ref()
    }

    /// Where the focus is going, or else where it is.
    pub fn going(&self) -> Option<&Key> {
        self.wanted.as_ref().or(self.focus.as_ref())
    }

    /// Where the focused control is.
    pub fn focused_rect(&self) -> Option<Rect> {
        self.focus.as_ref().and_then(|k| self.registry.borrow().rect(k))
    }

    pub fn pad(&self) -> bool {
        self.pad
    }

    /// What the keys are held to: what is open over the screen, if
    /// anything is.
    fn scope(&self) -> Option<Part> {
        self.scopes.last().map(|s| s.part)
    }

    /// A screen is shown: the focus goes where it last was on it, else to
    /// `main`, its main control. The screen left keeps its own.
    pub fn enter(&mut self, screen: Screen, main: Control) {
        if self.screen == Some(screen) {
            return;
        }
        self.edit = None;
        let left = match self.scopes.first() {
            Some(scope) => scope.under,
            None => self.leave(),
        };
        if let Some((on, key)) = self.screen.zip(left) {
            self.memory.insert(on, key);
        }
        self.scopes.clear();
        self.screen = Some(screen);
        self.main = Some(Key::new(main, 0));
        self.focus = None;
        self.wanted = self.memory.get(&screen).copied().or(self.main);
    }

    /// `part` opens over the screen, the focus on `main`. Until it closes
    /// the keys reach its controls alone.
    pub fn open(&mut self, part: Part, main: Key) {
        if self.scopes.iter().any(|s| s.part == part) {
            return;
        }
        self.edit = None;
        let under = self.leave();
        self.scopes.push(Scope { part, main, under });
        self.rows.insert(main.id, main.index);
        self.wanted = Some(main);
        self.reveal_due = true;
    }

    /// A dialog opens on its text field `main`: as [`Nav::open`], and the
    /// field is edited as soon as the focus is on it, its text all
    /// selected, so what is typed replaces it.
    pub fn open_editing(&mut self, part: Part, main: Key) {
        self.open(part, main);
        self.edit_due = true;
    }

    /// `part` closes: the focus goes back where it was under it.
    pub fn close(&mut self, part: Part) {
        let Some(at) = self.scopes.iter().position(|s| s.part == part) else {
            return;
        };
        self.edit = None;
        self.edit_due = false;
        self.focus = None;
        self.wanted = self.scopes[at].under;
        self.scopes.truncate(at);
    }

    /// Put the focus on a control, once it exists, scrolled into view.
    pub fn focus(&mut self, id: Control, index: i32) {
        self.edit = None;
        self.rows.insert(id, index);
        self.reveal_due = true;
        self.wanted = Some(Key::new(id, index));
    }

    /// Put the focus on a control, once it exists, at the top of its
    /// scrolling page with `room` above it (a section's title).
    pub fn focus_at_top(&mut self, id: Control, index: i32, room: f32) {
        self.focus(id, index);
        self.reveal_top = Some(room);
    }

    /// Put the focus on a control that is there already.
    pub fn focus_now(&mut self, ui: &AppWindow, id: Control) {
        let key = Key::new(id, 0);
        if self.registry.borrow().holds(&key) {
            self.take(key);
            self.reveal(ui);
        }
    }

    /// The screen is about to be laid out another way: once it is, what has
    /// the focus is scrolled into view again.
    pub fn laid_out_anew(&mut self) {
        self.moving = self.going().and_then(|key| self.registry.borrow().rect(key));
    }

    /// The focus leaves where it is, to come back later: to where it was
    /// going, if it hadn't landed yet (a dialog can open as the app starts,
    /// or as a screen changes).
    fn leave(&mut self) -> Option<Key> {
        let focus = self.focus.take().filter(|_| !self.stands_in);
        self.wanted.take().or(focus)
    }

    fn take(&mut self, key: Key) {
        if self.registry.borrow().lists.contains_key(&key.id) {
            self.rows.insert(key.id, key.index);
        }
        self.focus = Some(key);
        self.stands_in = false;
        self.wanted = None;
    }

    /// Enter was pressed on the focused control: the cursor snaps in.
    pub fn pressed(&mut self, ui: &AppWindow) {
        // (Used, it is where the focus is meant to be.)
        self.stands_in = false;
        self.wanted = None;
        self.press_seq += 1;
        ui.global::<tango_ui::Nav>().set_press_seq(self.press_seq);
    }

    /// A keyboard (`pad` false) or a pad was used: the cursor shows, the
    /// hints are that device's.
    pub fn used_keys(&mut self, pad: bool) {
        self.shown = true;
        self.pad = pad;
    }

    /// The pointer was used: the cursor hides.
    pub fn used_pointer(&mut self) {
        self.shown = false;
    }

    /// Whether the keys (or a pad) were the last thing used, rather than the
    /// pointer.
    pub fn by_keys(&self) -> bool {
        self.shown
    }

    fn row_of(&self) -> impl Fn(Control) -> i32 + '_ {
        |id| self.rows.get(&id).copied().unwrap_or(0)
    }

    /// Where the focus should go now: what is wanted, if it exists; else
    /// where it is, if that still does (a list whose rows went: its last
    /// row); else the main control. With none of them there, where it can
    /// stand until one is (`true`): the first in reading order.
    fn settled(&self) -> Option<(Key, bool)> {
        let registry = self.registry.borrow();
        let scope = self.scope();
        let fits = |key: &Key| within(key.id, scope) && registry.holds(key);
        let focus = self.focus.as_ref().filter(|_| !self.stands_in);
        let shrunk = || {
            let key = focus.filter(|k| within(k.id, scope))?;
            let rows = registry.lists.get(&key.id)?.rows;
            (rows > 0).then(|| Key::new(key.id, key.index.clamp(0, rows - 1)))
        };
        let main = || match self.scopes.last() {
            Some(scope) => Some(scope.main),
            None => self.main,
        };
        self.wanted
            .filter(|k| fits(k))
            .or_else(|| focus.copied().filter(|k| fits(k)))
            .or_else(shrunk)
            .or_else(|| main().filter(|k| fits(k)))
            .map(|key| (key, false))
            .or_else(|| {
                let order = reading_order(registry.candidates(scope, None, &self.row_of()));
                Some((order.into_iter().next()?, true))
            })
    }

    /// Keep the one focus: whether it came to what was wanted.
    fn land(&mut self) -> bool {
        let Some((key, stands_in)) = self.settled() else {
            self.focus = None;
            return false;
        };
        let arrived = self.wanted.as_ref() == Some(&key);
        // (What was wanted stays wanted: it may exist a moment later.)
        let wanted = self.wanted.take().filter(|_| !arrived);
        self.take(key);
        (self.wanted, self.stands_in) = (wanted, stands_in);
        arrived
    }

    /// Keep the one focus, then tell the UI where it and the cursor are.
    pub fn settle(&mut self, ui: &AppWindow) {
        if self.land() {
            if std::mem::take(&mut self.reveal_due) {
                self.reveal(ui);
            }
            if std::mem::take(&mut self.edit_due) && self.on_field() {
                self.begin_edit(ui, "");
            }
        }
        let nav = ui.global::<tango_ui::Nav>();
        let rect = self.focus.as_ref().and_then(|k| self.registry.borrow().rect(k));
        if self.moving.is_some() && rect.is_some() && rect != self.moving {
            self.moving = None;
            self.reveal(ui);
        }
        match self.focus.as_ref().zip(rect) {
            Some((key, rect)) => {
                nav.set_id(key.id);
                nav.set_index(key.index);
                nav.set_x(rect.x);
                nav.set_y(rect.y);
                nav.set_w(rect.w);
                nav.set_h(rect.h);
            }
            None => {
                nav.set_id(Control::None);
                nav.set_index(0);
            }
        }
        nav.set_shown(self.shown && rect.is_some_and(|r| r.h > 0.0));
        nav.set_pad(self.pad);
        nav.set_editing(self.edit.is_some());
    }

    /// Ask the page or the list the focus is in to scroll it into view.
    fn reveal(&mut self, ui: &AppWindow) {
        let Some(key) = &self.focus else { return };
        let (scrolls, view, rect) = {
            let registry = self.registry.borrow();
            match registry.lists.get(&key.id) {
                Some(l) => (key.id, l.view.rect, l.row(key.index)),
                None => match (registry.page_of(key.id), registry.rect(key)) {
                    (Some((page, view)), Some(rect)) => (page, view, rect),
                    _ => return,
                },
            }
        };
        if let Some(room) = self.reveal_top.take() {
            let dy = rect.y - room - view.y;
            if dy.abs() > 0.5 {
                self.ask_scroll(ui, scrolls, dy);
            }
            return;
        }
        let dy = if rect.y < view.y {
            rect.y - view.y
        } else if rect.bottom() > view.bottom() {
            (rect.bottom() - view.bottom()).min(rect.y - view.y)
        } else {
            return;
        };
        self.ask_scroll(ui, scrolls, dy);
    }

    fn ask_scroll(&mut self, ui: &AppWindow, id: Control, dy: f32) {
        let nav = ui.global::<tango_ui::Nav>();
        self.reveal_seq += 1;
        nav.set_reveal_id(id);
        nav.set_reveal_dy(dy);
        nav.set_reveal_seq(self.reveal_seq);
    }

    /// An arrow: the focus goes to the neighbor in that direction, a
    /// list's row to the next one.
    pub fn go(&mut self, ui: &AppWindow, dir: Direction) {
        let Some(key) = self.focus else { return };
        let next = {
            let registry = self.registry.borrow();
            let row = registry.lists.get(&key.id).and_then(|l| {
                let to = match dir {
                    Direction::Up => key.index - 1,
                    Direction::Down => key.index + 1,
                    _ => return None,
                };
                (0..l.rows).contains(&to).then(|| Key::new(key.id, to))
            });
            row.or_else(|| registry.next(&key, dir, self.scope(), &self.row_of()))
        };
        if let Some(next) = next {
            self.take(next);
            self.reveal(ui);
        }
    }

    /// Tab (or Shift+Tab, `back`): the next control in reading order,
    /// around from the last to the first. A list is one stop.
    pub fn tab(&mut self, ui: &AppWindow, back: bool) {
        let next = {
            let registry = self.registry.borrow();
            let order = reading_order(registry.candidates(self.scope(), None, &self.row_of()));
            if order.is_empty() {
                return;
            }
            let at = self.focus.as_ref().and_then(|k| {
                order
                    .iter()
                    .position(|o| o == k || (o.id == k.id && registry.lists.contains_key(&k.id)))
            });
            let next = match (at, back) {
                (Some(at), false) => (at + 1) % order.len(),
                (Some(at), true) => (at + order.len() - 1) % order.len(),
                (None, false) => 0,
                (None, true) => order.len() - 1,
            };
            order[next]
        };
        self.take(next);
        self.reveal(ui);
    }

    /// A list's page up or down, or its first or last row (`page` false,
    /// `by` past its end). On anything else, the page under the scope that
    /// can scroll is scrolled.
    pub fn rows(&mut self, ui: &AppWindow, by: i32, page: bool) {
        let to = self.focus.as_ref().and_then(|key| {
            let registry = self.registry.borrow();
            let l = registry.lists.get(&key.id).filter(|l| l.rows > 0)?;
            let by = if page {
                by * ((l.view.rect.h / l.pitch.max(1.0)) as i32 - 1).max(1)
            } else {
                by
            };
            Some(Key::new(key.id, key.index.saturating_add(by).clamp(0, l.rows - 1)))
        });
        match to {
            Some(to) => {
                self.take(to);
                self.reveal(ui);
            }
            None => self.scroll_page(ui, by.signum(), page),
        }
    }

    fn scroll_page(&mut self, ui: &AppWindow, by: i32, page: bool) {
        let found = {
            let registry = self.registry.borrow();
            registry
                .pages
                .iter()
                .filter(|(&id, p)| within(id, self.scope()) && p.view.content > p.view.rect.h + 0.5)
                .max_by(|a, b| a.1.view.content.total_cmp(&b.1.view.content))
                .map(|(&id, p)| (id, p.view))
        };
        let Some((id, view)) = found else { return };
        let step = if page { view.rect.h * 0.8 } else { view.content };
        self.ask_scroll(ui, id, by as f32 * step);
    }

    /// Enter: the focused control is activated, a field's edit begun.
    pub fn confirm(&mut self, ui: &AppWindow) -> Did {
        let Some(key) = self.focus else {
            return Did::Nothing;
        };
        let kind = self.registry.borrow().kind(&key);
        match kind {
            Some(Kind::Field) => {
                self.begin_edit(ui, "");
                Did::Nothing
            }
            Some(_) => Did::Activate(key),
            None => Did::Nothing,
        }
    }

    /// A click on a control: as Enter on it.
    pub fn clicked(&mut self, ui: &AppWindow, id: Control, index: i32) -> Did {
        let key = Key::new(id, index);
        let kind = self.registry.borrow().kind(&key);
        if kind != Some(Kind::Field) {
            return Did::Activate(key);
        }
        self.take(key);
        if self.edit.is_none() {
            self.begin_edit(ui, "");
        }
        Did::Nothing
    }

    /// The pointer went down on a control: the focus goes there (an edit
    /// elsewhere is confirmed first).
    pub fn pointed(&mut self, id: Control, index: i32) -> Did {
        let key = Key::new(id, index);
        if !within(key.id, self.scope()) || !self.registry.borrow().holds(&key) {
            return Did::Nothing;
        }
        let did = match &self.edit {
            Some(e) if e.key != key => self.end_edit(true),
            _ => Did::Nothing,
        };
        self.take(key);
        did
    }

    // ---- A field's edit ----

    pub fn editing(&self) -> bool {
        self.edit.is_some()
    }

    /// Whether the focus is on a field (a typed letter starts editing it).
    pub fn on_field(&self) -> bool {
        self.focus
            .as_ref()
            .is_some_and(|k| self.registry.borrow().kind(k) == Some(Kind::Field))
    }

    /// Start editing the focused field: with `seed` in place of its text
    /// (the letter typed), or with its own text, all selected (`seed`
    /// empty).
    pub fn begin_edit(&mut self, ui: &AppWindow, seed: &str) {
        let Some(key) = self.focus else { return };
        // (The field is told it is the one focused now, not as the focus
        // settles: it begins its edit only if it is focused as the edit
        // begins.)
        let nav = ui.global::<tango_ui::Nav>();
        nav.set_id(key.id);
        nav.set_index(key.index);
        self.edit = Some(Edit {
            key,
            before: String::new(),
            text: seed.to_string(),
        });
        self.edit_seq += 1;
        nav.set_edit_seed(seed.into());
        nav.set_editing(true);
        nav.set_edit_seq(self.edit_seq);
    }

    /// The field says the text it had as its edit began. With a letter
    /// typed to begin it, that letter is its first change.
    pub fn edit_began(&mut self, before: &str) -> Did {
        let Some(e) = &mut self.edit else { return Did::Nothing };
        e.before = before.to_string();
        if e.text.is_empty() {
            e.text = before.to_string();
            return Did::Nothing;
        }
        Did::Edit {
            key: e.key,
            text: e.text.clone(),
            done: false,
        }
    }

    /// The field's text changed.
    pub fn edited(&mut self, text: &str) -> Did {
        let Some(e) = &mut self.edit else { return Did::Nothing };
        e.text = text.to_string();
        Did::Edit {
            key: e.key,
            text: e.text.clone(),
            done: false,
        }
    }

    /// The edit ends: its text confirmed (`keep`), or the text it had
    /// restored.
    pub fn end_edit(&mut self, keep: bool) -> Did {
        let Some(e) = self.edit.take() else { return Did::Nothing };
        Did::Edit {
            text: if keep { e.text } else { e.before },
            key: e.key,
            done: true,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect { x, y, w, h }
    }

    fn at(id: Control, x: f32, y: f32, w: f32, h: f32) -> (Key, Rect) {
        (Key::new(id, 0), rect(x, y, w, h))
    }

    fn from(all: &[(Key, Rect)], id: Control, dir: Direction) -> Option<Control> {
        let me = all.iter().find(|(k, _)| k.id == id).unwrap().1;
        let others: Vec<_> = all.iter().filter(|(k, _)| k.id != id).cloned().collect();
        neighbor(me, dir, &others).map(|k| k.id)
    }

    /// Play as it is laid out at 1280 by 800.
    fn play() -> Vec<(Key, Rect)> {
        vec![
            at(Control::Game, 32.0, 88.0, 392.0, 56.0),
            at(Control::Saves, 32.0, 160.0, 392.0, 488.0),
            at(Control::SaveNew, 32.0, 668.0, 392.0, 52.0),
            at(Control::SaveMenu, 1184.0, 110.0, 44.0, 40.0),
            at(Control::Patch, 530.0, 168.0, 280.0, 40.0),
            at(Control::BuildCopy, 1140.0, 222.0, 88.0, 32.0),
            at(Control::Link, 648.0, 668.0, 312.0, 52.0),
        ]
    }

    #[test]
    fn arrows_find_the_neighbor_in_their_direction() {
        let p = play();
        assert_eq!(from(&p, Control::Game, Direction::Down), Some(Control::Saves));
        assert_eq!(from(&p, Control::Saves, Direction::Down), Some(Control::SaveNew));
        assert_eq!(from(&p, Control::Saves, Direction::Right), Some(Control::Patch));
        assert_eq!(from(&p, Control::SaveNew, Direction::Right), Some(Control::Link));
        assert_eq!(from(&p, Control::Game, Direction::Right), Some(Control::SaveMenu));
        assert_eq!(from(&p, Control::Link, Direction::Left), Some(Control::SaveNew));
        assert_eq!(from(&p, Control::SaveNew, Direction::Down), None);
    }

    /// One that is straight ahead is taken before a nearer one that is off
    /// to the side.
    #[test]
    fn the_beam_comes_first() {
        let all = [
            at(Control::EditGrid, 100.0, 100.0, 100.0, 40.0),
            at(Control::EditLeft, 150.0, 400.0, 100.0, 40.0),
            at(Control::EditRight, 260.0, 150.0, 100.0, 40.0),
        ];
        assert_eq!(from(&all, Control::EditGrid, Direction::Down), Some(Control::EditLeft));
    }

    /// Tab goes by rows from the top, each from its left, whatever order
    /// the controls were made in.
    #[test]
    fn tab_follows_reading_order() {
        let mut all = vec![
            at(Control::BarPlay, 32.0, 10.0, 100.0, 40.0),
            at(Control::BarStep, 200.0, 12.0, 100.0, 36.0),
            at(Control::BarView, 32.0, 80.0, 100.0, 40.0),
        ];
        all.reverse();
        let order: Vec<Control> = reading_order(all).into_iter().map(|k| k.id).collect();
        assert_eq!(order, [Control::BarPlay, Control::BarStep, Control::BarView]);
    }

    /// A control leaves the registry when the token it was given is
    /// dropped, and one made again before the old one went stays.
    #[test]
    fn a_dropped_token_takes_its_control_out() {
        let registry = Rc::new(RefCell::new(Registry::default()));
        let first = Registry::register(&registry, Control::LobbyReady, 0, NavKind::Button);
        Registry::place(&registry, Control::LobbyReady, 0, rect(0.0, 0.0, 120.0, 40.0), true);
        assert!(registry.borrow().holds(&Key::new(Control::LobbyReady, 0)));
        let second = Registry::register(&registry, Control::LobbyReady, 0, NavKind::Button);
        drop(first);
        assert!(
            registry.borrow().holds(&Key::new(Control::LobbyReady, 0)),
            "made again: it stays"
        );
        drop(second);
        assert!(!registry.borrow().holds(&Key::new(Control::LobbyReady, 0)));
    }

    /// A list is entered at its remembered row, and a row's place is its
    /// place in the list's view as scrolled.
    #[test]
    fn a_list_is_one_stop_with_rows() {
        let registry = Rc::new(RefCell::new(Registry::default()));
        let _list = Registry::register(&registry, Control::Saves, 0, NavKind::List);
        let _button = Registry::register(&registry, Control::SaveNew, 0, NavKind::Button);
        Registry::place(&registry, Control::SaveNew, 0, rect(32.0, 100.0, 120.0, 40.0), true);
        Registry::page(&registry, Control::Saves, rect(32.0, 160.0, 400.0, 200.0), 600.0, 60.0);
        Registry::list(&registry, Control::Saves, 10, 60.0, 56.0, 60.0, 388.0);
        let r = registry.borrow();
        let candidates = r.candidates(None, Some(&Key::new(Control::SaveNew, 0)), &|_| 3);
        assert_eq!(
            candidates,
            vec![(Key::new(Control::Saves, 3), rect(32.0, 160.0, 400.0, 200.0))]
        );
        // Row 3 of a list scrolled by one row: two rows down from the top.
        assert_eq!(
            r.rect(&Key::new(Control::Saves, 3)),
            Some(rect(32.0, 280.0, 388.0, 56.0))
        );
        assert!(r.holds(&Key::new(Control::Saves, 9)) && !r.holds(&Key::new(Control::Saves, 10)));
    }

    /// While a scope is open the focus goes to nothing outside it, and it
    /// comes back where it was as the scope closes.
    #[test]
    fn a_point_is_on_a_row_of_a_scrolled_list() {
        let registry = Rc::new(RefCell::new(Registry::default()));
        let _list = Registry::register(&registry, Control::EditLeft, 0, NavKind::List);
        Registry::page(
            &registry,
            Control::EditLeft,
            rect(100.0, 100.0, 200.0, 90.0),
            300.0,
            30.0,
        );
        Registry::list(&registry, Control::EditLeft, 10, 30.0, 28.0, 30.0, 200.0);
        let _card = Registry::register(&registry, Control::EditInstalled, 3, NavKind::Button);
        Registry::place(&registry, Control::EditInstalled, 3, rect(400.0, 0.0, 50.0, 50.0), true);
        let r = registry.borrow();
        assert_eq!(r.row_at(Control::EditLeft, (150.0, 101.0)), Some(1));
        assert_eq!(r.row_at(Control::EditLeft, (150.0, 170.0)), Some(3));
        // Over and under it, the rows at its edges; beside it, none.
        assert_eq!(r.row_at(Control::EditLeft, (150.0, 0.0)), Some(1));
        assert_eq!(r.row_at(Control::EditLeft, (150.0, 900.0)), Some(3));
        assert_eq!(r.row_at(Control::EditLeft, (400.0, 120.0)), None);
        assert_eq!(r.row_at(Control::EditInstalled, (410.0, 10.0)), Some(3));
        assert_eq!(r.row_at(Control::EditInstalled, (460.0, 10.0)), None);
        assert!(r.over(Control::EditLeft, (90.0, 195.0)));
        assert!(!r.over(Control::EditLeft, (60.0, 120.0)));
    }

    #[test]
    fn a_scope_holds_the_focus_until_it_closes() {
        let mut nav = Nav::new(|| {});
        let registry = nav.registry();
        let _tokens = [
            Registry::register(&registry, Control::Game, 0, NavKind::Button),
            Registry::register(&registry, Control::Fight, 0, NavKind::Button),
            Registry::register(&registry, Control::GamesTile, 0, NavKind::Button),
        ];
        Registry::place(&registry, Control::Game, 0, rect(0.0, 0.0, 100.0, 40.0), true);
        Registry::place(&registry, Control::Fight, 0, rect(0.0, 100.0, 100.0, 40.0), true);
        Registry::place(&registry, Control::GamesTile, 0, rect(0.0, 50.0, 100.0, 40.0), true);
        nav.enter(Screen::Play, Control::Game);
        assert!(nav.land());
        assert_eq!(nav.focused(), Some(&Key::new(Control::Game, 0)));
        nav.take(Key::new(Control::Fight, 0));
        nav.open(Part::Games, Key::new(Control::GamesTile, 0));
        assert!(nav.land());
        assert_eq!(nav.pointed(Control::Game, 0), Did::Nothing);
        assert_eq!(nav.focused(), Some(&Key::new(Control::GamesTile, 0)));
        nav.close(Part::Games);
        assert!(nav.land());
        assert_eq!(nav.focused(), Some(&Key::new(Control::Fight, 0)));
    }

    /// Before a screen's own controls exist the focus stands on whatever
    /// does, and that isn't where it stays: with the control it was last on
    /// disabled, it goes to the main one.
    #[test]
    fn a_stand_in_gives_way_to_the_main_control() {
        let mut nav = Nav::new(|| {});
        let registry = nav.registry();
        let place = |id: Control, y: f32, enabled| {
            let token = Registry::register(&registry, id, 0, NavKind::Button);
            Registry::place(&registry, id, 0, rect(0.0, y, 100.0, 40.0), enabled);
            token
        };
        let _tab = place(Control::Tab, 0.0, true);
        let first = [
            place(Control::EditLeft, 100.0, true),
            place(Control::EditSave, 200.0, true),
        ];
        nav.enter(Screen::Edit, Control::EditLeft);
        nav.land();
        nav.take(Key::new(Control::EditSave, 0));
        nav.enter(Screen::Play, Control::Saves);
        drop(first);
        nav.land();
        assert_eq!(nav.focused(), Some(&Key::new(Control::Tab, 0)));
        // Back on it, before it is made; then made, with nothing to save.
        nav.enter(Screen::Edit, Control::EditLeft);
        nav.land();
        assert_eq!(nav.focused(), Some(&Key::new(Control::Tab, 0)));
        let _again = [
            place(Control::EditLeft, 100.0, true),
            place(Control::EditSave, 200.0, false),
        ];
        nav.land();
        assert_eq!(nav.focused(), Some(&Key::new(Control::EditLeft, 0)));
        // One that was moved to is where it stays.
        nav.take(Key::new(Control::Tab, 0));
        nav.land();
        assert_eq!(nav.focused(), Some(&Key::new(Control::Tab, 0)));
    }
}
