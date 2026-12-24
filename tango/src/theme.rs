//! The colors, for the theme and the accent chosen. The UI's own file has
//! the dark theme in Tango's green; this sets every color from the two
//! settings: the accent runs
//! the chrome (actions, panel lines), while the cursor stays gold and the
//! build's own colors keep their meaning.

use crate::config::{AccentColor, ThemeMode};
use slint::{Color, ComponentHandle};
use tango_ui::Theme;
use tango_window::AppWindow;

fn rgb(hex: u32) -> Color {
    Color::from_argb_u8(255, (hex >> 16) as u8, (hex >> 8) as u8, hex as u8)
}

fn rgba(hex: u32) -> Color {
    Color::from_argb_u8(hex as u8, (hex >> 24) as u8, (hex >> 16) as u8, (hex >> 8) as u8)
}

/// `a` taken `by` of the way to `b`.
fn mix(a: Color, b: Color, by: f32) -> Color {
    let ch = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * by).round() as u8;
    Color::from_argb_u8(
        ch(a.alpha(), b.alpha()),
        ch(a.red(), b.red()),
        ch(a.green(), b.green()),
        ch(a.blue(), b.blue()),
    )
}

/// `color`, let through to `alpha`.
fn faint(color: Color, alpha: u8) -> Color {
    Color::from_argb_u8(alpha, color.red(), color.green(), color.blue())
}

/// The accent, bright on the dark theme and deep on the light.
fn accent(accent: AccentColor, dark: bool) -> Color {
    rgb(match (accent, dark) {
        (AccentColor::TangoGreen, _) => 0x4caf50,
        (AccentColor::MegaManBlue, true) => 0x4da6ff,
        (AccentColor::MegaManBlue, false) => 0x145cc2,
        (AccentColor::ProtoManRed, true) => 0xef4056,
        (AccentColor::ProtoManRed, false) => 0xb71c30,
        (AccentColor::RollPink, true) => 0xff6ea8,
        (AccentColor::RollPink, false) => 0xc22f6d,
        (AccentColor::GutsManYellow, true) => 0xe6b422,
        (AccentColor::GutsManYellow, false) => 0x967118,
        (AccentColor::BassPurple, true) => 0xae6ff5,
        (AccentColor::BassPurple, false) => 0x6a35b5,
    })
}

