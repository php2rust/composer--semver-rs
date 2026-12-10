//! The constraints: `ConstraintInterface` and its implementations.
//!
//! Upstream: composer/semver src/Constraint/ConstraintInterface.php

mod bound;
#[expect(
    clippy::module_inception,
    reason = "Constraint/Constraint.php is upstream's file layout"
)]
mod constraint;
mod match_all_constraint;
mod match_none_constraint;
mod multi_constraint;

use std::any::Any;
use std::fmt;

pub use bound::Bound;
pub(crate) use bound::positive_infinity_version;
pub use constraint::{Constraint, Operator};
pub use match_all_constraint::MatchAllConstraint;
pub use match_none_constraint::MatchNoneConstraint;
pub use multi_constraint::MultiConstraint;

/// `ConstraintInterface`. `__toString()` is [`fmt::Display`].
///
/// A constraint is a value: `MultiConstraint` owns its constraints as
/// boxes, which [`ConstraintInterface::clone_box`] copies.
pub trait ConstraintInterface: fmt::Display + fmt::Debug + Send + Sync + Any {
    /// `matches($provider)`: whether the two constraints intersect.
    fn matches(&self, provider: &dyn ConstraintInterface) -> bool;

    /// `compile($otherOperator)`: PHP code for the body of
    /// `function($v, $b)`, `$v` a version, `$b` whether it is a branch,
    /// that says whether `new Constraint($otherOperator, $v)` matches this
    /// constraint. [`crate::Compiled`] evaluates it.
    fn compile(&self, other_operator: Operator) -> String;

    /// `getUpperBound()`.
    fn get_upper_bound(&self) -> Bound;

    /// `getLowerBound()`.
    fn get_lower_bound(&self) -> Bound;

    /// `getPrettyString()`: the string it was parsed from, else
    /// `__toString()`.
    fn get_pretty_string(&self) -> String;

    /// `setPrettyString($prettyString)`.
    fn set_pretty_string(&mut self, pretty_string: Option<String>);

    /// A copy of the constraint.
    fn clone_box(&self) -> Box<dyn ConstraintInterface>;

    /// For `instanceof`.
    fn as_any(&self) -> &dyn Any;
}

impl Clone for Box<dyn ConstraintInterface> {
    fn clone(&self) -> Self {
        self.clone_box()
    }
}

/// `$constraint instanceof T`.
pub fn instance_of<T: Any>(constraint: &dyn ConstraintInterface) -> Option<&T> {
    constraint.as_any().downcast_ref::<T>()
}

/// PHP's `if ($this->prettyString)`: set, and neither `""` nor `"0"`.
pub(crate) fn pretty_or(pretty: Option<&String>, to_string: impl FnOnce() -> String) -> String {
    match pretty {
        Some(p) if !matches!(p.as_str(), "" | "0") => p.clone(),
        _ => to_string(),
    }
}
