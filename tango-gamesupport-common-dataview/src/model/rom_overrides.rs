//! Applies a patch's `[rom_overrides]` on top of a game's own assets.
//!
//! The schema itself lives in `tango_patch::Overrides` (it's part of the
//! package format, and the bundler validates it at pack time). This
//! module is only the runtime layering.

use tango_gamesupport::OtherVersionChips;
use tango_patch::overrides::{ChipOverride, NavicustPartOverride, PatchCard56Override};

/// A patch card effect name template, resolved against an effect's
/// parameter. The format stores parts as `{ t = "text" }` or
/// `{ p = 1 }`; `p == 1` is the effect's parameter, doubled by ten for
/// the two id's that record it in tens.
fn render_effect_name(
    parts: &[tango_patch::overrides::TemplatePart],
    effect: &crate::rom::PatchCard56Effect,
) -> String {
    parts
        .iter()
        .map(|part| {
            if let Some(t) = &part.t {
                t.clone()
            } else if part.p == Some(1) {
                let mut parameter = effect.parameter as u32;
                if effect.id == 0x00 || effect.id == 0x02 {
                    parameter *= 10;
                }
                format!("{parameter}")
            } else {
                String::new()
            }
        })
        .collect()
}

pub struct OverridenAssets {
    assets: Box<dyn crate::rom::Assets + Send + Sync>,
    overrides: tango_patch::Overrides,
    other_versions: Vec<OtherVersionChips>,
}

impl OverridenAssets {
    pub fn new(
        assets: Box<dyn crate::rom::Assets + Send + Sync>,
        overrides: tango_patch::Overrides,
        other_versions: Vec<OtherVersionChips>,
    ) -> Self {
        Self {
            assets,
            overrides,
            other_versions,
        }
    }
}

pub struct OverridenChip<'a> {
    chip: Box<dyn crate::rom::Chip + 'a>,
    id: usize,
    overrides: Option<&'a Vec<ChipOverride>>,
}

impl<'a> crate::rom::Chip for OverridenChip<'a> {
    fn name(&self) -> Option<String> {
        self.overrides
            .and_then(|v| v.get(self.id).and_then(|v| v.name.clone()))
            .or_else(|| self.chip.name())
    }
    fn description(&self) -> Option<String> {
        self.overrides
            .and_then(|v| v.get(self.id).and_then(|v| v.description.clone()))
            .or_else(|| self.chip.description())
    }
    fn icon(&self) -> image::RgbaImage {
        self.chip.icon()
    }
    fn image(&self) -> image::RgbaImage {
        self.chip.image()
    }
    fn codes(&self) -> Vec<char> {
        self.chip.codes()
    }
    fn element(&self) -> usize {
        self.chip.element()
    }
    fn class(&self) -> crate::rom::ChipClass {
        self.chip.class()
    }
    fn dark(&self) -> bool {
        self.chip.dark()
    }
    fn mb(&self) -> u8 {
        self.chip.mb()
    }
    fn attack_power(&self) -> u32 {
        self.chip.attack_power()
    }
    fn library_sort_order(&self) -> Option<usize> {
        self.chip.library_sort_order()
    }
}

pub struct OverridenNavicustPart<'a> {
    navicust_part: Box<dyn crate::rom::NavicustPart + 'a>,
    id: usize,
    overrides: Option<&'a Vec<NavicustPartOverride>>,
}

impl<'a> crate::rom::NavicustPart for OverridenNavicustPart<'a> {
    fn name(&self) -> Option<String> {
        self.overrides
            .and_then(|v| v.get(self.id).and_then(|v| v.name.clone()))
            .or_else(|| self.navicust_part.name())
    }
    fn description(&self) -> Option<String> {
        self.overrides
            .and_then(|v| v.get(self.id).and_then(|v| v.description.clone()))
            .or_else(|| self.navicust_part.description())
    }
    fn color(&self) -> Option<crate::rom::NavicustPartColor> {
        self.navicust_part.color()
    }
    fn is_solid(&self) -> bool {
        self.navicust_part.is_solid()
    }
    fn compressed_bitmap(&self) -> Option<crate::rom::NavicustBitmap> {
        self.navicust_part.compressed_bitmap()
    }
    fn uncompressed_bitmap(&self) -> crate::rom::NavicustBitmap {
        self.navicust_part.uncompressed_bitmap()
    }
}

