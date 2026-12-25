//! Port of `SubsetsTest.php`.
//!
//! Upstream: composer/semver tests/SubsetsTest.php

use php2rs_composer_semver::constraint::{MatchAllConstraint, MatchNoneConstraint};
use php2rs_composer_semver::{Intervals, VersionParser};

use crate::common::cases;

#[test]
fn testIsSubsetOf() {
    for case in cases("SubsetsTest::testIsSubsetOf") {
        let version_parser = VersionParser::new();
        let (a_str, b_str) = (case.str(0), case.str(1));
        let a = version_parser.parse_constraints(a_str).expect("parsed");
        let b = version_parser.parse_constraints(b_str).expect("parsed");

        assert!(
            Intervals::is_subset_of(&*a, &*b),
            "{a_str} ({a}) should be seen as a subset of {b_str} ({b})"
        );
    }
}

#[test]
fn testIsNotSubsetOf() {
    for case in cases("SubsetsTest::testIsNotSubsetOf") {
        let version_parser = VersionParser::new();
        let (a_str, b_str) = (case.str(0), case.str(1));
        let a = version_parser.parse_constraints(a_str).expect("parsed");
        let b = version_parser.parse_constraints(b_str).expect("parsed");

        assert!(
            !Intervals::is_subset_of(&*a, &*b),
            "{a_str} ({a}) should not be seen as a subset of {b_str} ({b})"
        );
    }
}

#[test]
fn testMatchNoneIsNoSubsetNorSupersetExceptOfMatchAll() {
    let version_parser = VersionParser::new();
    let match_none = MatchNoneConstraint::new();

    let not_subsets = [
        "1.0.0",
        "^1.0",
        ">3",
        "<3",
        "dev-foo",
        "!= 1",
        "!= dev-foo",
        "<= dev-foo",
    ];
    for constraint in not_subsets {
        let c = version_parser
            .parse_constraints(constraint)
            .expect("parsed");
        assert!(
            !Intervals::is_subset_of(&*c, &match_none),
            "{constraint} ({c}) should not be seen as a subset of {match_none}"
        );
        assert!(
            !Intervals::is_subset_of(&match_none, &*c),
            "{match_none} should not be seen as a subset of {constraint} ({c})"
        );
    }

    let empty = MatchAllConstraint::new();
    assert!(
        !Intervals::is_subset_of(&empty, &match_none),
        "{empty} should not be seen as a subset of {match_none}"
    );
    assert!(
        Intervals::is_subset_of(&match_none, &empty),
        "{match_none} should be seen as a subset of {empty}"
    );
}
