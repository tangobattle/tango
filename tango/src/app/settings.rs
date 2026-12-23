//! The settings page: what it shows, and what each of its controls does.

use super::{report, App, Pick};
use crate::bindings::{self, Button, Mapping, PadAxis, PadButton, Physical};
use crate::config::{AccentColor, DsPrimaryScreen, DsScreenStacking, RelayMode, ThemeMode, UI_SCALES};
use crate::library::STORAGE;
use crate::nav::Key;
use crate::t;
use crate::video::Filter;
use slint::ComponentHandle;
use tango_ui::{Control, PickRow, Shell, Sign};
use tango_window::{BindingRow, SettingsView};
use unic_langid::LanguageIdentifier;

/// The page's sections, by the control the list jumps to in each.
#[cfg(desktop)]
const SECTIONS: [Control; 7] = [
    Control::SettingsLanguage,
    Control::SettingsPatchUpdates,
    Control::SettingsWindowSize,
    Control::SettingsVolume,
    Control::SettingsBinding,
    Control::SettingsMatchmaking,
    Control::SettingsPrerelease,
];
/// (A page has no window size or updates: their sections start below
/// them.)
#[cfg(not(desktop))]
const SECTIONS: [Control; 7] = [
    Control::SettingsLanguage,
    Control::SettingsPatchUpdates,
    // (A phone's app has the screen whole as it is.)
    if cfg!(phone) {
        Control::SettingsUiScale
    } else {
        Control::SettingsFullscreen
    },
    Control::SettingsVolume,
    Control::SettingsBinding,
    Control::SettingsMatchmaking,
    Control::SettingsAbout,
];

/// The section a control is in.
fn section_of(id: Control) -> Option<usize> {
    Some(match id {
        Control::SettingsLanguage
        | Control::SettingsTheme
        | Control::SettingsAccent
        | Control::SettingsNickname
        | Control::SettingsStreamerMode
        | Control::SettingsDataFolder
        | Control::SettingsAddFiles => 0,
        Control::SettingsPatchUpdates | Control::SettingsPatchRepo => 1,
        Control::SettingsWindowSize
        | Control::SettingsFullscreen
        | Control::SettingsUiScale
        | Control::SettingsFractionalScaling
        | Control::SettingsVideoFilter
        | Control::SettingsHideBorder
        | Control::SettingsDsStacking
        | Control::SettingsDsPrimary => 2,
        Control::SettingsVolume => 3,
        Control::SettingsBinding | Control::SettingsBindingsReset => 4,
        Control::SettingsMatchmaking | Control::SettingsRelay | Control::SettingsShowOpponentSetup => 5,
        Control::SettingsPrerelease | Control::SettingsAbout => 6,
        _ => return None,
    })
}

/// How far a step of the volume goes.
const VOLUME_STEP: f32 = 0.05;

impl App {
    /// Everything the page shows.
    pub(super) fn show_settings(&self) {
        let lang = &self.config.language;
        let view = self.ui.global::<SettingsView>();
        let sections = [
            t!(lang, "settings-section-general"),
            t!(lang, "settings-group-patches"),
            t!(lang, "settings-section-graphics"),
            t!(lang, "settings-section-audio"),
            t!(lang, "settings-section-input"),
            t!(lang, "settings-section-netplay"),
            t!(lang, "settings-section-about"),
        ];
        view.set_sections(crate::build_view::list(sections.into_iter().map(Into::into).collect()));
        view.set_language(language_name(lang).into());
        view.set_theme(theme_name(lang, self.config.host.theme).into());
        view.set_accent(accent_name(lang, self.config.host.accent).into());
        view.set_window_size(
            self.config
                .host
                .last_window_size
                .map(|(w, h)| size_name(w as u32, h as u32))
                .unwrap_or_default()
                .into(),
        );
        view.set_ui_scale(scale_name(self.config.host.ui_scale).into());
        view.set_video_filter(Filter::from_key(&self.config.host.video_filter).name().into());
        view.set_hide_border(self.config.host.hide_emulator_border);
        let host = &self.config.host;
        view.set_nickname(host.nickname.clone().unwrap_or_default().into());
        view.set_streamer_mode(host.streamer_mode);
        view.set_data_folder(self.config.library.data_path.display().to_string().into());
        view.set_patch_updates(self.config.patch_updates);
        view.set_patch_repo(self.config.library.patch_repo.clone().into());
        view.set_fullscreen(host.fullscreen);
        view.set_fractional_scaling(host.fractional_scaling);
        view.set_ds_stacking(stacking_name(lang, host.ds_screen_stacking).into());
        view.set_ds_primary(primary_name(lang, host.ds_primary_screen).into());
        view.set_volume((host.volume * 100.0).round() as i32);
        view.set_matchmaking(self.config.library.matchmaking_endpoint.clone().into());
        view.set_relay(relay_name(lang, host.relay_mode).into());
        view.set_show_opponent_setup(host.show_opponent_setup);
        view.set_prerelease(host.allow_prerelease_upgrades);
        view.set_version(self.version_text().into());
        view.set_credits(credits().into());
        self.show_bindings();
    }

