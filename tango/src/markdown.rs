//! Markdown as the UI draws it: a patch's README, the credits.
//!
//! Slint's styled text reads a part of CommonMark: no headings, images,
//! quotes or rules, and a line break where the source has one. So what it
//! can't read is made into what it can first, and a paragraph's lines
//! are one line.

/// A README's markdown, as the screen can draw it: its headings bold, its
/// images their alt text, its quotes and rules plain; or, where it won't
/// read as markdown even so, its words.
pub fn styled(markdown: &str) -> slint::StyledText {
    // (A paragraph's lines are one line: the styled text breaks where the
    // markdown does, and READMEs are wrapped by hand.)
    let mut blocks: Vec<String> = vec![];
    let mut open = false;
    let mut fenced = false;
    for line in markdown.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            fenced = !fenced;
            open = false;
            continue;
        }
        if fenced {
            blocks.push(format!("`{}`", line.trim_end()));
            continue;
        }
        let heading = trimmed.strip_prefix('#').map(|l| l.trim_start_matches('#').trim());
        let item = trimmed.starts_with("- ")
            || trimmed.starts_with("* ")
            || trimmed.starts_with("+ ")
            || trimmed
                .split_once(". ")
                .is_some_and(|(n, _)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
        let line = match heading {
            Some(heading) if !heading.is_empty() => {
                blocks.push(format!("**{heading}**"));
                open = false;
                continue;
            }
            _ if trimmed.is_empty() || heading.is_some() || matches!(trimmed, "---" | "***" | "___") => {
                open = false;
                continue;
            }
            _ => unimage(trimmed.strip_prefix('>').map_or(trimmed, str::trim_start)),
        };
        match blocks.last_mut() {
            // (A list item's own lines go on it; a new item is a block.)
            Some(last) if open && !item => {
                last.push(' ');
                last.push_str(&line);
            }
            _ => blocks.push(line),
        }
        open = true;
    }
    let out = blocks.join("\n");
    slint::StyledText::from_markdown(&out).unwrap_or_else(|e| {
        log::debug!("a README isn't markdown enough to style: {e}");
        slint::StyledText::from_plain_text(&plain(markdown))
    })
}

/// Markdown's images, their alt text alone.
fn unimage(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(open) = rest.find("![") {
        let Some(close) = rest[open..].find("](").map(|c| open + c) else {
            break;
        };
        let Some(end) = rest[close..].find(')').map(|e| close + e) else {
            break;
        };
        out.push_str(&rest[..open]);
        out.push_str(&rest[open + 2..close]);
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    out
}

pub fn plain(markdown: &str) -> String {
    let mut out = String::new();
    for line in markdown.lines() {
        let line = line.trim_start_matches('#').trim_start();
        let line = line.replace("**", "").replace("__", "").replace('`', "");
        out.push_str(&unlink(&line));
        out.push('\n');
    }
    out.trim().to_string()
}

/// Markdown's links, their words alone (an image's alt text).
fn unlink(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(open) = rest.find('[') {
        let Some(close) = rest[open..].find("](").map(|c| open + c) else {
            break;
        };
        let Some(end) = rest[close..].find(')').map(|e| close + e) else {
            break;
        };
        out.push_str(rest[..open].trim_end_matches('!'));
        out.push_str(&rest[open + 1..close]);
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_readme_reads_as_plain_text() {
        assert_eq!(
            plain("# Title\n\nSee **the** [site](https://x).\n![logo](logo.png)"),
            "Title\n\nSee the site.\nlogo"
        );
    }
}
