//! BN5's and BN6's patch cards: a list, in order, of cards with their
//! parameters and abilities, and the MB they take of what the game allows.

pub mod edit;

use crate::rows::{self, list};
use crate::{BuildCount, BuildData, PatchCardLine, PatchCardRow, ShownPatchCard};
use tango_gamesupport_common_dataview::build;
use tango_gamesupport_common_dataview::model::SaveModel;
use tango_i18n::t;
use unic_langid::LanguageIdentifier;

pub(crate) fn show(data: &mut BuildData, lang: &LanguageIdentifier, model: &SaveModel) {
    let total = build::patch_card56_total_mb(model.save.as_ref(), model.assets.as_ref());
    let counts = total.map(|used| BuildCount {
        text: t!(
            lang,
            "patch-card-edit-mb",
            mb = used as i64,
            limit = build::MAX_PATCH_CARD56_MB as i64
        )
        .into(),
        over: used > build::MAX_PATCH_CARD56_MB,
    });
    rows::cards(lang, data, counts.into_iter().collect(), card_rows(lang, model));
}

fn card_rows(lang: &LanguageIdentifier, model: &SaveModel) -> Vec<ShownPatchCard> {
    let Some(view) = model.save.view_patch_card56s() else {
        return vec![];
    };
    let over = build::patch_card56_overflow_slots(model.save.as_ref(), model.assets.as_ref());
    (0..view.count())
        .filter_map(|slot| Some((slot, view.patch_card(slot)?)))
        .map(|(slot, card)| {
            let info = model.assets.patch_card56(card.id);
            let effects = info.as_ref().map(|i| i.effects()).unwrap_or_default();
            let of = |abilities: bool| {
                let effects = effects.iter().filter(|e| e.is_ability == abilities);
                list(
                    effects
                        .map(|e| PatchCardLine {
                            text: e.name.clone().unwrap_or_else(|| "???".into()).into(),
                            bug: e.is_debuff,
                        })
                        .collect(),
                )
            };
            ShownPatchCard {
                card: PatchCardRow {
                    there: true,
                    number: format!("{:02}", slot + 1).into(),
                    name: name(lang, model, card.id).into(),
                    megabytes: format!("{} MB", info.as_ref().map(|i| i.mb()).unwrap_or(0)).into(),
                    off: !card.enabled,
                    bad: over.contains(&slot),
                    ..Default::default()
                },
                first: of(false),
                second: of(true),
            }
        })
        .collect()
}

/// A card's name; its number, if the game has none for it.
fn name(lang: &LanguageIdentifier, model: &SaveModel, id: usize) -> String {
    let name = model.assets.patch_card56(id).and_then(|info| info.name());
    let name = name.map(|name| rows::one_line(&name));
    name.unwrap_or_else(|| t!(lang, "build-patch-card-unknown", id = id as i64))
}

pub(crate) fn text(model: &SaveModel) -> String {
    let mut out = String::new();
    let Some(view) = model.save.view_patch_card56s() else {
        return out;
    };
    for card in (0..view.count())
        .filter_map(|i| view.patch_card(i))
        .filter(|c| c.enabled)
    {
        let info = model.assets.patch_card56(card.id);
        let name = info.as_ref().and_then(|i| i.name());
        let name = name.unwrap_or_else(|| format!("#{}", card.id));
        out.push_str(&format!("{name}\t{}MB\n", info.as_ref().map(|i| i.mb()).unwrap_or(0)));
    }
    out
}