    /// A key or a pad's button, on the settings: the bindings it's in
    /// light up while it's held.
    pub(super) fn settings_key(&mut self, event: &i_slint_backend_winit::winit::event::KeyEvent) {
        if self.screen != tango_ui::Screen::Settings {
            return;
        }
        self.settings_held
            .key(crate::bindings::key_name(&event.physical_key), event.state.is_pressed());
        self.show_bindings();
    }

    pub(super) fn settings_pads(&mut self, events: &[anypad::Event]) {
        if self.screen != tango_ui::Screen::Settings || events.is_empty() {
            return;
        }
        for event in events {
            self.settings_held.pad(event);
        }
        self.show_bindings();
    }

    fn show_bindings(&self) {
        let lang = &self.config.language;
        let mapping = &self.config.host.input_mapping;
        let rows = Button::ALL
            .iter()
            .map(|button| BindingRow {
                held: mapping.held(*button, &self.settings_held),
                name: button_name(lang, *button).into(),
                keys: crate::build_view::list(
                    mapping
                        .slot(*button)
                        .iter()
                        .map(|p| physical_name(lang, p).into())
                        .collect(),
                ),
            })
            .collect();
        self.ui
            .global::<SettingsView>()
            .set_bindings(crate::build_view::list(rows));
    }

    /// The list at the left marks the section the focus is in.
    pub(super) fn show_section(&self) {
        let Some(key) = self.nav.focused() else { return };
        let section = match key.id {
            Control::Sections => Some(key.index as usize),
            id => section_of(id),
        };
        if let Some(section) = section {
            self.ui.global::<SettingsView>().set_section(section as i32);
        }
    }

