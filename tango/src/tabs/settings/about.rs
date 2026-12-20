//! About pane: credits markdown and version.

use super::*;
// Explicit: macros reached only through the glob above are ambiguous.
use sweeten::widget::{column, row};

/// Holder for the parsed-once markdown Content. Tab state field
/// because `markdown::Content` is `!Sync` (interior mutability
/// for incremental parsing) and the parsed Items must outlive
/// the `Element<'_>` that `markdown::view` borrows from.
/// `OnceCell` so the parse only runs the first time the About
/// tab renders.
#[derive(Default)]
pub struct AboutMarkdown(std::cell::OnceCell<iced::widget::markdown::Content>);

impl AboutMarkdown {
    fn content(&self) -> &iced::widget::markdown::Content {
        self.0.get_or_init(|| {
            iced::widget::markdown::Content::parse(&format!(
                "# Tango {}\n{}",
                env!("CARGO_PKG_VERSION"),
                include_str!("../../../../CREDITS.md")
            ))
        })
    }
}

pub(super) fn settings_about<'a>(
    lang: &'a LanguageIdentifier,
    config: &'a config::Config,
    about: &'a AboutMarkdown,
    update_status: &crate::updater::Status,
) -> Element<'a, Message> {
    use iced::widget::markdown;

    let _ = lang; // about screen is English-only, matching legacy.

    let emblem = iced::widget::container(widgets::emblem())
        .width(Fill)
        .align_x(iced::alignment::Horizontal::Center);

    // Pull the live Theme from the same `crate::ui::theme::theme_for` the
    // App's theme callback uses — keeps link color in sync with
    // the rest of the app instead of pinning to DARK + TANGO_GREEN
    // by hand. `Settings::from(&Theme)` defaults to text-size 16,
    // so wrap to also pin the app's body text size.
    let theme = crate::ui::theme::theme_for(config);
    let style = crate::ui::theme::markdown_style(&theme);
    let settings = markdown::Settings::with_text_size(TEXT_BODY, style);
    let body: Element<'a, Message> = markdown::view(about.content().items(), settings).map(Message::OpenUrl);

    column![emblem, body, version_section(lang, update_status)]
        .spacing(12)
        // Symmetric inner padding so the emblem doesn't rub
        // the nav scanline at the top, the version section
        // breathes at the page end, and link text doesn't slam
        // the left edge.
        .padding(style::PANE_PADDING)
        .into()
}

/// Bottom-of-About version readout: the current version, and the
/// latest one if the startup check got an answer.
fn version_section<'a>(lang: &'a LanguageIdentifier, update_status: &crate::updater::Status) -> Element<'a, Message> {
    use crate::updater::Status;

    let current = env!("CARGO_PKG_VERSION");
    let latest = match update_status {
        Status::UpToDate => Some(t!(lang, "updater-up-to-date", version = current)),
        Status::Skipped { version } => Some(format!("v{version}")),
        _ => None,
    };
    let mut version_row =
        row![text(t!(lang, "updater-current-version", version = format!("v{current}"))).size(TEXT_CAPTION),]
            .spacing(8)
            .align_y(Alignment::Center);
    if let Some(latest) = latest {
        version_row = version_row.push(horizontal_space());
        version_row = version_row.push(text(t!(lang, "updater-latest-version", version = latest)).size(TEXT_CAPTION));
    }
    column![accent_hairline(), version_row].spacing(8).into()
}
