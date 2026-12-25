//! Port of `Constraint/ConstraintTest.php`.
//!
//! Upstream: composer/semver tests/Constraint/ConstraintTest.php

use std::any::{Any, type_name};
use std::fmt;
use std::sync::atomic::{AtomicUsize, Ordering};

use php2rs_composer_semver::Intervals;
use php2rs_composer_semver::constraint::{
    Bound, Constraint, ConstraintInterface, MatchAllConstraint, MultiConstraint, Operator,
};

use crate::common::{c, cases, match_compiled};

/// `setUpTestCase()`.
fn fixtures() -> (Constraint, Constraint) {
    (c("==", "1"), c("==", "dev-foo"))
}

fn compact_matches(require: &dyn ConstraintInterface, provide: &dyn ConstraintInterface) -> bool {
    Intervals::compact_constraint(require).matches(&*Intervals::compact_constraint(provide))
}

#[test]
fn testVersionCompareInvalidArgumentException() {
    let (constraint, _) = fixtures();
    let result = constraint.version_compare("1.1", "1.2", "!==", false);
    assert_eq!(
        Some("InvalidArgumentException"),
        result.err().map(|e| e.class())
    );
}

#[test]
fn testGetPrettyString() {
    let (mut constraint, _) = fixtures();
    let expected_string = "pretty-string";
    constraint.set_pretty_string(Some(expected_string.into()));
    let result = constraint.get_pretty_string();

    assert_eq!(expected_string, result);

    let expected_version = "== 1";
    constraint.set_pretty_string(None);
    let result = constraint.get_pretty_string();

    assert_eq!(expected_version, result);
}

#[test]
fn testVersionMatchSucceeds() {
    for case in cases("ConstraintTest::testVersionMatchSucceeds") {
        let (require_operator, require_version) = (case.str(0), case.str(1));
        let (provide_operator, provide_version) = (case.str(2), case.str(3));
        let version_require = c(require_operator, require_version);
        let version_provide = c(provide_operator, provide_version);
        let name =
            format!("{require_operator} {require_version} / {provide_operator} {provide_version}");

        assert!(version_require.matches(&version_provide), "{name}");
        assert!(
            match_compiled(&version_require, provide_operator, provide_version),
            "{name}"
        );
        assert!(
            Intervals::have_intersections(&version_require, &version_provide),
            "{name}"
        );
        assert!(
            compact_matches(&version_require, &version_provide),
            "{name}"
        );
        // the operation should be commutative
        assert!(version_provide.matches(&version_require), "{name}");
        assert!(
            match_compiled(&version_provide, require_operator, require_version),
            "{name}"
        );
        assert!(
            Intervals::have_intersections(&version_provide, &version_require),
            "{name}"
        );
        assert!(
            compact_matches(&version_provide, &version_require),
            "{name}"
        );
    }
}

#[test]
fn testVersionMatchFails() {
    for case in cases("ConstraintTest::testVersionMatchFails") {
        let (require_operator, require_version) = (case.str(0), case.str(1));
        let (provide_operator, provide_version) = (case.str(2), case.str(3));
        let version_require = c(require_operator, require_version);
        let version_provide = c(provide_operator, provide_version);
        let name =
            format!("{require_operator} {require_version} / {provide_operator} {provide_version}");

        assert!(!version_require.matches(&version_provide), "{name}");
        assert!(
            !match_compiled(&version_require, provide_operator, provide_version),
            "{name}"
        );
        assert!(
            !compact_matches(&version_require, &version_provide),
            "{name}"
        );
        // the operation should be commutative
        assert!(!version_provide.matches(&version_require), "{name}");
        assert!(
            !match_compiled(&version_provide, require_operator, require_version),
            "{name}"
        );
        assert!(
            !compact_matches(&version_provide, &version_require),
            "{name}"
        );

        // do not test intersections with >/</>=/<= for dev versions as these are not supported
        if require_version.starts_with("dev-")
            && require_operator != "=="
            && require_operator != "!="
        {
            continue;
        }
        if provide_version.starts_with("dev-")
            && provide_operator != "=="
            && provide_operator != "!="
        {
            continue;
        }
        assert!(
            !Intervals::have_intersections(&version_require, &version_provide),
            "{name}"
        );
        assert!(
            !Intervals::have_intersections(&version_provide, &version_require),
            "{name}"
        );
    }
}

