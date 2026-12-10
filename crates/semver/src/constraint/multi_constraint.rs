//! Port of `Constraint/MultiConstraint.php`: constraints joined with
//! AND (conjunctive) or OR (disjunctive).
//!
//! Upstream: composer/semver src/Constraint/MultiConstraint.php

use std::any::Any;
use std::fmt;
use std::sync::OnceLock;

use super::{Bound, ConstraintInterface, MatchAllConstraint, Operator, instance_of, pretty_or};
use crate::error::{Error, Result};
use crate::php;

/// `MultiConstraint`.
#[derive(Debug, Clone)]
pub struct MultiConstraint {
    constraints: Vec<Box<dyn ConstraintInterface>>,
    pretty_string: Option<String>,
    string: OnceLock<String>,
    conjunctive: bool,
    bounds: OnceLock<(Bound, Bound)>,
}

impl MultiConstraint {
    /// `new MultiConstraint($constraints, $conjunctive)`: at least two
    /// constraints.
    pub fn new(constraints: Vec<Box<dyn ConstraintInterface>>, conjunctive: bool) -> Result<Self> {
        if constraints.len() < 2 {
            return Err(Error::InvalidArgument(
                "Must provide at least two constraints for a MultiConstraint. Use \
                 the regular Constraint class for one constraint only or MatchAllConstraint for none. You may use \
                 MultiConstraint::create() which optimizes and handles those cases automatically."
                    .into(),
            ));
        }

        Ok(Self::from_parts(constraints, conjunctive))
    }

    fn from_parts(constraints: Vec<Box<dyn ConstraintInterface>>, conjunctive: bool) -> Self {
        Self {
            constraints,
            pretty_string: None,
            string: OnceLock::new(),
            conjunctive,
            bounds: OnceLock::new(),
        }
    }

    /// `new MultiConstraint(array($a, $b), true)`: the intersection of two
    /// constraints.
    pub fn create_pair(a: &dyn ConstraintInterface, b: &dyn ConstraintInterface) -> Self {
        Self::from_parts(vec![a.clone_box(), b.clone_box()], true)
    }

    /// `getConstraints()`.
    pub fn get_constraints(&self) -> &[Box<dyn ConstraintInterface>] {
        &self.constraints
    }

    /// `isConjunctive()`.
    pub const fn is_conjunctive(&self) -> bool {
        self.conjunctive
    }

    /// `isDisjunctive()`.
    pub const fn is_disjunctive(&self) -> bool {
        !self.conjunctive
    }

    /// `MultiConstraint::create($constraints, $conjunctive)`: a
    /// `MatchAllConstraint` for none, the constraint itself for one,
    /// contiguous OR groups merged.
    pub fn create(
        mut constraints: Vec<Box<dyn ConstraintInterface>>,
        conjunctive: bool,
    ) -> Box<dyn ConstraintInterface> {
        if constraints.is_empty() {
            return Box::new(MatchAllConstraint::new());
        }

        if constraints.len() == 1 {
            return constraints.remove(0);
        }

        let mut conjunctive = conjunctive;
        if let Some((optimized, optimized_conjunctive)) =
            Self::optimize_constraints(&constraints, conjunctive)
        {
            constraints = optimized;
            conjunctive = optimized_conjunctive;
            if constraints.len() == 1 {
                return constraints.remove(0);
            }
        }

        Box::new(Self::from_parts(constraints, conjunctive))
    }

    /// The two constraints of a conjunctive `[>= a < b]`, as strings.
    fn range_parts(constraint: &dyn ConstraintInterface) -> Option<(&Self, String, String)> {
        let multi = instance_of::<Self>(constraint)?;
        if !multi.conjunctive || multi.constraints.len() != 2 {
            return None;
        }
        Some((
            multi,
            multi.constraints[0].to_string(),
            multi.constraints[1].to_string(),
        ))
    }

