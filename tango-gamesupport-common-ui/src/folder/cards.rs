//! What a library's cards show of the chips, made once a chip, and their
//! pictures, which the page asks for as it draws.

use crate::rows::{chip_kind, chip_name, element, list, picture};
use crate::{ChipKind, FolderCard, FolderLine, FolderView};
use slint::{Image, Model as _};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use tango_gamesupport_common_dataview::model::SaveModel;
use tayne_battlenetwork::folder::{group_at, lines, GridLine};
use unic_langid::LanguageIdentifier;

#[derive(Default)]
pub struct ChipCards {
    cards: HashMap<usize, FolderCard>,
    pictures: Rc<RefCell<HashMap<i32, Image>>>,
    /// `FolderView.art` when the page was last told of these: another page
    /// tells it of its own, and changes it.
    connected: Option<i32>,
}

impl ChipCards {
    /// Chip `id`'s card, in no code, its attack at its foot.
    pub fn card(&mut self, lang: &LanguageIdentifier, model: &SaveModel, id: usize) -> FolderCard {
        if let Some(card) = self.cards.get(&id) {
            return card.clone();
        }
        let info = model.assets.chip(id);
        let info = info.as_deref();
        let attack = info.map(|info| info.attack_power()).filter(|&attack| attack > 0);
        let card = FolderCard {
            chip: id as i32,
            icon: info.map(|info| picture(&info.icon())).unwrap_or_default(),
            name: chip_name(lang, model, id).into(),
            kind: info.map_or(ChipKind::Standard, chip_kind),
            element: info.map(|info| element(model, info)).unwrap_or_default(),
            fact: attack.map(|attack| attack.to_string()).unwrap_or_default().into(),
            ..Default::default()
        };
        if let Some(info) = info {
            let shown = picture(&info.image());
            self.pictures.borrow_mut().insert(card.chip, shown);
        }
        self.cards.insert(id, card.clone());
        card
    }

    /// Chip `id`'s card, if it was made.
    pub fn made(&self, id: usize) -> FolderCard {
        self.cards.get(&id).cloned().unwrap_or_default()
    }

    /// The page told where its pictures are, and how its cards are laid out,
    /// with the cards made that it shows first: once, or after another was.
    pub fn connect(&mut self, view: &FolderView) {
        if self.connected == Some(view.get_art()) {
            return;
        }
        let pictures = self.pictures.clone();
        view.on_picture(move |chip, _, _, _| pictures.borrow().get(&chip).cloned().unwrap_or_default());
        lay_out(view);
        view.set_art(view.get_art() + 1);
        self.connected = Some(view.get_art());
    }
}

/// The page told how a list's cards are laid out in their groups.
pub fn lay_out(view: &FolderView) {
    view.on_lines(|columns, starts, count| {
        let lines = lines(columns, starts.iter().collect(), count).into_iter().enumerate();
        let line = |(above, line): (usize, GridLine)| FolderLine {
            first: line.first,
            count: line.count,
            group: line.group,
            begins: line.begins,
            above: above as i32,
        };
        list(lines.map(line).collect())
    });
    view.on_group_at(|columns, starts, count, down, pitch, heading| {
        group_at(columns, starts.iter().collect(), count, down, pitch, heading)
    });
}
