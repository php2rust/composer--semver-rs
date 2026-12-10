//! Port of `Constraint/MatchNoneConstraint.php`: `[]`.
//!
//! Upstream: composer/semver src/Constraint/MatchNoneConstraint.php

use std::any::Any;
use std::fmt;

use super::{Bound, ConstraintInterface, Operator, pretty_or};

/// `MatchNoneConstraint`: matches no version.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MatchNoneConstraint {
    pretty_string: Option<String>,
}

impl MatchNoneConstraint {
    /// `new MatchNoneConstraint()`.
    pub const fn new() -> Self {
        Self {
            pretty_string: None,
        }
    }
}

impl ConstraintInterface for MatchNoneConstraint {
    fn matches(&self, _provider: &dyn ConstraintInterface) -> bool {
        false
    }

    fn compile(&self, _other_operator: Operator) -> String {
        "false".into()
    }

    fn get_upper_bound(&self) -> Bound {
        Bound::new("0.0.0.0-dev", false)
    }

    fn get_lower_bound(&self) -> Bound {
        Bound::new("0.0.0.0-dev", false)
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

impl fmt::Display for MatchNoneConstraint {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[]")
    }
}
