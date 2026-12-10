//! Port of `Semver.php`: `satisfies()`, `satisfiedBy()`, `sort()` and
//! `rsort()`.
//!
//! Upstream: composer/semver src/Semver.php

use crate::comparator::Comparator;
use crate::constraint::Constraint;
use crate::error::Result;
use crate::version_parser::VersionParser;

/// `Semver`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Semver;

impl Semver {
    /// `Semver::SORT_ASC`.
    pub const SORT_ASC: i64 = 1;
    /// `Semver::SORT_DESC`.
    pub const SORT_DESC: i64 = -1;

    /// `Semver::satisfies($version, $constraints)`: whether the version
    /// matches the constraints.
    pub fn satisfies(version: &str, constraints: &str) -> Result<bool> {
        let version_parser = VersionParser::new();
        let provider = Constraint::new("==", version_parser.normalize(version, None)?)?;
        let parsed_constraints = version_parser.parse_constraints(constraints)?;

        Ok(parsed_constraints.matches(&provider))
    }

    /// `Semver::satisfiedBy($versions, $constraints)`: the versions that
    /// satisfy the constraints.
    pub fn satisfied_by<S: AsRef<str>>(versions: &[S], constraints: &str) -> Result<Vec<String>> {
        let mut out = Vec::new();
        for version in versions {
            if Self::satisfies(version.as_ref(), constraints)? {
                out.push(version.as_ref().to_owned());
            }
        }
        Ok(out)
    }

    /// `Semver::sort($versions)`: ascending.
    pub fn sort<S: AsRef<str>>(versions: &[S]) -> Result<Vec<String>> {
        Self::usort(versions, Self::SORT_ASC)
    }

    /// `Semver::rsort($versions)`: descending.
    pub fn rsort<S: AsRef<str>>(versions: &[S]) -> Result<Vec<String>> {
        Self::usort(versions, Self::SORT_DESC)
    }

    fn usort<S: AsRef<str>>(versions: &[S], direction: i64) -> Result<Vec<String>> {
        let version_parser = VersionParser::new();

        // Normalize outside of usort() scope for minor performance increase.
        // Creates an array of arrays: [[normalized, key], ...]
        let mut normalized = Vec::with_capacity(versions.len());
        for (key, version) in versions.iter().enumerate() {
            let normalized_version = version_parser.normalize(version.as_ref(), None)?;
            let normalized_version = version_parser.normalize_default_branch(&normalized_version);
            normalized.push((normalized_version, key));
        }

        // usort() is stable since PHP 8.0, as sort_by() is.
        normalized.sort_by(|left, right| {
            let order = if left.0 == right.0 {
                0
            } else if Comparator::less_than(&left.0, &right.0) {
                -direction
            } else {
                direction
            };
            order.cmp(&0)
        });

        // Recreate input array, using the original indexes which are now in sorted order.
        Ok(normalized
            .into_iter()
            .map(|(_, key)| versions[key].as_ref().to_owned())
            .collect())
    }
}
