//! Port of `Constraint/MultiConstraintTest.php`.
//!
//! Upstream: composer/semver tests/Constraint/MultiConstraintTest.php

use php2rs_composer_semver::constraint::{
    Bound, ConstraintInterface, MatchAllConstraint, MultiConstraint, instance_of,
};
use php2rs_composer_semver::{Intervals, VersionParser};

use crate::common::{c, cases, constraints, match_compiled, multi};

/// `setUpTestCase()`: `> 1.0` and `< 1.2`.
fn require() -> (Box<dyn ConstraintInterface>, Box<dyn ConstraintInterface>) {
    (Box::new(c(">", "1.0")), Box::new(c("<", "1.2")))
}

fn compact_matches(a: &dyn ConstraintInterface, b: &dyn ConstraintInterface) -> bool {
    Intervals::compact_constraint(a).matches(&*Intervals::compact_constraint(b))
}

#[test]
fn testIsConjunctive() {
    let (start, end) = require();
    let multi_constraint = multi(vec![start, end], true);
    assert!(multi_constraint.is_conjunctive());
    assert!(!multi_constraint.is_disjunctive());
}

#[test]
fn testIsDisjunctive() {
    let (start, end) = require();
    let multi_constraint = multi(vec![start, end], false);
    assert!(!multi_constraint.is_conjunctive());
    assert!(multi_constraint.is_disjunctive());
}

#[test]
fn testMultiVersionMatchSucceeds() {
    let version_provide = c("==", "1.1");
    let (start, end) = require();
    let multi_require = multi(vec![start, end], true);

    assert!(multi_require.matches(&version_provide));
    assert!(version_provide.matches(&multi_require));
    assert!(match_compiled(&multi_require, "==", "1.1"));
    assert!(Intervals::have_intersections(
        &multi_require,
        &version_provide
    ));
    assert!(compact_matches(&multi_require, &version_provide));
    assert!(compact_matches(&version_provide, &multi_require));
}

#[test]
fn testMultiVersionProvidedMatchSucceeds() {
    let (start, end) = require();
    let multi_require = multi(vec![start, end], true);
    let multi_provide = multi(
        vec![Box::new(c(">=", "1.1")), Box::new(c("<", "2.0"))],
        true,
    );

    assert!(multi_require.matches(&multi_provide));
    assert!(multi_provide.matches(&multi_require));
    assert!(Intervals::have_intersections(
        &multi_require,
        &multi_provide
    ));
    assert!(compact_matches(&multi_require, &multi_provide));
    assert!(compact_matches(&multi_provide, &multi_require));
}

#[test]
fn testMultiVersionMatchSucceedsInsideForeachLoop() {
    let (start, end) = require();
    let multi_require = multi(vec![start, end], false);
    let multi_provide = multi(
        vec![Box::new(c(">", "1.0")), Box::new(c("<", "1.2"))],
        false,
    );

    assert!(multi_require.matches(&multi_provide));
    assert!(multi_provide.matches(&multi_require));
    assert!(Intervals::have_intersections(
        &multi_require,
        &multi_provide
    ));
    assert!(compact_matches(&multi_require, &multi_provide));
    assert!(compact_matches(&multi_provide, &multi_require));
}

#[test]
fn testConjunctiveMatchesDisjunctiveFalse() {
    let (start, end) = require();
    let multi_require = multi(vec![start, end], true);
    let multi_provide = multi(
        vec![Box::new(c("<", "1.0")), Box::new(c(">", "2.0"))],
        false,
    );

    assert!(!multi_require.matches(&multi_provide));
    assert!(!multi_provide.matches(&multi_require));
    assert!(!Intervals::have_intersections(
        &multi_require,
        &multi_provide
    ));
    assert!(!compact_matches(&multi_require, &multi_provide));
    assert!(!compact_matches(&multi_provide, &multi_require));
}

#[test]
fn testMultiVersionMatchFails() {
    let version_provide = c("==", "1.2");
    let (start, end) = require();
    let multi_require = multi(vec![start, end], true);

    assert!(!multi_require.matches(&version_provide));
    assert!(!version_provide.matches(&multi_require));
    assert!(!match_compiled(&multi_require, "==", "1.2"));
    assert!(!Intervals::have_intersections(
        &multi_require,
        &version_provide
    ));
    assert!(!compact_matches(&multi_require, &version_provide));
    assert!(!compact_matches(&version_provide, &multi_require));
}

#[test]
fn testGetPrettyString() {
    let (start, end) = require();
    let mut multi_constraint = multi(vec![start, end], true);
    let expected_string = "pretty-string";
    multi_constraint.set_pretty_string(Some(expected_string.into()));
    let result = multi_constraint.get_pretty_string();

    assert_eq!(expected_string, result);

    let expected_string = "[> 1.0 < 1.2]";
    multi_constraint.set_pretty_string(None);
    let result = multi_constraint.get_pretty_string();

    assert_eq!(expected_string, result);
}