    /// A control of the page.
    pub(super) fn activate_setting(&mut self, key: &Key) {
        let lang = self.config.language.clone();
        match key.id {
            Control::Sections => {
                if let Some(&first) = SECTIONS.get(key.index as usize) {
                    // (The section's title above it.)
                    self.nav.focus_at_top(first, 0, 60.0);
                    self.ui.global::<SettingsView>().set_section(key.index);
                }
            }
            Control::SettingsLanguage => self.pick_language(),
            Control::SettingsTheme => {
                let chosen = self.config.host.theme;
                let rows = THEMES.iter().map(|t| (theme_name(&lang, *t), *t == chosen)).collect();
                self.open_choices(Pick::Theme, rows);
            }
            Control::SettingsAccent => {
                let chosen = self.config.host.accent;
                let rows = AccentColor::ALL
                    .iter()
                    .map(|a| (accent_name(&lang, *a), *a == chosen))
                    .collect();
                self.open_choices(Pick::Accent, rows);
            }
            Control::SettingsWindowSize if !self.config.host.fullscreen => {
                let chosen = self.config.host.last_window_size;
                let rows = WINDOW_SIZES
                    .iter()
                    .map(|&(w, h)| (size_name(w, h), chosen == Some((w as f32, h as f32))))
                    .collect();
                self.open_choices(Pick::WindowSize, rows);
            }
            Control::SettingsUiScale => {
                let chosen = self.config.host.ui_scale;
                let rows = UI_SCALES.iter().map(|&s| (scale_name(s), s == chosen)).collect();
                self.open_choices(Pick::UiScale, rows);
            }
            Control::SettingsVideoFilter => {
                let chosen = Filter::from_key(&self.config.host.video_filter);
                let rows = Filter::ALL
                    .iter()
                    .map(|f| (f.name().to_string(), *f == chosen))
                    .collect();
                self.open_choices(Pick::VideoFilter, rows);
            }
            Control::SettingsHideBorder => {
                self.config.host.hide_emulator_border ^= true;
                self.changed_setting("hide_emulator_border");
            }
            Control::SettingsStreamerMode => {
                self.config.host.streamer_mode ^= true;
                self.changed_setting("streamer_mode");
                self.show_lobby();
            }
            Control::SettingsPrerelease => {
                // (It counts from the next start, when the app looks again.)
                self.config.host.allow_prerelease_upgrades ^= true;
                self.changed_setting("allow_prerelease_upgrades");
            }
            #[cfg(not(desktop))]
            Control::SettingsAddFiles => self.add_files(),
            Control::SettingsDataFolder => {
                let rows = [t!(&lang, "settings-data-folder-change"), t!(&lang, "save-open-folder")];
                let rows = rows
                    .into_iter()
                    .map(|text| PickRow {
                        text: text.into(),
                        enabled: true,
                        ..Default::default()
                    })
                    .collect();
                self.open_pick(Pick::DataFolder, rows, 0);
            }
            Control::SettingsPatchUpdates => {
                let on = !self.config.patch_updates;
                self.config.set_patch_updates(on);
                self.save_settings();
                if on {
                    self.fetch_index();
                }
            }
            Control::SettingsFullscreen => {
                self.config.host.fullscreen ^= true;
                self.ui.window().set_fullscreen(self.config.host.fullscreen);
                self.ui.global::<Shell>().set_fullscreen(self.config.host.fullscreen);
                self.changed_setting("fullscreen");
            }
            Control::SettingsFractionalScaling => {
                self.config.host.fractional_scaling ^= true;
                self.changed_setting("fractional_scaling");
            }
            Control::SettingsDsStacking => {
                let chosen = self.config.host.ds_screen_stacking;
                let all = [
                    DsScreenStacking::Vertical,
                    DsScreenStacking::Horizontal,
                    DsScreenStacking::PrimaryOnly,
                ];
                let rows = all.iter().map(|s| (stacking_name(&lang, *s), *s == chosen)).collect();
                self.open_choices(Pick::DsStacking, rows);
            }
            Control::SettingsDsPrimary => {
                let chosen = self.config.host.ds_primary_screen;
                let all = [DsPrimaryScreen::Upper, DsPrimaryScreen::Touch];
                let rows = all.iter().map(|s| (primary_name(&lang, *s), *s == chosen)).collect();
                self.open_choices(Pick::DsPrimary, rows);
            }
            Control::SettingsRelay => {
                let chosen = self.config.host.relay_mode;
                let all = [RelayMode::Auto, RelayMode::Always, RelayMode::Never];
                let rows = all.iter().map(|m| (relay_name(&lang, *m), *m == chosen)).collect();
                self.open_choices(Pick::Relay, rows);
            }
            Control::SettingsShowOpponentSetup => {
                self.config.host.show_opponent_setup ^= true;
                self.changed_setting("show_opponent_setup");
            }
            Control::SettingsBinding => {
                let Some(button) = Button::ALL.get(key.index as usize).copied() else {
                    return;
                };
                let mut rows = vec![PickRow {
                    text: t!(&lang, "settings-input-add").into(),
                    enabled: true,
                    ..Default::default()
                }];
                rows.extend(self.config.host.input_mapping.slot(button).iter().map(|p| PickRow {
                    text: physical_name(&lang, p).into(),
                    lead: Sign::Remove,
                    enabled: true,
                    ..Default::default()
                }));
                // (Beside the row's name, under its bindings.)
                let mut at = self.nav.focused_rect().unwrap_or_default();
                at.x += 300.0;
                at.w = 420.0;
                self.open_pick_at(Pick::Binding(key.index as usize), rows, 0, 0, at);
            }
            Control::SettingsBindingsReset => {
                self.config.host.input_mapping = Mapping::default();
                self.changed_setting("input_mapping");
            }
            _ => {}
        }
    }

    /// A pick list of a setting's choices, the one it has marked.
    fn open_choices(&mut self, pick: Pick, rows: Vec<(String, bool)>) {
        let on = rows.iter().position(|(_, on)| *on).unwrap_or(0);
        let rows = rows
            .into_iter()
            .map(|(text, on)| PickRow {
                text: text.into(),
                on,
                enabled: true,
                ..Default::default()
            })
            .collect();
        self.open_pick(pick, rows, on);
    }

