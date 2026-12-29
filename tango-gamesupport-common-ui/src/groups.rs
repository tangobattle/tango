//! A list's groups, by what it is sorted by: a heading over each, and the
//! rail beside the list, which jumps to them.

use crate::edit::Do;
use crate::folder::cards::lay_out;
use crate::{FolderGroup, FolderView};
use tango_ui::{Control, Key};
use tayne_battlenetwork::folder::{Group, MOST_GROUPS};

/// How tall a group's heading is.
pub const HEADING: f32 = 30.0;

/// A group as its heading and the rail have it, and what tells it from the
/// next.
pub fn said(group: Group) -> (i32, FolderGroup) {
    let shown = FolderGroup {
        title: group.title.into(),
        short: group.short.into(),
        ..Default::default()
    };
    (group.key, shown)
}

/// A group that is a word, which the rail has whole.
pub fn word(key: i32, word: String) -> (i32, FolderGroup) {
    said(Group {
        key,
        short: word.clone(),
        title: word,
    })
}

/// The groups of a list, and each one's first row. (A list all in one group,
/// or in more than can be told apart, has none.)
#[derive(Default)]
pub struct Groups {
    pub groups: Vec<FolderGroup>,
    pub starts: Vec<i32>,
    /// The page was told how to lay them out.
    told: bool,
}

impl Groups {
    /// The groups of a list whose rows are in `rows`' ones.
    pub fn set(&mut self, rows: impl IntoIterator<Item = (i32, FolderGroup)>) {
        self.groups.clear();
        self.starts.clear();
        let mut last = None;
        for (at, (key, group)) in rows.into_iter().enumerate() {
            if last != Some(key) {
                last = Some(key);
                self.groups.push(group);
                self.starts.push(at as i32);
            }
            if let Some(group) = self.groups.last_mut() {
                group.count += 1;
            }
        }
        if !(2..=MOST_GROUPS).contains(&self.groups.len()) {
            self.groups.clear();
            self.starts.clear();
        }
    }

    /// The page told how its lists are laid out, before the first is shown.
    pub fn connect(&mut self, view: &FolderView) {
        if !std::mem::replace(&mut self.told, true) {
            lay_out(view);
        }
    }

    /// Group `at` gone to, in `list`: its first row, its heading at the top.
    pub fn jump(&self, list: Control, at: usize) -> Vec<Do> {
        let start = self.starts.get(at);
        start
            .map(|&row| Do::FocusAtTop(Key::new(list, row), HEADING))
            .into_iter()
            .collect()
    }
}

/// A list's groups told to its view. (`$words`: the rail has a word for each.)
macro_rules! show_groups {
    ($ed:expr, $view:expr, $groups:expr, $words:expr) => {{
        let (view, groups) = (&$view, &mut $groups);
        groups.connect(&$ed.folder);
        let starts = match groups.starts.is_empty() {
            true => vec![0],
            false => groups.starts.clone(),
        };
        view.set_groups($crate::rows::list(groups.groups.clone()));
        if !slint::Model::iter(&view.get_starts()).eq(starts.iter().copied()) {
            view.set_starts($crate::rows::list(starts));
        }
        view.set_jump_words($words);
        view.set_headed(!groups.groups.is_empty());
    }};
}
pub(crate) use show_groups;

#[cfg(test)]
mod tests {
    use super::*;

    fn groups(rows: &[i32]) -> Groups {
        let mut groups = Groups::default();
        groups.set(rows.iter().map(|&key| word(key, key.to_string())));
        groups
    }

    #[test]
    fn each_group_begins_where_the_last_ends() {
        let groups = groups(&[4, 4, 7, 9, 9, 9]);
        assert_eq!(groups.starts, [0, 2, 3]);
        assert_eq!(groups.groups.iter().map(|g| g.count).collect::<Vec<_>>(), [2, 1, 3]);
    }

    #[test]
    fn a_list_all_in_one_group_has_none() {
        assert!(groups(&[4, 4]).groups.is_empty());
        assert!(groups(&[]).starts.is_empty());
        assert!(groups(&(0..=MOST_GROUPS as i32).collect::<Vec<_>>()).groups.is_empty());
    }
}