#[test]
fn testBounds() {
    for case in cases("MultiConstraintTest::testBounds") {
        let constraint = multi(constraints(&case.args[0]), case.bool(1));

        assert_eq!(
            case.bound(2),
            constraint.get_lower_bound(),
            "{}: Expected lower bound does not match",
            case.name
        );
        assert_eq!(
            case.bound(3),
            constraint.get_upper_bound(),
            "{}: Expected upper bound does not match",
            case.name
        );
    }
}

#[test]
fn testBoundsIntegrationWithVersionParser() {
    for case in cases("MultiConstraintTest::testBoundsIntegrationWithVersionParser") {
        let version_parser = VersionParser::new();
        let constraint = version_parser
            .parse_constraints(case.str(0))
            .expect("parsed");

        assert_eq!(
            case.bound(1),
            constraint.get_lower_bound(),
            "{}: Expected lower bound does not match",
            case.name
        );
        assert_eq!(
            case.bound(2),
            constraint.get_upper_bound(),
            "{}: Expected upper bound does not match",
            case.name
        );
    }
}

#[test]
fn testMultipleMultiConstraintsMerging() {
    let version_parser = VersionParser::new();
    let str_constraints = ["^7.0", "^7.2", "7.4.*", "7.2.* || 7.4.*"];
    let constraints = str_constraints
        .iter()
        .map(|s| version_parser.parse_constraints(s).expect("parsed"))
        .collect();

    let constraint = multi(constraints, true);

    assert_eq!(
        Bound::new("7.4.0.0-dev", true),
        constraint.get_lower_bound(),
        "Expected lower bound does not match"
    );
    assert_eq!(
        Bound::new("7.5.0.0-dev", false),
        constraint.get_upper_bound(),
        "Expected upper bound does not match"
    );
}

#[test]
fn testMultipleMultiConstraintsMergingWithGaps() {
    let version_parser = VersionParser::new();

    let constraint = multi(
        vec![
            version_parser
                .parse_constraints("^7.1.15 || ^7.2.3")
                .expect("parsed"),
            version_parser.parse_constraints("^7.2.2").expect("parsed"),
        ],
        true,
    );

    assert_eq!(
        Bound::new("7.2.2.0-dev", true),
        constraint.get_lower_bound(),
        "Expected lower bound does not match"
    );
    assert_eq!(
        Bound::new("8.0.0.0-dev", false),
        constraint.get_upper_bound(),
        "Expected upper bound does not match"
    );
}

#[test]
fn testCreatesMatchAllConstraintIfNoneGiven() {
    assert!(
        instance_of::<MatchAllConstraint>(&*MultiConstraint::create(Vec::new(), true)).is_some()
    );
}

#[test]
fn testMatchAllConstraintWithinConjunctiveMultiConstraint() {
    assert_eq!(
        "[>= 2.5.0.0-dev <= 3.0.0.0-dev *]",
        MultiConstraint::create(
            vec![
                Box::new(c(">=", "2.5.0.0-dev")),
                Box::new(c("<=", "3.0.0.0-dev")),
                Box::new(MatchAllConstraint::new()),
            ],
            true
        )
        .to_string()
    );
}

#[test]
fn testMatchAllConstraintWithinDisjunctiveMultiConstraint() {
    assert_eq!(
        "[>= 2.5.0.0-dev || *]",
        MultiConstraint::create(
            vec![
                Box::new(c(">=", "2.5.0.0-dev")),
                Box::new(MatchAllConstraint::new())
            ],
            false
        )
        .to_string()
    );
}

#[test]
fn testMultiConstraintOptimizations() {
    for case in cases("MultiConstraintTest::testMultiConstraintOptimizations") {
        // We're using the version parser here because that uses MultiConstraint::create() internally and
        // thus tests our optimizations. It's just easier to write complex multi constraint instances
        // using the string notation.
        let parser = VersionParser::new();
        assert_eq!(
            case.constraint(1).to_string(),
            parser
                .parse_constraints(case.str(0))
                .expect("parsed")
                .to_string(),
            "{}",
            case.name
        );
    }
}

#[test]
fn testMultiConstraintNotconjunctiveFillWithFalse() {
    let version_provide = c("==", "1.1");
    let multi_require = multi(
        vec![
            Box::new(c(">", "dev-foo")), // always false
            Box::new(c(">", "dev-bar")), // always false
        ],
        false,
    );

    assert!(!multi_require.matches(&version_provide));
    assert!(!version_provide.matches(&multi_require));
    assert!(!match_compiled(&multi_require, "==", "1.1"));
    assert!(!Intervals::have_intersections(
        &multi_require,
        &version_provide
    ));
}

#[test]
fn testMultiConstraintConjunctiveFillWithTrue() {
    let version_provide = c("!=", "1.1");
    let multi_require = multi(
        vec![
            Box::new(c("!=", "dev-foo")), // always true
            Box::new(c("!=", "dev-bar")), // always true
        ],
        true,
    );

    assert!(multi_require.matches(&version_provide));
    assert!(version_provide.matches(&multi_require));
    assert!(match_compiled(&multi_require, "!=", "1.1"));
    assert!(Intervals::have_intersections(
        &multi_require,
        &version_provide
    ));
}