    fn optimize_constraints(
        constraints: &[Box<dyn ConstraintInterface>],
        conjunctive: bool,
    ) -> Option<(Vec<Box<dyn ConstraintInterface>>, bool)> {
        // parse the two OR groups and if they are contiguous we collapse
        // them into one constraint
        // [>= 1 < 2] || [>= 2 < 3] || [>= 3 < 4] => [>= 1 < 4]
        if !conjunctive {
            let mut left = constraints[0].clone();
            let mut merged_constraints = Vec::new();
            let mut optimized = false;
            for right in &constraints[1..] {
                let merged = match (Self::range_parts(&*left), Self::range_parts(&**right)) {
                    (Some((left_multi, left0, left1)), Some((right_multi, right0, right1)))
                        if left0.as_bytes().get(..2) == Some(b">=")
                            && left1.as_bytes().first() == Some(&b'<')
                            && right0.as_bytes().get(..2) == Some(b">=")
                            && right1.as_bytes().first() == Some(&b'<')
                            && left1.get(2..).unwrap_or("") == right0.get(3..).unwrap_or("") =>
                    {
                        Some(Self::from_parts(
                            vec![
                                left_multi.constraints[0].clone(),
                                right_multi.constraints[1].clone(),
                            ],
                            true,
                        ))
                    }
                    _ => None,
                };
                if let Some(merged) = merged {
                    optimized = true;
                    left = Box::new(merged);
                } else {
                    merged_constraints.push(left);
                    left = right.clone();
                }
            }
            if optimized {
                merged_constraints.push(left);
                return Some((merged_constraints, false));
            }
        }

        // TODO: Here's the place to put more optimizations

        None
    }

    fn bounds(&self) -> &(Bound, Bound) {
        self.bounds.get_or_init(|| {
            let mut bounds: Option<(Bound, Bound)> = None;
            for constraint in &self.constraints {
                let Some((lower, upper)) = &mut bounds else {
                    bounds = Some((constraint.get_lower_bound(), constraint.get_upper_bound()));
                    continue;
                };

                let constraint_lower = constraint.get_lower_bound();
                if constraint_lower
                    .compare_to(lower, if self.is_conjunctive() { ">" } else { "<" })
                    .unwrap_or(false)
                {
                    *lower = constraint_lower;
                }

                let upper_bound = constraint.get_upper_bound();
                let cmp = php::version_compare(
                    upper_bound.get_version().as_bytes(),
                    upper.get_version().as_bytes(),
                );
                if cmp == 0 {
                    // same version: for upper bounds inclusive is higher (compareTo() assumes lower bounds)
                    if upper_bound.is_inclusive() == self.is_disjunctive() {
                        *upper = upper_bound;
                    }
                } else if cmp == (if self.is_conjunctive() { -1 } else { 1 }) {
                    *upper = upper_bound;
                }
            }
            // new MultiConstraint() refuses fewer than two constraints
            bounds.unwrap_or_else(|| (Bound::zero(), Bound::positive_infinity()))
        })
    }
}

impl ConstraintInterface for MultiConstraint {
    fn matches(&self, provider: &dyn ConstraintInterface) -> bool {
        if !self.conjunctive {
            return self.constraints.iter().any(|c| provider.matches(&**c));
        }

        // when matching a conjunctive and a disjunctive multi constraint we have to iterate over the disjunctive one
        // otherwise we'd return true if different parts of the disjunctive constraint match the conjunctive one
        // which would lead to incorrect results, e.g. [>1 and <2] would match [<1 or >2] although they do not intersect
        if instance_of::<Self>(provider).is_some_and(Self::is_disjunctive) {
            return provider.matches(self);
        }

        self.constraints.iter().all(|c| provider.matches(&**c))
    }

    fn compile(&self, other_operator: Operator) -> String {
        let mut parts = Vec::new();
        for constraint in &self.constraints {
            let code = constraint.compile(other_operator);
            if code == "true" {
                if !self.conjunctive {
                    return "true".into();
                }
            } else if code == "false" {
                if self.conjunctive {
                    return "false".into();
                }
            } else {
                parts.push(format!("({code})"));
            }
        }

        if parts.is_empty() {
            return if self.conjunctive { "true" } else { "false" }.into();
        }

        parts.join(if self.conjunctive { "&&" } else { "||" })
    }

    fn get_upper_bound(&self) -> Bound {
        self.bounds().1.clone()
    }

    fn get_lower_bound(&self) -> Bound {
        self.bounds().0.clone()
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

impl fmt::Display for MultiConstraint {
    /// `__toString()`: `[>= 1.0.0.0 < 2.0.0.0-dev]`, `[a || b]`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.string.get_or_init(|| {
            let constraints: Vec<String> =
                self.constraints.iter().map(ToString::to_string).collect();
            format!(
                "[{}]",
                constraints.join(if self.conjunctive { " " } else { " || " })
            )
        }))
    }
}
