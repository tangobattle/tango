//! What two builds compare to know whether they fit together.
//!
//! No format, protocol or simulation numbers itself in code: each is a
//! crate's own `Cargo.toml` version, read with
//! `env!("CARGO_PKG_VERSION")` and stored or sent as that string. Two
//! versions fit when their *line* (`major.minor`) is the same, so a
//! breaking change bumps the crate's minor (or major) version, and a
//! patch bump never costs anybody anything.

use std::cmp::Ordering;

/// A version's line, or `None` for something that isn't a version.
fn line(version: &str) -> Option<(u64, u64)> {
    let version = semver::Version::parse(version).ok()?;
    Some((version.major, version.minor))
}

/// Are these two versions of one line? Something that isn't a version
/// fits nothing, itself included.
pub fn compatible(a: &str, b: &str) -> bool {
    line(a).is_some_and(|a| line(b) == Some(a))
}

/// Which of two versions' lines is the older. Something that isn't a
/// version is older than everything that is.
pub fn cmp(a: &str, b: &str) -> Ordering {
    line(a).cmp(&line(b))
}

/// How a build simulates a game: the versions of the two crates that
/// decide it. The same inputs make the same match only where both fit.
#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SimVersion {
    /// The emulator backend's crate, which every game on it shares.
    pub backend: String,
    /// The game's own support crate.
    pub game: String,
}

impl SimVersion {
    pub fn new(backend: &str, game: &str) -> Self {
        Self {
            backend: backend.to_owned(),
            game: game.to_owned(),
        }
    }

    /// The versions behind the number recordings carried before they
    /// carried these: the backend's count of breaking changes in the high
    /// 16 bits and the game's in the low 16. Both counted from 0 where
    /// the crates count from 0.1, so a count of `n` is the line `0.(n+1)`.
    pub fn from_legacy(packed: u32) -> Self {
        let version = |count: u32| format!("0.{}.0", count + 1);
        Self {
            backend: version(packed >> 16),
            game: version(packed & 0xffff),
        }
    }

    pub fn compatible(&self, other: &Self) -> bool {
        compatible(&self.backend, &other.backend) && compatible(&self.game, &other.game)
    }

    /// Which of the two builds is behind: the backend decides, then the
    /// game.
    pub fn cmp_line(&self, other: &Self) -> Ordering {
        cmp(&self.backend, &other.backend).then_with(|| cmp(&self.game, &other.game))
    }
}

impl std::fmt::Display for SimVersion {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} on backend {}", self.game, self.backend)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_patch_release_fits_and_a_minor_one_does_not() {
        assert!(compatible("0.9.0", "0.9.12"));
        assert!(!compatible("0.9.0", "0.10.0"));
        assert!(!compatible("0.1.0", "1.1.0"));
        assert!(!compatible("", ""));
        assert_eq!(cmp("0.9.5", "0.10.0"), Ordering::Less);
        assert_eq!(cmp("0.9.5", "0.9.0"), Ordering::Equal);
        assert_eq!(cmp("nonsense", "0.0.0"), Ordering::Less);
    }

    #[test]
    fn legacy_numbers_split_into_their_halves() {
        assert_eq!(SimVersion::from_legacy(0), SimVersion::new("0.1.0", "0.1.0"));
        assert_eq!(SimVersion::from_legacy(5 << 16 | 9), SimVersion::new("0.6.0", "0.10.0"));
    }

    #[test]
    fn both_halves_have_to_fit() {
        let ours = SimVersion::new("0.6.0", "0.10.0");
        assert!(ours.compatible(&SimVersion::new("0.6.1", "0.10.3")));
        assert!(!ours.compatible(&SimVersion::new("0.7.0", "0.10.0")));
        assert!(!ours.compatible(&SimVersion::new("0.6.0", "0.11.0")));
        assert_eq!(ours.cmp_line(&SimVersion::new("0.7.0", "0.1.0")), Ordering::Less);
    }
}
