//! What a build is drawn from: a chip's line, a navi's name, a page of
//! cards.

use crate::Detail;
use crate::{BuildCount, BuildData, BuildLine, BuildPage, CardRow, LineKind};
use slint::{Image, Model, ModelRc, VecModel};
use std::collections::BTreeMap;
use tango_gamesupport_common_dataview::model::SaveModel;
use tango_gamesupport_common_dataview::rom::ChipClass;
use tango_i18n::t;
use unic_langid::LanguageIdentifier;

pub fn list<T: Clone + 'static>(rows: Vec<T>) -> ModelRc<T> {
    ModelRc::new(VecModel::from(rows))
}

/// A color as Slint has it.
pub fn color([r, g, b, a]: [u8; 4]) -> slint::Color {
    slint::Color::from_argb_u8(a, r, g, b)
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

/// The color a navi's emblem is known by: the one most of it is in, the
/// vivid before the gray (an emblem's outline and its shine are most of
/// many).
pub fn emblem_tint(model: &SaveModel, navi: usize) -> slint::Color {
    let emblem = model.assets.navi(navi).map(|n| n.emblem());
    let [r, g, b] = emblem.as_ref().and_then(tint).unwrap_or([0x6b, 0x7a, 0x99]);
    slint::Color::from_rgb_u8(r, g, b)
}

fn tint(emblem: &image::RgbaImage) -> Option<[u8; 3]> {
    let mut counts: BTreeMap<[u8; 3], u32> = BTreeMap::new();
    for image::Rgba([r, g, b, a]) in emblem.pixels() {
        if *a >= 0x80 {
            *counts.entry([*r, *g, *b]).or_default() += 1;
        }
    }
    let score = |(rgb, count): &([u8; 3], u32)| {
        let most = f32::from(rgb.iter().copied().fold(0, u8::max));
        let least = f32::from(rgb.iter().copied().fold(255, u8::min));
        // (Black scores nothing; a gray, a little.)
        *count as f32 * ((most - least) / most.max(1.0) + 0.05) * most
    };
    let best = counts.into_iter().max_by(|a, b| score(a).total_cmp(&score(b)))?;
    (score(&best) > 0.0).then_some(best.0)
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

    #[test]
    fn an_emblem_is_known_by_its_vivid_color() {
        let mut emblem = image::RgbaImage::from_pixel(8, 8, image::Rgba([0, 0, 0, 255]));
        assert_eq!(tint(&emblem), None);
        for x in 0..8 {
            emblem.put_pixel(x, 0, image::Rgba([240, 240, 240, 255]));
            emblem.put_pixel(x, 1, image::Rgba([0, 0, 255, 0]));
        }
        emblem.put_pixel(0, 2, image::Rgba([224, 32, 32, 255]));
        assert_eq!(tint(&emblem), Some([224, 32, 32]));
    }
}