/// Set every color.
pub fn apply(ui: &AppWindow, mode: ThemeMode, chosen: AccentColor) {
    let theme = ui.global::<Theme>();
    let dark = mode == ThemeMode::Dark;
    let action = accent(chosen, dark);
    if dark {
        // (Everything has some of the accent in it: more of it the nearer
        // it stands.)
        let ground = mix(rgb(0x0a0d10), action, 0.08);
        theme.set_ground(ground);
        theme.set_ground_foot(mix(rgb(0x060809), action, 0.02));
        theme.set_glow(faint(action, 0x29));
        theme.set_pattern(faint(action, 0x14));
        theme.set_bar(mix(rgb(0x060809), action, 0.03));
        theme.set_panel(mix(rgb(0x0d1114), action, 0.08));
        theme.set_raised(mix(rgb(0x141a1c), action, 0.12));
        theme.set_raised_hover(mix(rgb(0x141a1c), action, 0.24));
        theme.set_inset(mix(rgb(0x050708), action, 0.02));
        theme.set_dead(mix(rgb(0x0d1114), action, 0.04));
        theme.set_shade(rgba(0x060708d6));
        theme.set_ring(rgba(0xffffff0a));
        theme.set_hover(rgba(0xffffff0d));
        // (Tango's green has its own, which these come close to.)
        if chosen == AccentColor::TangoGreen {
            theme.set_line(rgb(0x2f5233));
            theme.set_control(rgb(0x3c6b41));
        } else {
            theme.set_line(mix(ground, action, 0.42));
            theme.set_control(mix(ground, action, 0.6));
        }
        theme.set_dead_line(rgb(0x2a2f2d));
        theme.set_key_line(rgb(0x5a625f));
        theme.set_text(rgb(0xeceeed));
        theme.set_soft(rgb(0xc3c9c6));
        theme.set_muted(rgb(0xa3aaa7));
        theme.set_dim(rgb(0x7f8784));
        theme.set_action(action);
        theme.set_action_hover(mix(action, rgb(0xffffff), 0.2));
        theme.set_action_ink(mix(action, rgb(0x000000), 0.9));
        theme.set_gold(rgb(0xffd23d));
        theme.set_gold_ink(rgb(0x142234));
        theme.set_gold_tint(rgba(0xffd23d1f));
        theme.set_gold_glow(rgba(0xffd23d80));
        theme.set_bad(rgb(0xff9b8f));
        theme.set_bad_line(rgb(0xb0493f));
        theme.set_mega(rgb(0x6cc4ff));
        theme.set_giga(rgb(0xff8fc0));
        theme.set_dark(rgb(0xb3a1ff));
        theme.set_code(rgb(0xffb62e));
        theme.set_regular(rgb(0xff7d9a));
        theme.set_tag(rgb(0x7fe36c));
        theme.set_you_line(rgb(0xa8423a));
        theme.set_you_deep(rgb(0x4a1d1a));
        theme.set_you_fade(rgb(0x1a1514));
        theme.set_you_label(rgb(0xffa79e));
        theme.set_you_soft(rgb(0xd0c6c4));
        theme.set_them_line(rgb(0x3567ad));
        theme.set_them_deep(rgb(0x172f52));
        theme.set_them_fade(rgb(0x14171b));
        theme.set_them_label(rgb(0xa9cbff));
        theme.set_them_soft(rgb(0xc3cad4));
    } else {
        // A warm cream and slate: the same UI under daylight.
        let ground = rgb(0xf3eedc);
        theme.set_ground(ground);
        theme.set_ground_foot(rgb(0xe9e2cb));
        theme.set_glow(faint(action, 0x1a));
        theme.set_pattern(faint(action, 0x1c));
        theme.set_bar(rgb(0xe7e0c8));
        theme.set_panel(rgb(0xfaf7ec));
        theme.set_raised(rgb(0xfffdf6));
        theme.set_raised_hover(mix(rgb(0xfffdf6), action, 0.1));
        theme.set_inset(rgb(0xe9e3cf));
        theme.set_dead(rgb(0xebe5d3));
        theme.set_shade(rgba(0x1422348c));
        theme.set_ring(rgba(0x1422340d));
        theme.set_hover(rgba(0x14223410));
        theme.set_line(mix(ground, action, 0.45));
        theme.set_control(mix(ground, action, 0.7));
        theme.set_dead_line(rgb(0xd3cbb3));
        theme.set_key_line(rgb(0x9a9a8e));
        theme.set_text(rgb(0x142234));
        theme.set_soft(rgb(0x2c3a4c));
        theme.set_muted(rgb(0x4b5868));
        theme.set_dim(rgb(0x6b7480));
        theme.set_action(action);
        theme.set_action_hover(mix(action, rgb(0x000000), 0.12));
        theme.set_action_ink(rgb(0xffffff));
        // (Bright gold has no contrast on cream: it goes amber.)
        theme.set_gold(rgb(0xc98a00));
        theme.set_gold_ink(rgb(0xffffff));
        theme.set_gold_tint(rgba(0xc98a0024));
        theme.set_gold_glow(rgba(0xc98a0066));
        theme.set_bad(rgb(0xc0392b));
        theme.set_bad_line(rgb(0xd1574a));
        theme.set_mega(rgb(0x1f6fb5));
        theme.set_giga(rgb(0xc2306e));
        theme.set_dark(rgb(0x6a4fd0));
        theme.set_code(rgb(0xa86400));
        theme.set_regular(rgb(0xc4365a));
        theme.set_tag(rgb(0x2f8a2a));
        theme.set_you_line(rgb(0xc96a5e));
        theme.set_you_deep(rgb(0xf3d3cb));
        theme.set_you_fade(rgb(0xfaf7ec));
        theme.set_you_label(rgb(0xa3352a));
        theme.set_you_soft(rgb(0x5b4743));
        theme.set_them_line(rgb(0x5b88c4));
        theme.set_them_deep(rgb(0xd3e1f3));
        theme.set_them_fade(rgb(0xfaf7ec));
        theme.set_them_label(rgb(0x2a5c9e));
        theme.set_them_soft(rgb(0x3d4b5e));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixing_goes_the_way_asked() {
        let (a, b) = (rgb(0x000000), rgb(0xffffff));
        assert_eq!(mix(a, b, 0.0), a);
        assert_eq!(mix(a, b, 1.0), b);
        assert_eq!(mix(a, b, 0.5), rgb(0x808080));
        assert_eq!(rgba(0x11223344).alpha(), 0x44);
        assert_eq!(rgba(0x11223344).red(), 0x11);
    }
}
