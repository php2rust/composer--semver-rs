//! Port of `Constraint/MatchAllConstraint.php`: `*`.
//!
//! Upstream: composer/semver src/Constraint/MatchAllConstraint.php

use std::any::Any;
use std::fmt;

use super::{Bound, ConstraintInterface, Operator, pretty_or};

/// `MatchAllConstraint`: matches every version.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MatchAllConstraint {
    pretty_string: Option<String>,
}

impl MatchAllConstraint {
    /// `new MatchAllConstraint()`.
    pub const fn new() -> Self {
        Self {
            pretty_string: None,
        }
    }
}

impl ConstraintInterface for MatchAllConstraint {
    fn matches(&self, _provider: &dyn ConstraintInterface) -> bool {
        true
    }

    fn compile(&self, _other_operator: Operator) -> String {
        "true".into()
    }

    fn get_upper_bound(&self) -> Bound {
        Bound::positive_infinity()
    }

    fn get_lower_bound(&self) -> Bound {
        Bound::zero()
    }

    fn get_pretty_string(&self) -> String {
        pretty_or(self.pretty_string.as_ref(), || self.to_string())
    }

    fn set_pretty_string(&mut self, pretty_string: Option<String>) {
        self.pretty_string = pretty_string;
    }

    fn clone_box(&self) -> Box<dyn ConstraintInterface> {
        Box::new(self.clone())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl fmt::Display for MatchAllConstraint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("*")
    }
}
