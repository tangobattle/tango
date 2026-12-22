//! The auto battle data: the deck that how often each chip was used deals,
//! in its sections.

pub(crate) mod edit;

use crate::rows::{self, chip_line, chip_name, heading};
use crate::{BuildData, BuildLine};
use tango_gamesupport_common_dataview::auto_battle_data::GroupedAutoBattleData;
use tango_gamesupport_common_dataview::model::SaveModel;
use tango_i18n::t;
use unic_langid::LanguageIdentifier;

/// A part of the deck: runs of one chip (or of nothing), each with how
/// many places it takes.
struct Section {
    title: String,
    runs: Vec<(Option<usize>, usize)>,
}

fn sections(lang: &LanguageIdentifier, model: &SaveModel) -> Vec<Section> {
    let Some(view) = model.save.view_auto_battle_data() else {
        return vec![];
    };
    let deck = GroupedAutoBattleData::materialize(view.as_ref(), model.assets.as_ref());
    let section = |title: String, runs| Section { title, runs };
    vec![
        section(
            t!(lang, "auto-battle-data-secondary-standard-chips"),
            deck.secondary_standard_chips,
        ),
        section(t!(lang, "auto-battle-data-standard-chips"), deck.standard_chips),
        section(t!(lang, "auto-battle-data-mega-chips"), deck.mega_chips),
        section(t!(lang, "auto-battle-data-giga-chip"), deck.giga_chip),
        section(t!(lang, "auto-battle-data-combos"), deck.combos),
        section(t!(lang, "auto-battle-data-program-advance"), deck.program_advance),
    ]
}

pub(crate) fn show(data: &mut BuildData, lang: &LanguageIdentifier, model: &SaveModel) {
    let mut sections = sections(lang, model);
    // (The two standard sections are as long as the rest together.)
    let rest = sections.split_off(sections.len().min(2));
    let lines_of = |sections: Vec<Section>| {
        let mut out = vec![];
        for section in sections {
            out.push(heading(section.title));
            out.extend(section.runs.into_iter().map(|(chip, count)| BuildLine {
                place: format!("{count}×").into(),
                ..chip_line(lang, model, chip)
            }));
        }
        out
    };
    rows::lines(data, vec![], lines_of(sections), lines_of(rest));
}

pub(crate) fn text(lang: &LanguageIdentifier, model: &SaveModel) -> String {
    let mut out = String::new();
    for section in sections(lang, model) {
        out.push_str(&format!("[{}]\n", section.title));
        for (chip, count) in section.runs {
            let name = chip.map_or_else(|| "---".to_string(), |id| chip_name(lang, model, id));
            out.push_str(&format!("{count}\t{name}\n"));
        }
        out.push('\n');
    }
    out
}