pub struct OverridenPatchCard56<'a> {
    patch_card56: Box<dyn crate::rom::PatchCard56 + 'a>,
    id: usize,
    overrides: Option<&'a Vec<PatchCard56Override>>,
    effect_overrides: Option<&'a Vec<tango_patch::overrides::PatchCard56EffectOverride>>,
}

impl<'a> crate::rom::PatchCard56 for OverridenPatchCard56<'a> {
    fn name(&self) -> Option<String> {
        self.overrides
            .and_then(|v| v.get(self.id).and_then(|v| v.name.clone()))
            .or_else(|| self.patch_card56.name())
    }
    fn mb(&self) -> u8 {
        self.patch_card56.mb()
    }
    fn effects(&self) -> Vec<crate::rom::PatchCard56Effect> {
        self.patch_card56
            .effects()
            .into_iter()
            .map(|e| crate::rom::PatchCard56Effect {
                name: self
                    .effect_overrides
                    .and_then(|v| v.get(e.id).and_then(|v| v.name_template.as_ref()))
                    .map(|parts| render_effect_name(parts, &e))
                    .or_else(|| e.name.clone()),
                ..e
            })
            .collect()
    }
}

impl crate::rom::Assets for OverridenAssets {
    fn chip_is_legal(&self, id: usize) -> bool {
        chip_is_legal_with_override(
            self.assets.chip_is_legal(id),
            self.overrides.legal_chip_ranges.as_deref(),
            id,
        )
    }

    /// (By what the patch makes legal in the other version, if it says, or
    /// else by what the game does.)
    fn chip_other_version(&self, id: usize) -> Option<u8> {
        if self.chip_is_legal(id) {
            return None;
        }
        let mut patched = self.other_versions.iter();
        if let Some(other) = patched.find(|other| in_ranges(&other.legal_chip_ranges, id)) {
            return Some(other.variant);
        }
        let game = self.assets.chip_other_version(id);
        game.filter(|&variant| self.other_versions.iter().all(|other| other.variant != variant))
    }