    /// The languages, to pick one.
    pub(super) fn pick_language(&mut self) {
        let lang = &self.config.language;
        let langs = tango_library::lang::SUPPORTED_LANGS;
        let rows = langs
            .iter()
            .map(|l| PickRow {
                text: language_name(l).into(),
                on: l == lang,
                enabled: true,
                ..Default::default()
            })
            .collect();
        let on = langs.iter().position(|l| l == lang).unwrap_or(0);
        self.open_pick(Pick::Language, rows, on);
    }

    /// A choice picked from one of the page's lists.
    pub(super) fn picked_setting(&mut self, pick: &Pick, at: usize) {
        match pick {
            Pick::Language => {
                let Some(lang) = tango_library::lang::SUPPORTED_LANGS.get(at).cloned() else {
                    return;
                };
                self.config.set_language(lang);
                self.save_settings();
                self.speak();
                self.show();
            }
            Pick::DataFolder => match at {
                0 => self.change_data_folder(),
                _ => report(
                    "open the data folder",
                    crate::host::open_folder(&self.config.library.data_path),
                ),
            },
            Pick::Theme => {
                let Some(t) = THEMES.get(at) else { return };
                self.config.host.theme = *t;
                crate::theme::apply(&self.ui, self.config.host.theme, self.config.host.accent);
                self.changed_setting("theme");
            }
            Pick::Accent => {
                let Some(a) = AccentColor::ALL.get(at) else { return };
                self.config.host.accent = *a;
                crate::theme::apply(&self.ui, self.config.host.theme, self.config.host.accent);
                self.changed_setting("accent");
            }
            Pick::WindowSize => {
                let Some(&(w, h)) = WINDOW_SIZES.get(at) else { return };
                use i_slint_backend_winit::{winit::dpi::LogicalSize, WinitWindowAccessor};
                self.ui.window().with_winit_window(|window| {
                    let _ = window.request_inner_size(LogicalSize::new(w as f64, h as f64));
                });
                self.config.host.last_window_size = Some((w as f32, h as f32));
                self.changed_setting("last_window_size");
            }
            Pick::UiScale => {
                let Some(&scale) = UI_SCALES.get(at) else { return };
                self.config.host.ui_scale = scale;
                self.resized();
                self.changed_setting("ui_scale");
            }
            Pick::VideoFilter => {
                let Some(f) = Filter::ALL.get(at) else { return };
                self.config.host.video_filter = f.key().to_string();
                self.changed_setting("video_filter");
            }
            Pick::DsStacking => {
                let all = [
                    DsScreenStacking::Vertical,
                    DsScreenStacking::Horizontal,
                    DsScreenStacking::PrimaryOnly,
                ];
                let Some(s) = all.get(at) else { return };
                self.config.host.ds_screen_stacking = *s;
                self.changed_setting("ds_screen_stacking");
            }
            Pick::DsPrimary => {
                let all = [DsPrimaryScreen::Upper, DsPrimaryScreen::Touch];
                let Some(s) = all.get(at) else { return };
                self.config.host.ds_primary_screen = *s;
                self.changed_setting("ds_primary_screen");
            }
            Pick::Relay => {
                let all = [RelayMode::Auto, RelayMode::Always, RelayMode::Never];
                let Some(m) = all.get(at) else { return };
                self.config.host.relay_mode = *m;
                self.changed_setting("relay_mode");
            }
            Pick::Binding(row) => {
                let Some(button) = Button::ALL.get(*row).copied() else {
                    return;
                };
                if at == 0 {
                    self.capturing = Some(button);
                    self.ui.global::<SettingsView>().set_capturing(*row as i32);
                    self.show_hints();
                    return;
                }
                let slot = self.config.host.input_mapping.slot_mut(button);
                if at - 1 < slot.len() {
                    slot.remove(at - 1);
                    self.changed_setting("input_mapping");
                }
            }
            _ => {}
        }
    }

    /// Ask where the data is to be kept, and keep it there.
    #[cfg(desktop)]
    fn change_data_folder(&mut self) {
        let chosen = rfd::AsyncFileDialog::new()
            .set_directory(&self.config.library.data_path)
            .pick_folder();
        self.after_here(chosen, |app, chosen| {
            if let Some(folder) = chosen {
                app.data_folder_chosen(folder.path().to_path_buf());
            }
        });
    }

    /// (A page keeps its data itself, with no folder for it; and so does a
    /// phone's app.)
    #[cfg(not(desktop))]
    fn change_data_folder(&mut self) {}