/// A mock of `MultiConstraint` or `MatchAllConstraint` whose `matches()`
/// is expected once, with the constraint, and returns true.
#[derive(Debug)]
struct MatchesMock {
    class: &'static str,
    expected: String,
    calls: AtomicUsize,
}

impl fmt::Display for MatchesMock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.class)
    }
}

impl ConstraintInterface for MatchesMock {
    fn matches(&self, provider: &dyn ConstraintInterface) -> bool {
        assert_eq!(self.expected, provider.to_string());
        self.calls.fetch_add(1, Ordering::SeqCst);
        true
    }

    fn compile(&self, _other_operator: Operator) -> String {
        "true".into()
    }

    fn get_upper_bound(&self) -> Bound {
        Bound::positive_infinity()
    }

    fn get_lower_bound(&self) -> Bound {
        Bound::zero()
    }

    fn get_pretty_string(&self) -> String {
        self.to_string()
    }

    fn set_pretty_string(&mut self, _pretty_string: Option<String>) {}

    fn clone_box(&self) -> Box<dyn ConstraintInterface> {
        Box::new(MatchAllConstraint::new())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[test]
fn testInverseMatchingOtherConstraints() {
    let constraint = c(">", "1.0.0");
    let other_constraint_classes = [
        type_name::<MultiConstraint>(),
        type_name::<MatchAllConstraint>(),
    ];

    for other_constraint_class in other_constraint_classes {
        let other_constraint_mock = MatchesMock {
            class: other_constraint_class,
            expected: constraint.to_string(),
            calls: AtomicUsize::new(0),
        };
        assert!(constraint.matches(&other_constraint_mock));
        assert_eq!(1, other_constraint_mock.calls.load(Ordering::SeqCst));
    }
}

#[test]
fn testComparableBranches() {
    let (_, version_provide) = fixtures();
    let version_require = c(">", "0.12");

    assert!(!version_require.matches(&version_provide));
    assert!(!match_compiled(&version_require, "==", "dev-foo"));
    assert!(!Intervals::have_intersections(
        &version_require,
        &version_provide
    ));
    assert!(!compact_matches(&version_require, &version_provide));
    assert!(!version_require.match_specific(&version_provide, true));

    let version_require = c("<", "0.12");

    assert!(!version_require.matches(&version_provide));
    assert!(!match_compiled(&version_require, "==", "dev-foo"));
    assert!(!Intervals::have_intersections(
        &version_require,
        &version_provide
    ));
    assert!(!compact_matches(&version_require, &version_provide));
    assert!(version_require.match_specific(&version_provide, true));
}

#[test]
fn testInvalidOperators() {
    for case in cases("ConstraintTest::testInvalidOperators") {
        let result = Constraint::new(case.str(1), case.str(0));
        assert_eq!(
            Some(case.str(2)),
            result.err().map(|e| e.class()),
            "{}",
            case.name
        );
    }
}

#[test]
fn testBounds() {
    for case in cases("ConstraintTest::testBounds") {
        let constraint = c(case.str(0), case.str(1));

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
fn testCompile() {
    for case in cases("ConstraintTest::testCompile") {
        let (require_operator, require_version) = (case.str(0), case.str(1));
        let (provide_operator, provide_version) = (case.str(2), case.str(3));
        let require = c(require_operator, require_version);
        let provide = c(provide_operator, provide_version);
        let name =
            format!("{require_operator} {require_version} / {provide_operator} {provide_version}");

        // Asserts Compiled version returns the same result than standard
        let m = require.matches(&provide);
        assert_eq!(
            m,
            match_compiled(&require, provide_operator, provide_version),
            "{name}"
        );
        assert_eq!(m, compact_matches(&require, &provide), "{name}");
        assert_eq!(
            m,
            match_compiled(
                &*Intervals::compact_constraint(&require),
                provide_operator,
                provide_version
            ),
            "{name}"
        );

        // do not test >/</>=/<= for dev versions as these are not supported
        if require_version.starts_with("dev-")
            && require_operator != "=="
            && require_operator != "!="
        {
            continue;
        }
        if provide_version.starts_with("dev-")
            && provide_operator != "=="
            && provide_operator != "!="
        {
            continue;
        }
        assert_eq!(
            m,
            Intervals::have_intersections(&require, &provide),
            "{name}"
        );
    }
}
