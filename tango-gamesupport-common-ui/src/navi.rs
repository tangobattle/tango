//! The navi a save plays, chosen, on the page Tango shares with Nettai
//! (`@tayne-battlenetwork/navi.slint`): the navis the game has as cards, by
//! their emblems, and beside them the save's and its numbers. For the games
//! whose saves can be another navi's than their own: no other has the tab.

use crate::edit::{refresh, Do, EditKey, Editor, Page};
use crate::rows::{emblem, list, navi_name};
use crate::{view, EditView, EditorTab, NaviCard, NaviGroup, StatLine, Tab};
use slint::Model as _;
use tango_gamesupport_common_dataview::model::edit::NaviEdit;
use tango_gamesupport_common_dataview::model::{Edit, SaveModel};
use tango_i18n::t;
use tango_ui::{Control, Key};

/// Whether `model`'s game has navis to choose from.
pub(crate) fn there(model: &SaveModel) -> bool {
    model.assets.navi_order().iter().any(|row| !row.is_empty())
}

/// The navis there are, in the game's own order.
fn navis(model: &SaveModel) -> Vec<usize> {
    model.assets.navi_order().concat()
}

fn current(model: &SaveModel) -> Option<usize> {
    model.save.view_navi().map(|navi| navi.navi())
}

#[derive(Default)]
pub struct NaviPage;

/// All `count` navis as one group, with no heading.
pub(crate) fn one_group(count: usize) -> slint::ModelRc<NaviGroup> {
    list(vec![NaviGroup {
        count: count as i32,
        ..Default::default()
    }])
}

impl Page for NaviPage {
    fn tab(&self) -> Tab {
        Tab::Navi
    }

    /// (With one column the cards are on a sheet, which the save's navi
    /// opens.)
    fn main(&self, upright: bool) -> Control {
        match upright {
            true => Control::NaviPick,
            false => Control::Navi,
        }
    }

    fn sorts(&self, _ed: &Editor) -> Vec<String> {
        vec![]
    }

    fn show(&mut self, ed: &Editor, edit: &EditView) {
        edit.set_page(EditorTab::Navi);
        let (model, view) = (ed.model, &ed.navi);
        let now = current(model);
        let cards = navis(model).into_iter().map(|id| NaviCard {
            // (No art but the game's face.)
            art: Default::default(),
            name: navi_name(model, id).into(),
            face: emblem(model, id).unwrap_or_default(),
            chosen: Some(id) == now,
            banned: false,
        });
        if let Some(cards) = refresh(view.get_navis(), cards.collect()) {
            view.set_navis(cards);
        }
        view.set_navi_groups(one_group(view.get_navis().row_count()));
        view.set_starts(list(vec![0]));
        let is = view::identity(ed.lang, model, Some(ed.game));
        view.set_name(is.name.into());
        view.set_face(is.emblem);
        let stats = is.stats.into_iter().map(|(label, value)| StatLine {
            label: label.into(),
            value: value.into(),
            ..Default::default()
        });
        view.set_stats(list(stats.collect()));
    }

    fn does(&self, ed: &Editor, _at: Key) -> Option<String> {
        Some(t!(ed.lang, "hint-choose"))
    }

    fn activate(&mut self, ed: &Editor, at: Key) -> Vec<Do> {
        let navis = navis(ed.model);
        match at.id {
            Control::NaviPick => {
                let now = current(ed.model).and_then(|now| navis.iter().position(|&id| id == now));
                let card = Key::new(Control::SheetNavi, now.unwrap_or(0) as i32);
                vec![Do::Library(Some(card))]
            }
            Control::Navi | Control::SheetNavi => {
                let chosen = navis.get(at.row()).filter(|&&id| Some(id) != current(ed.model));
                let edit = chosen.map(|&id| Do::Edit(Edit::Navi(NaviEdit::SetNavi(id))));
                // (The sheet, if it was on one, is shut.)
                edit.into_iter().chain([Do::Library(None)]).collect()
            }
            _ => vec![],
        }
    }

    fn key(&mut self, _ed: &Editor, _key: EditKey) -> Option<Vec<Do>> {
        None
    }

    fn home(&mut self, _ed: &Editor) -> Option<Key> {
        None
    }

    fn clear(&mut self, _ed: &Editor) -> Option<Edit> {
        None
    }
}
