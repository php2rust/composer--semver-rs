//! Port of `Constraint/MatchAllConstraintTest.php`.
//!
//! Upstream: composer/semver tests/Constraint/MatchAllConstraintTest.php

use php2rs_composer_semver::constraint::{ConstraintInterface, MatchAllConstraint};

use crate::common::c;

#[test]
fn testMatches() {
    let version_provide = c("==", "1.1");
    let match_all_constraint = MatchAllConstraint::new();
    let result = match_all_constraint.matches(&version_provide);

    assert!(result);
}

#[test]
fn testGetPrettyString() {
    let mut match_all_constraint = MatchAllConstraint::new();
    let expected_string = "pretty-string";
    match_all_constraint.set_pretty_string(Some(expected_string.into()));
    let result = match_all_constraint.get_pretty_string();

    assert_eq!(expected_string, result);

    let expected_string = "*";
    match_all_constraint.set_pretty_string(None);
    let result = match_all_constraint.get_pretty_string();

    assert_eq!(expected_string, result);
}
