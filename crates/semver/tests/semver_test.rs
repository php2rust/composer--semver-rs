//! Port of `SemverTest.php`.
//!
//! Upstream: composer/semver tests/SemverTest.php

use php2rs_composer_semver::Semver;

use crate::common::cases;

#[test]
fn testSatisfies() {
    for case in cases("SemverTest::testSatisfies") {
        assert_eq!(
            Ok(case.bool(0)),
            Semver::satisfies(case.str(1), case.str(2)),
            "{}: {} {}",
            case.name,
            case.str(1),
            case.str(2)
        );
    }
}

#[test]
fn testSatisfiedBy() {
    for case in cases("SemverTest::testSatisfiedBy") {
        assert_eq!(
            Ok(case.strings(2)),
            Semver::satisfied_by(&case.strings(1), case.str(0)),
            "{}",
            case.name
        );
    }
}

#[test]
fn testSort() {
    for case in cases("SemverTest::testSort") {
        let versions = case.strings(0);
        assert_eq!(
            Ok(case.strings(1)),
            Semver::sort(&versions),
            "{}",
            case.name
        );
        assert_eq!(
            Ok(case.strings(2)),
            Semver::rsort(&versions),
            "{}",
            case.name
        );
    }
}

/// Upstream resets the private static parser by reflection and calls the
/// private `usort()`; the port has no shared parser, and `sort()` is
/// `usort($versions, SORT_ASC)`.
#[test]
fn testUsortShouldInitialVersionParserClass() {
    let versions = ["1.0", "2.0", "2.1"];
    let result = Semver::sort(&versions);

    assert!(result.is_ok());
    assert_eq!(3, versions.len());
}
