//! Port of `Interval.php`: a numeric interval between two constraints.
//!
//! Upstream: composer/semver src/Interval.php

use crate::constraint::{Constraint, Operator, positive_infinity_version};

/// `Interval`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Interval {
    start: Constraint,
    end: Constraint,
}

/// The branch part of an interval set: `array('names' => ..., 'exclude'
/// => ...)`. The names keep PHP's array keys, which `array_diff()` and
/// `array_intersect()` preserve.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DevIntervals {
    /// `names`: (key, branch name).
    pub names: Vec<(usize, String)>,
    /// `exclude`: the names are excluded (else only they are included).
    pub exclude: bool,
}

impl Interval {
    /// `new Interval($start, $end)`.
    pub const fn new(start: Constraint, end: Constraint) -> Self {
        Self { start, end }
    }

    /// `getStart()`.
    pub const fn get_start(&self) -> &Constraint {
        &self.start
    }

    /// `getEnd()`.
    pub const fn get_end(&self) -> &Constraint {
        &self.end
    }

    /// `Interval::fromZero()`: `>= 0.0.0.0-dev`.
    pub fn from_zero() -> Constraint {
        Constraint::with_operator(Operator::Ge, "0.0.0.0-dev")
    }

    /// `Interval::untilPositiveInfinity()`: `< PHP_INT_MAX.0.0.0`.
    pub fn until_positive_infinity() -> Constraint {
        Constraint::with_operator(Operator::Lt, positive_infinity_version())
    }

    /// `Interval::any()`.
    pub fn any() -> Self {
        Self::new(Self::from_zero(), Self::until_positive_infinity())
    }

    /// `Interval::anyDev()`: any == exclude nothing.
    pub const fn any_dev() -> DevIntervals {
        DevIntervals {
            names: Vec::new(),
            exclude: true,
        }
    }

    /// `Interval::noDev()`: nothing == no names included.
    pub const fn no_dev() -> DevIntervals {
        DevIntervals {
            names: Vec::new(),
            exclude: false,
        }
    }
}