    fn chip<'a>(&'a self, id: usize) -> Option<Box<dyn crate::rom::Chip + 'a>> {
        self.assets.chip(id).map(|chip| {
            Box::new(OverridenChip {
                chip,
                id,
                overrides: self.overrides.chips.as_ref(),
            }) as Box<dyn crate::rom::Chip + 'a>
        })
    }
    fn num_chips(&self) -> usize {
        self.assets.num_chips()
    }
    fn element_icon(&self, id: usize) -> Option<image::RgbaImage> {
        self.assets.element_icon(id)
    }
    fn patch_card56<'a>(&'a self, id: usize) -> Option<Box<dyn crate::rom::PatchCard56 + 'a>> {
        self.assets.patch_card56(id).map(|patch_card56| {
            Box::new(OverridenPatchCard56 {
                patch_card56,
                id,
                overrides: self.overrides.patch_card56s.as_ref(),
                effect_overrides: self.overrides.patch_card56_effects.as_ref(),
            }) as Box<dyn crate::rom::PatchCard56 + 'a>
        })
    }
    fn num_patch_card56s(&self) -> usize {
        self.assets.num_patch_card56s()
    }
    fn navicust_part<'a>(&'a self, id: usize) -> Option<Box<dyn crate::rom::NavicustPart + 'a>> {
        self.assets.navicust_part(id).map(|navicust_part| {
            Box::new(OverridenNavicustPart {
                navicust_part,
                id,
                overrides: self.overrides.navicust_parts.as_ref(),
            }) as Box<dyn crate::rom::NavicustPart + 'a>
        })
    }
    fn num_navicust_parts(&self) -> usize {
        self.assets.num_navicust_parts()
    }
    fn style_name(&self, id: usize) -> Option<String> {
        self.overrides
            .styles
            .as_ref()
            .and_then(|v| v.get(id).and_then(|v| v.name.clone()))
            .or_else(|| self.assets.style_name(id))
    }
    fn navi<'a>(&'a self, id: usize) -> Option<Box<dyn crate::rom::Navi + 'a>> {
        self.assets.navi(id)
    }
    fn num_navis(&self) -> usize {
        self.assets.num_navis()
    }
    fn navi_order(&self) -> &[&[usize]] {
        self.assets.navi_order()
    }
    fn navicust_layout(&self) -> Option<crate::rom::NavicustLayout> {
        self.assets.navicust_layout()
    }
    fn chips_have_mb(&self) -> bool {
        self.assets.chips_have_mb()
    }
    fn underlying_any(&self) -> &dyn std::any::Any {
        // Game-specific UIs downcast through this to the game's own
        // assets (BN4's Mod Card catalog). Only name-override-able
        // entities live on the shared trait, so skipping this layer
        // loses nothing a patch could have overridden.
        self.assets.underlying_any()
    }
}

fn chip_is_legal_with_override(base_legal: bool, ranges: Option<&[[usize; 2]]>, id: usize) -> bool {
    ranges.map_or(base_legal, |ranges| in_ranges(ranges, id))
}

fn in_ranges(ranges: &[[usize; 2]], id: usize) -> bool {
    ranges.iter().any(|[start, end]| *start <= id && id <= *end)
}

#[cfg(test)]
mod legal_chip_tests {
    use super::{chip_is_legal_with_override, OtherVersionChips, OverridenAssets};
    use crate::rom::Assets;

    /// Chips 1 and 2 are this version's, and 3 the other's.
    struct Game;

    impl Assets for Game {
        fn chip_is_legal(&self, id: usize) -> bool {
            id == 1 || id == 2
        }
        fn chip_other_version(&self, id: usize) -> Option<u8> {
            (id == 3).then_some(1)
        }
    }

    fn others(here: Option<[usize; 2]>, other: Option<[usize; 2]>) -> Vec<usize> {
        let overrides = tango_patch::Overrides {
            legal_chip_ranges: here.map(|range| vec![range]),
            ..Default::default()
        };
        let other = other.map(|range| OtherVersionChips {
            variant: 1,
            legal_chip_ranges: vec![range],
        });
        let assets = OverridenAssets::new(Box::new(Game), overrides, other.into_iter().collect());
        (0..6).filter(|&id| assets.chip_other_version(id) == Some(1)).collect()
    }

    #[test]
    fn a_patch_says_which_chips_are_the_other_versions() {
        assert_eq!(others(None, None), [3]);
        assert_eq!(others(Some([1, 2]), Some([2, 4])), [3, 4]);
        assert!(others(Some([1, 4]), Some([1, 4])).is_empty());
        assert_eq!(others(None, Some([4, 4])), [4]);
        // (One the patch bans here isn't the other version's for that.)
        assert_eq!(others(Some([1, 1]), None), [3]);
        assert!(others(Some([3, 3]), None).is_empty());
    }

    #[test]
    fn patch_ranges_replace_the_base_answer_including_when_empty() {
        assert!(chip_is_legal_with_override(true, None, 2));
        assert!(!chip_is_legal_with_override(true, Some(&[[7, 9]]), 2));
        assert!(chip_is_legal_with_override(false, Some(&[[7, 9]]), 8));
        assert!(!chip_is_legal_with_override(true, Some(&[]), 2));
    }
}