    /// The data is to be kept here: its folders are made, and read.
    #[cfg(desktop)]
    fn data_folder_chosen(&mut self, folder: std::path::PathBuf) {
        self.config.library.data_path = folder;
        let library = &self.config.library;
        for dir in [
            library.roms_path(),
            library.saves_path(),
            library.patches_path(),
            library.replays_path(),
        ] {
            if let Err(e) = std::fs::create_dir_all(&dir) {
                log::warn!("{} couldn't be made: {e}", dir.display());
            }
        }
        self.save_settings();
        self.show_settings();
        self.library.selection = Default::default();
        self.library.model = None;
        self.rescan();
    }

    /// A field's text, as it is typed and as it is left.
    pub(super) fn edited_setting(&mut self, id: Control, text: String, done: bool) {
        let view = self.ui.global::<SettingsView>();
        match id {
            Control::SettingsNickname => {
                view.set_nickname(text.as_str().into());
                let name = text.trim();
                self.config.host.nickname = (!name.is_empty()).then(|| name.to_string());
                self.config.changed("nickname");
                self.reconcile();
            }
            Control::SettingsPatchRepo => {
                view.set_patch_repo(text.as_str().into());
                self.config.library.patch_repo = text.trim().to_string();
            }
            Control::SettingsMatchmaking => {
                view.set_matchmaking(text.as_str().into());
                self.config.library.matchmaking_endpoint = text.trim().to_string();
            }
            _ => return,
        }
        if done {
            self.save_settings();
        }
    }

    /// Left or Right on the volume: a step down or up.
    pub(super) fn step_volume(&mut self, by: f32) {
        let volume = self.config.host.volume + by * VOLUME_STEP;
        self.set_volume((volume / VOLUME_STEP).round() * VOLUME_STEP);
    }

    /// The volume, to the percent.
    pub(super) fn set_volume(&mut self, volume: f32) {
        let volume = (volume.clamp(0.0, 1.0) * 100.0).round() / 100.0;
        if (volume - self.config.host.volume).abs() < f32::EPSILON {
            return;
        }
        self.config.host.volume = volume;
        if let Some(audio) = &self.audio {
            audio.set_volume(volume);
        }
        self.changed_setting("volume");
    }

    /// A key, while a binding is asked for. Whether it was taken.
    pub(super) fn capture_key(&mut self, event: &i_slint_backend_winit::winit::event::KeyEvent) -> bool {
        use i_slint_backend_winit::winit::keyboard::{Key as Logical, NamedKey};
        if self.capturing.is_none() {
            return false;
        }
        if !event.state.is_pressed() || event.repeat {
            return true;
        }
        if event.logical_key == Logical::Named(NamedKey::Escape) {
            self.stop_capture();
            return true;
        }
        self.bind(Physical::Key(bindings::key_name(&event.physical_key)));
        true
    }

    /// The pads, while a binding is asked for. Whether they were.
    pub(super) fn capture_pads(&mut self, events: &[anypad::Event]) -> bool {
        if self.capturing.is_none() {
            return false;
        }
        for event in events {
            let physical = match event.kind {
                anypad::EventKind::Pressed(button) => Physical::Button(PadButton::of(button)),
                anypad::EventKind::Moved(axis, value) if value.abs() > 0.75 => Physical::Axis {
                    axis: PadAxis::of(axis),
                    dir: if value > 0.0 {
                        bindings::Dir::Positive
                    } else {
                        bindings::Dir::Negative
                    },
                },
                _ => continue,
            };
            self.bind(physical);
            break;
        }
        true
    }

    fn bind(&mut self, physical: Physical) {
        let Some(button) = self.capturing else { return };
        let slot = self.config.host.input_mapping.slot_mut(button);
        if !slot.contains(&physical) {
            slot.push(physical);
        }
        self.stop_capture();
        self.changed_setting("input_mapping");
    }

    fn stop_capture(&mut self) {
        self.capturing = None;
        self.ui.global::<SettingsView>().set_capturing(-1);
        self.show_hints();
    }

    /// A setting changed: written, and shown.
    fn changed_setting(&mut self, key: &'static str) {
        self.config.changed(key);
        self.save_settings();
        self.show_settings();
        self.place_pictures();
        // (Paused, a game has no next frame to show it.)
        self.draw_pictures();
    }

    fn save_settings(&self) {
        self.config.save(&STORAGE);
    }
}

