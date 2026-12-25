//! Generated versions and constraints give what PHP gives
//! (tests/data/generated.json, `scripts/record.sh generated`): normalized
//! versions, error messages, string forms, compacted constraints, bounds,
//! and the relations of pairs of constraints.
//!
//! Upstream: none

#![allow(
    clippy::expect_used,
    reason = "a bad recording fails the test that reads it"
)]

use std::sync::LazyLock;

use php2rs_composer_semver::constraint::ConstraintInterface;
use php2rs_composer_semver::{Intervals, VersionParser};
use serde_json::{Value, json};

static DATA: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("data/generated.json")).expect("generated.json")
});

fn check(section: &str, actual: impl Fn(&[Value]) -> Value) {
    let rows = DATA[section].as_array().expect("a list");
    assert!(rows.len() >= 2000);
    let failures: Vec<String> = rows
        .iter()
        .filter_map(|row| {
            let actual = actual(row.as_array().expect("a row"));
            (actual != *row).then(|| format!("php:  {row}\nrust: {actual}"))
        })
        .collect();
    assert!(
        failures.is_empty(),
        "{} of {} differ:\n{}",
        failures.len(),
        rows.len(),
        failures[..failures.len().min(20)].join("\n")
    );
}

fn thrown(e: &php2rs_composer_semver::Error) -> String {
    format!("{}: {}", e.class(), e.message())
}

fn text(row: &[Value], i: usize) -> &str {
    row[i].as_str().expect("a string")
}

fn parse(input: &str) -> Box<dyn ConstraintInterface> {
    VersionParser::new()
        .parse_constraints(input)
        .unwrap_or_else(|e| panic!("{input}: {e}"))
}

#[test]
fn versions_match_php() {
    let parser = VersionParser::new();
    check("versions", |row| {
        let input = text(row, 0);
        let normalized = parser.normalize(input, None);
        json!([
            input,
            normalized.as_ref().ok(),
            normalized.as_ref().err().map(thrown),
            VersionParser::parse_stability(input),
            parser.normalize_branch(input),
        ])
    });
}

#[test]
fn constraints_match_php() {
    check("constraints", |row| {
        let input = text(row, 0);
        match VersionParser::new().parse_constraints(input) {
            Ok(constraint) => json!([
                input,
                constraint.to_string(),
                null,
                Intervals::compact_constraint(&*constraint).to_string(),
                constraint.get_lower_bound().to_string(),
                constraint.get_upper_bound().to_string(),
            ]),
            Err(e) => json!([input, null, thrown(&e)]),
        }
    });
}

#[test]
fn pairs_match_php() {
    check("pairs", |row| {
        let (a, b) = (text(row, 0), text(row, 1));
        let (x, y) = (parse(a), parse(b));
        json!([
            a,
            b,
            x.matches(&*y),
            Intervals::have_intersections(&*x, &*y),
            Intervals::is_subset_of(&*x, &*y),
        ])
    });
}
