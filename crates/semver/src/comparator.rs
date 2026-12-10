//! Port of `Comparator.php`: compares two versions with an operator.
//!
//! Upstream: composer/semver src/Comparator.php

use crate::constraint::Constraint;
use crate::error::Result;

/// `Comparator`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Comparator;

impl Comparator {
    /// `Comparator::greaterThan($version1, $version2)`.
    pub fn greater_than(version1: &str, version2: &str) -> bool {
        Self::compare(version1, ">", version2).unwrap_or(false)
    }

    /// `Comparator::greaterThanOrEqualTo($version1, $version2)`.
    pub fn greater_than_or_equal_to(version1: &str, version2: &str) -> bool {
        Self::compare(version1, ">=", version2).unwrap_or(false)
    }

    /// `Comparator::lessThan($version1, $version2)`.
    pub fn less_than(version1: &str, version2: &str) -> bool {
        Self::compare(version1, "<", version2).unwrap_or(false)
    }

    /// `Comparator::lessThanOrEqualTo($version1, $version2)`.
    pub fn less_than_or_equal_to(version1: &str, version2: &str) -> bool {
        Self::compare(version1, "<=", version2).unwrap_or(false)
    }

    /// `Comparator::equalTo($version1, $version2)`.
    pub fn equal_to(version1: &str, version2: &str) -> bool {
        Self::compare(version1, "==", version2).unwrap_or(false)
    }

    /// `Comparator::notEqualTo($version1, $version2)`.
    pub fn not_equal_to(version1: &str, version2: &str) -> bool {
        Self::compare(version1, "!=", version2).unwrap_or(false)
    }

    /// `Comparator::compare($version1, $operator, $version2)`; an unknown
    /// operator is `\InvalidArgumentException`.
    pub fn compare(version1: &str, operator: &str, version2: &str) -> Result<bool> {
        let constraint = Constraint::new(operator, version2)?;

        Ok(constraint.match_specific(&Constraint::new("==", version1)?, true))
    }
}