/// A language, in its own words.
const THEMES: [ThemeMode; 2] = [ThemeMode::Dark, ThemeMode::Light];

/// The window sizes offered.
pub(super) const WINDOW_SIZES: [(u32, u32); 10] = [
    (960, 720),
    (1280, 720),
    (1280, 800),
    (1366, 768),
    (1440, 900),
    (1600, 900),
    (1680, 1050),
    (1920, 1080),
    (2560, 1440),
    (3840, 2160),
];

fn size_name(width: u32, height: u32) -> String {
    format!("{width}×{height}")
}

fn scale_name(scale: f32) -> String {
    format!("{}%", (scale * 100.0).round())
}

fn theme_name(lang: &LanguageIdentifier, theme: ThemeMode) -> String {
    match theme {
        ThemeMode::Dark => t!(lang, "settings-theme-dark"),
        ThemeMode::Light => t!(lang, "settings-theme-light"),
    }
}

fn accent_name(lang: &LanguageIdentifier, accent: AccentColor) -> String {
    match accent {
        AccentColor::TangoGreen => t!(lang, "settings-accent-tango-green"),
        AccentColor::MegaManBlue => t!(lang, "settings-accent-megaman-blue"),
        AccentColor::ProtoManRed => t!(lang, "settings-accent-protoman-red"),
        AccentColor::RollPink => t!(lang, "settings-accent-roll-pink"),
        AccentColor::GutsManYellow => t!(lang, "settings-accent-gutsman-yellow"),
        AccentColor::BassPurple => t!(lang, "settings-accent-bass-purple"),
    }
}

pub(super) fn language_name(lang: &LanguageIdentifier) -> String {
    crate::i18n::t_opt(lang, "LANGUAGE", &[]).unwrap_or_else(|| lang.to_string())
}

fn stacking_name(lang: &LanguageIdentifier, stacking: DsScreenStacking) -> String {
    match stacking {
        DsScreenStacking::Vertical => t!(lang, "settings-ds-screen-stacking-vertical"),
        DsScreenStacking::Horizontal => t!(lang, "settings-ds-screen-stacking-horizontal"),
        DsScreenStacking::PrimaryOnly => t!(lang, "settings-ds-screen-stacking-primary-only"),
    }
}

fn primary_name(lang: &LanguageIdentifier, primary: DsPrimaryScreen) -> String {
    match primary {
        DsPrimaryScreen::Upper => t!(lang, "settings-ds-primary-screen-upper"),
        DsPrimaryScreen::Touch => t!(lang, "settings-ds-primary-screen-touch"),
    }
}

fn relay_name(lang: &LanguageIdentifier, mode: RelayMode) -> String {
    match mode {
        RelayMode::Auto => t!(lang, "settings-use-relay-auto"),
        RelayMode::Always => t!(lang, "settings-use-relay-always"),
        RelayMode::Never => t!(lang, "settings-use-relay-never"),
    }
}

fn button_name(lang: &LanguageIdentifier, button: Button) -> String {
    match button {
        Button::Up => t!(lang, "input-key-up"),
        Button::Down => t!(lang, "input-key-down"),
        Button::Left => t!(lang, "input-key-left"),
        Button::Right => t!(lang, "input-key-right"),
        Button::A => t!(lang, "input-key-a"),
        Button::B => t!(lang, "input-key-b"),
        Button::X => t!(lang, "input-key-x"),
        Button::Y => t!(lang, "input-key-y"),
        Button::L => t!(lang, "input-key-l"),
        Button::R => t!(lang, "input-key-r"),
        Button::Start => t!(lang, "input-key-start"),
        Button::Select => t!(lang, "input-key-select"),
        Button::Mic => t!(lang, "input-key-mic"),
        Button::SpeedUp => t!(lang, "input-key-speed-up"),
        Button::Setups => t!(lang, "input-key-setups"),
    }
}

/// A key's or a pad's input, as its cap says it.
pub(super) fn physical_name(lang: &LanguageIdentifier, physical: &Physical) -> String {
    match physical {
        Physical::Key(name) => key_cap(name),
        Physical::Button(button) => pad_button_name(lang, *button),
        Physical::Axis { axis, dir } => {
            let sign = match dir {
                bindings::Dir::Positive => "+",
                bindings::Dir::Negative => "−",
            };
            format!("{sign}{}", pad_axis_name(lang, *axis))
        }
    }
}

