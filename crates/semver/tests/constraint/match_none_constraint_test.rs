//! Port of `Constraint/MatchNoneConstraintTest.php`.
//!
//! Upstream: composer/semver tests/Constraint/MatchNoneConstraintTest.php

use php2rs_composer_semver::constraint::{ConstraintInterface, MatchNoneConstraint};

use crate::common::c;

#[test]
fn testMatches() {
    let match_none_constraint = MatchNoneConstraint::new();
    assert!(!match_none_constraint.matches(&c("==", "1.1")));
    assert!(!match_none_constraint.matches(&c("!=", "1.1")));
    assert!(!match_none_constraint.matches(&c("==", "dev-foo")));
    assert!(!match_none_constraint.matches(&c("!=", "dev-foo")));
}

#[test]
fn testGetPrettyString() {
    let mut match_none_constraint = MatchNoneConstraint::new();
    let expected_string = "pretty-string";
    match_none_constraint.set_pretty_string(Some(expected_string.into()));
    let result = match_none_constraint.get_pretty_string();

    assert_eq!(expected_string, result);

    let expected_string = "[]";
    match_none_constraint.set_pretty_string(None);
    let result = match_none_constraint.get_pretty_string();

    assert_eq!(expected_string, result);
}
