//! Port of `IntervalsTest.php`.
//!
//! Upstream: composer/semver tests/IntervalsTest.php

use php2rs_composer_semver::constraint::{ConstraintInterface, MatchNoneConstraint};
use php2rs_composer_semver::{DevIntervals, Interval, IntervalSet, Intervals, VersionParser};
use serde_json::{Value, json};

use crate::common::{c, cases, constraint, multi};

const INTERVAL_ANY: &str = "*/dev*";
const INTERVAL_ANY_NODEV: &str = "*";
const INTERVAL_NONE: &str = "";
const COMPACT_NONE: &str = "";

#[expect(clippy::expect_used, reason = "the recorded constraints parse")]
fn parse_all(parser: VersionParser, parts: &[String]) -> Vec<Box<dyn ConstraintInterface>> {
    parts
        .iter()
        .map(|part| parser.parse_constraints(part).expect("parsed"))
        .collect()
}

#[test]
fn testWildcardDoesNotIntersectMatchNone() {
    let parser = VersionParser::new();
    let wildcard = parser.parse_constraints("*").expect("parsed");
    let compacted =
        Intervals::compact_constraint(&*parser.parse_constraints(">2,<1").expect("parsed"));

    let match_none: Box<dyn ConstraintInterface> = Box::new(MatchNoneConstraint::new());
    for none in [match_none, compacted] {
        assert!(!Intervals::have_intersections(&*wildcard, &*none));
        assert!(!Intervals::have_intersections(&*none, &*wildcard));
    }
}

#[test]
fn testCompactConstraint() {
    for case in cases("IntervalsTest::testCompactConstraint") {
        let parser = VersionParser::new();

        let parts = parse_all(parser, &case.strings(1));

        let expected: Box<dyn ConstraintInterface> = if case.str(0) == COMPACT_NONE {
            Box::new(MatchNoneConstraint::new())
        } else {
            parser.parse_constraints(case.str(0)).expect("parsed")
        };

        let new = Intervals::compact_constraint(&multi(parts, case.bool(2)));
        assert_eq!(expected.to_string(), new.to_string(), "{}", case.name);
    }
}

#[test]
fn testCompactConstraintKeepsMatchedSet() {
    for case in cases("IntervalsTest::testCompactConstraintKeepsMatchedSet") {
        let parser = VersionParser::new();

        let parts = parse_all(parser, &case.strings(0));
        let constraint = multi(parts, case.bool(1));

        let compacted = Intervals::compact_constraint(&constraint);
        let dev = c("==", "dev-foo");

        assert_eq!(
            constraint.matches(&dev),
            compacted.matches(&dev),
            "{}: {compacted}",
            case.name
        );
        assert!(
            Intervals::is_subset_of(&*compacted, &constraint),
            "{}: {compacted}",
            case.name
        );
        assert!(
            Intervals::is_subset_of(&constraint, &*compacted),
            "{}: {compacted}",
            case.name
        );
    }
}

/// `array('names' => ..., 'exclude' => ...)` as the recorder exports it.
fn branches_json(branches: &DevIntervals) -> Value {
    let sequential = branches
        .names
        .iter()
        .enumerate()
        .all(|(i, (key, _))| i == *key);
    let names = if sequential {
        Value::Array(branches.names.iter().map(|(_, name)| json!(name)).collect())
    } else {
        json!({"map": branches.names.iter().map(|(key, name)| json!({"key": key, "value": name})).collect::<Vec<_>>()})
    };
    json!({"map": [{"key": "names", "value": names}, {"key": "exclude", "value": branches.exclude}]})
}

/// `Intervals::get()`'s result with each `Interval` as `array('start' =>
/// ..., 'end' => ...)`, as the recorder exports it.
fn intervals_json(result: &IntervalSet) -> Value {
    let numeric: Vec<Value> = result
        .numeric
        .iter()
        .map(|interval| {
            json!({"map": [
                {"key": "start", "value": interval.get_start().to_string()},
                {"key": "end", "value": interval.get_end().to_string()},
            ]})
        })
        .collect();
    json!({"map": [
        {"key": "numeric", "value": numeric},
        {"key": "branches", "value": branches_json(&result.branches)},
    ]})
}

fn whole_line(branches: &DevIntervals) -> Value {
    intervals_json(&IntervalSet {
        numeric: vec![Interval::any()],
        branches: branches.clone(),
    })
}

#[test]
fn testGetIntervals() {
    for case in cases("IntervalsTest::testGetIntervals") {
        let constraint: Box<dyn ConstraintInterface> = match case.args[1].as_str() {
            Some(s) => VersionParser::new().parse_constraints(s).expect("parsed"),
            None => constraint(&case.args[1]),
        };

        let result = intervals_json(&Intervals::get(&*constraint));

        let expected = match case.args[0].as_str() {
            Some(INTERVAL_ANY) => whole_line(&Interval::any_dev()),
            Some(INTERVAL_ANY_NODEV) => whole_line(&Interval::no_dev()),
            Some(INTERVAL_NONE) => intervals_json(&IntervalSet {
                numeric: Vec::new(),
                branches: Interval::no_dev(),
            }),
            _ => case.args[0].clone(),
        };

        assert_eq!(expected, result, "{}", case.name);
    }
}
