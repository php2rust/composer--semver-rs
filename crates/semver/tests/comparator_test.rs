//! Port of `ComparatorTest.php`.
//!
//! Upstream: composer/semver tests/ComparatorTest.php

use php2rs_composer_semver::Comparator;

use crate::common::cases;

fn check(test: &str, compare: fn(&str, &str) -> bool) {
    for case in cases(test) {
        assert_eq!(
            case.bool(2),
            compare(case.str(0), case.str(1)),
            "{test} {}: {} {}",
            case.name,
            case.str(0),
            case.str(1)
        );
    }
}

#[test]
fn testGreaterThan() {
    check("ComparatorTest::testGreaterThan", Comparator::greater_than);
}

#[test]
fn testGreaterThanOrEqualTo() {
    check(
        "ComparatorTest::testGreaterThanOrEqualTo",
        Comparator::greater_than_or_equal_to,
    );
}

#[test]
fn testLessThan() {
    check("ComparatorTest::testLessThan", Comparator::less_than);
}

#[test]
fn testLessThanOrEqualTo() {
    check(
        "ComparatorTest::testLessThanOrEqualTo",
        Comparator::less_than_or_equal_to,
    );
}

#[test]
fn testEqualTo() {
    check("ComparatorTest::testEqualTo", Comparator::equal_to);
}

#[test]
fn testNotEqualTo() {
    check("ComparatorTest::testNotEqualTo", Comparator::not_equal_to);
}

#[test]
fn testCompare() {
    for case in cases("ComparatorTest::testCompare") {
        assert_eq!(
            Ok(case.bool(3)),
            Comparator::compare(case.str(0), case.str(1), case.str(2)),
            "{}",
            case.name
        );
    }
}