/// A key by what is printed on it, near enough: `KeyZ` is Z.
fn key_cap(name: &str) -> String {
    let arrow = match name {
        "ArrowUp" => Some("↑"),
        "ArrowDown" => Some("↓"),
        "ArrowLeft" => Some("←"),
        "ArrowRight" => Some("→"),
        _ => None,
    };
    if let Some(arrow) = arrow {
        return arrow.into();
    }
    for prefix in ["Key", "Digit"] {
        if let Some(rest) = name.strip_prefix(prefix).filter(|r| r.len() == 1) {
            return rest.into();
        }
    }
    for (suffix, side) in [("Left", "L"), ("Right", "R")] {
        if let Some(rest) = name.strip_suffix(suffix).filter(|r| !r.is_empty()) {
            return format!("{side} {rest}");
        }
    }
    name.into()
}

fn pad_button_name(lang: &LanguageIdentifier, button: PadButton) -> String {
    match button {
        PadButton::South => t!(lang, "input-gamepad-south"),
        PadButton::East => t!(lang, "input-gamepad-east"),
        PadButton::West => t!(lang, "input-gamepad-west"),
        PadButton::North => t!(lang, "input-gamepad-north"),
        PadButton::Select => t!(lang, "input-gamepad-select"),
        PadButton::Start => t!(lang, "input-gamepad-start"),
        PadButton::Mode => t!(lang, "input-gamepad-mode"),
        PadButton::LeftThumb => t!(lang, "input-gamepad-left-thumb"),
        PadButton::RightThumb => t!(lang, "input-gamepad-right-thumb"),
        PadButton::LeftShoulder => t!(lang, "input-gamepad-left-shoulder"),
        PadButton::RightShoulder => t!(lang, "input-gamepad-right-shoulder"),
        PadButton::DPadUp => t!(lang, "input-gamepad-dpad-up"),
        PadButton::DPadDown => t!(lang, "input-gamepad-dpad-down"),
        PadButton::DPadLeft => t!(lang, "input-gamepad-dpad-left"),
        PadButton::DPadRight => t!(lang, "input-gamepad-dpad-right"),
        PadButton::Misc1 => t!(lang, "input-gamepad-misc1"),
        PadButton::Misc2 => t!(lang, "input-gamepad-misc2"),
        PadButton::Misc3 => t!(lang, "input-gamepad-misc3"),
        PadButton::Misc4 => t!(lang, "input-gamepad-misc4"),
        PadButton::Misc5 => t!(lang, "input-gamepad-misc5"),
        PadButton::Misc6 => t!(lang, "input-gamepad-misc6"),
        PadButton::RightPaddle1 => t!(lang, "input-gamepad-right-paddle1"),
        PadButton::LeftPaddle1 => t!(lang, "input-gamepad-left-paddle1"),
        PadButton::RightPaddle2 => t!(lang, "input-gamepad-right-paddle2"),
        PadButton::LeftPaddle2 => t!(lang, "input-gamepad-left-paddle2"),
        PadButton::Touchpad => t!(lang, "input-gamepad-touchpad"),
    }
}

fn pad_axis_name(lang: &LanguageIdentifier, axis: PadAxis) -> String {
    match axis {
        PadAxis::LeftStickX => t!(lang, "input-gamepad-axis-left-stick-x"),
        PadAxis::LeftStickY => t!(lang, "input-gamepad-axis-left-stick-y"),
        PadAxis::RightStickX => t!(lang, "input-gamepad-axis-right-stick-x"),
        PadAxis::RightStickY => t!(lang, "input-gamepad-axis-right-stick-y"),
        PadAxis::TriggerLeft => t!(lang, "input-gamepad-axis-trigger-left"),
        PadAxis::TriggerRight => t!(lang, "input-gamepad-axis-trigger-right"),
    }
}

/// Who made Tango, from its credits, their links to follow.
fn credits() -> slint::StyledText {
    crate::markdown::styled(include_str!("../../../CREDITS.md"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_keys_cap_says_what_is_printed_on_it() {
        assert_eq!(key_cap("KeyZ"), "Z");
        assert_eq!(key_cap("Digit1"), "1");
        assert_eq!(key_cap("ArrowUp"), "↑");
        assert_eq!(key_cap("ShiftLeft"), "L Shift");
        assert_eq!(key_cap("Enter"), "Enter");
    }
}
