//! What a build is drawn from: a chip's line, a navi's name, a page of
//! cards.

use crate::Detail;
use slint::{Image, Model, ModelRc, VecModel};
use tango_gamesupport_common_dataview::model::SaveModel;
use tango_gamesupport_common_dataview::rom::ChipClass;
use tango_i18n::t;
use tango_ui::{BuildCount, BuildData, BuildLine, BuildPage, CardRow, LineKind};
use unic_langid::LanguageIdentifier;

pub fn list<T: Clone + 'static>(rows: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(rows))
}

pub fn picture(image: &image::RgbaImage) -> Image {
    Image::from_rgba8(slint::SharedPixelBuffer::clone_from_slice(
        image.as_raw(),
        image.width(),
        image.height(),
    ))
}

/// A build's page as two columns of lines, under its counts.
pub fn lines(data: &mut BuildData, counts: Vec<BuildCount>, left: Vec<BuildLine>, right: Vec<BuildLine>) {
    data.counts = list(counts);
    data.left = list(left);
    data.right = list(right);
    data.page = BuildPage::Lines;
}

/// A build's page as patch cards, each as tall as its effects.
pub fn cards(lang: &LanguageIdentifier, data: &mut BuildData, counts: Vec<BuildCount>, mut cards: Vec<CardRow>) {
    let mut y = 0.0;
    for card in &mut cards {
        let effects = card.parameters.row_count().max(card.abilities.row_count());
        card.y = y;
        card.height = 12.0 + 18.0 * effects.max(1) as f32;
        y += card.height;
    }
    data.counts = list(counts);
    data.cards_height = y;
    data.empty = t!(lang, "patch-card4-none").into();
    data.page = if cards.is_empty() {
        BuildPage::None
    } else {
        BuildPage::Cards
    };
    data.cards = list(cards);
}

pub fn heading(text: String) -> BuildLine {
    BuildLine {
        title: true,
        name: text.into(),
        ..Default::default()
    }
}

/// A chip's line: its icon, its name, the color of its class.
pub fn chip_line(lang: &LanguageIdentifier, model: &SaveModel, id: Option<usize>) -> BuildLine {
    let Some(id) = id else {
        return BuildLine {
            name: "—".into(),
            off: true,
            ..Default::default()
        };
    };
    let info = model.assets.chip(id);
    let kind = match &info {
        Some(info) if info.dark() => LineKind::Dark,
        Some(info) => match info.class() {
            ChipClass::Mega => LineKind::Mega,
            ChipClass::Giga => LineKind::Giga,
            _ => LineKind::Plain,
        },
        None => LineKind::Plain,
    };
    BuildLine {
        icon: info.as_ref().map(|i| picture(&crop_icon(i.icon()))).unwrap_or_default(),
        name: chip_name(lang, model, id).into(),
        kind,
        ..Default::default()
    }
}

pub fn chip_name(lang: &LanguageIdentifier, model: &SaveModel, id: usize) -> String {
    let name = model.assets.chip(id).and_then(|info| info.name());
    name.unwrap_or_else(|| t!(lang, "build-chip-unknown", id = id as i64))
}

/// A chip, beside the editor's lists.
pub fn chip_detail(lang: &LanguageIdentifier, model: &SaveModel, id: usize) -> Detail {
    let info = model.assets.chip(id);
    let mut facts = vec![];
    if let Some(info) = &info {
        if info.attack_power() > 0 {
            facts.push((t!(lang, "folder-sort-attack"), info.attack_power().to_string()));
        }
        if model.assets.chips_have_mb() {
            facts.push((t!(lang, "folder-sort-mb"), format!("{} MB", info.mb())));
        }
    }
    let text = info.as_ref().and_then(|i| i.description()).map(|d| one_line(&d));
    Detail {
        name: chip_name(lang, model, id),
        text: text.unwrap_or_default(),
        image: info.as_ref().map(|i| picture(&i.image())).unwrap_or_default(),
        facts,
        ..Default::default()
    }
}

/// A chip's icon without the frame around it.
pub fn crop_icon(icon: image::RgbaImage) -> image::RgbaImage {
    if icon.width() >= 15 && icon.height() >= 15 {
        image::imageops::crop_imm(&icon, 1, 1, 14, 14).to_image()
    } else {
        icon
    }
}

pub fn navi_name(model: &SaveModel, navi: usize) -> String {
    let name = model.assets.navi(navi).and_then(|n| n.name());
    name.unwrap_or_else(|| format!("#{navi}"))
}

/// A navi's emblem, without the empty edge it has.
pub fn emblem(model: &SaveModel, navi: usize) -> Option<Image> {
    let emblem = model.assets.navi(navi)?.emblem();
    Some(picture(&image::imageops::crop_imm(&emblem, 1, 0, 15, 15).to_image()))
}

/// What the game breaks into the lines of its own box, on one.
pub fn one_line(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_description_is_on_one_line() {
        assert_eq!(one_line("Attack\n+1  up"), "Attack +1 up");
    }
}
