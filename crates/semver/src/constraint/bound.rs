//! Port of `Constraint/Bound.php`: one end of a constraint's range.
//!
//! Upstream: composer/semver src/Constraint/Bound.php

use std::fmt;

use crate::error::{Error, Result};
use crate::php;

/// `Bound`: a version and whether it is part of the range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Bound {
    version: String,
    is_inclusive: bool,
}

impl Bound {
    /// `new Bound($version, $isInclusive)`.
    pub fn new(version: impl Into<String>, is_inclusive: bool) -> Self {
        Self {
            version: version.into(),
            is_inclusive,
        }
    }

    /// `getVersion()`.
    pub fn get_version(&self) -> &str {
        &self.version
    }

    /// `isInclusive()`.
    pub const fn is_inclusive(&self) -> bool {
        self.is_inclusive
    }

    /// `isZero()`.
    pub fn is_zero(&self) -> bool {
        self.get_version() == "0.0.0.0-dev" && self.is_inclusive()
    }

    /// `isPositiveInfinity()`.
    pub fn is_positive_infinity(&self) -> bool {
        self.get_version() == positive_infinity_version() && !self.is_inclusive()
    }

    /// `compareTo($other, $operator)`: whether this bound is higher
    /// (`>`) or lower (`<`) than `other`, as lower bounds.
    pub fn compare_to(&self, other: &Self, operator: &str) -> Result<bool> {
        if !matches!(operator, "<" | ">") {
            return Err(Error::InvalidArgument(
                "Does not support any other operator other than > or <.".into(),
            ));
        }

        // If they are the same it doesn't matter
        if self == other {
            return Ok(false);
        }

        let compare_result = php::version_compare(
            self.get_version().as_bytes(),
            other.get_version().as_bytes(),
        );

        // Not the same version means we don't need to check if the bounds are inclusive or not
        if compare_result != 0 {
            return Ok((if operator == ">" { 1 } else { -1 }) == compare_result);
        }

        // Question we're answering here is "am I higher than $other?"
        Ok(if operator == ">" {
            other.is_inclusive()
        } else {
            !other.is_inclusive()
        })
    }

    /// `Bound::zero()`: `0.0.0.0-dev`, inclusive.
    pub fn zero() -> Self {
        Self::new("0.0.0.0-dev", true)
    }

    /// `Bound::positiveInfinity()`: `PHP_INT_MAX.0.0.0`, exclusive.
    pub fn positive_infinity() -> Self {
        Self::new(positive_infinity_version(), false)
    }
}

/// `PHP_INT_MAX.'.0.0.0'`.
pub fn positive_infinity_version() -> String {
    format!("{}.0.0.0", i64::MAX)
}

impl fmt::Display for Bound {
    /// `__toString()`: `1.0.0.0 [inclusive]`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{} [{}]",
            self.get_version(),
            if self.is_inclusive() {
                "inclusive"
            } else {
                "exclusive"
            }
        )
    }
}
