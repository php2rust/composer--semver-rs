//! Port of `CompilingMatcherTest.php`.
//!
//! Upstream: composer/semver tests/CompilingMatcherTest.php

use std::any::Any;
use std::fmt;
use std::sync::atomic::{AtomicUsize, Ordering};

use php2rs_composer_semver::CompilingMatcher;
use php2rs_composer_semver::constraint::{Bound, Constraint, ConstraintInterface, Operator};

use crate::common::c;

#[test]
fn testMatch() {
    assert!(CompilingMatcher::r#match(
        &c(">=", "1"),
        Constraint::OP_EQ,
        "2"
    ));
}

#[test]
fn testCacheKey() {
    assert!(!CompilingMatcher::r#match(
        &c(">=", "2.11"),
        Constraint::OP_EQ,
        "1.0"
    ));
    assert!(CompilingMatcher::r#match(
        &c(">=", "2.1"),
        Constraint::OP_EQ,
        "11.0"
    ));
}

#[test]
fn testCacheSeparatesOperatorsConstraintsAndVersions() {
    CompilingMatcher::clear();
    let constraint = c(">=", "2");

    assert!(!CompilingMatcher::r#match(
        &constraint,
        Constraint::OP_EQ,
        "1"
    ));
    assert!(CompilingMatcher::r#match(
        &constraint,
        Constraint::OP_GT,
        "1"
    ));
    assert!(CompilingMatcher::r#match(
        &c("<", "2"),
        Constraint::OP_EQ,
        "1"
    ));
    assert!(CompilingMatcher::r#match(
        &constraint,
        Constraint::OP_EQ,
        "3"
    ));
    assert!(!CompilingMatcher::r#match(
        &constraint,
        Constraint::OP_EQ,
        "1"
    ));
    CompilingMatcher::clear();
}

/// The mock: a `Constraint('>=', '1')` whose `compile()` returns
/// `$v === "2"` and counts its calls.
#[derive(Debug)]
struct CompileMock {
    inner: Constraint,
    calls: AtomicUsize,
}

impl fmt::Display for CompileMock {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.inner.fmt(f)
    }
}

impl ConstraintInterface for CompileMock {
    fn matches(&self, provider: &dyn ConstraintInterface) -> bool {
        self.inner.matches(provider)
    }

    fn compile(&self, _other_operator: Operator) -> String {
        self.calls.fetch_add(1, Ordering::SeqCst);
        "$v === \"2\"".into()
    }

    fn get_upper_bound(&self) -> Bound {
        self.inner.get_upper_bound()
    }

    fn get_lower_bound(&self) -> Bound {
        self.inner.get_lower_bound()
    }

    fn get_pretty_string(&self) -> String {
        self.inner.get_pretty_string()
    }

    fn set_pretty_string(&mut self, pretty_string: Option<String>) {
        self.inner.set_pretty_string(pretty_string);
    }

    fn clone_box(&self) -> Box<dyn ConstraintInterface> {
        self.inner.clone_box()
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

#[test]
fn testReusesCompiledCheckerAndClearsBothCaches() {
    CompilingMatcher::clear();
    let constraint = CompileMock {
        inner: c(">=", "1"),
        calls: AtomicUsize::new(0),
    };

    assert!(!CompilingMatcher::r#match(
        &constraint,
        Constraint::OP_EQ,
        "1"
    ));
    assert!(!CompilingMatcher::r#match(
        &constraint,
        Constraint::OP_EQ,
        "1"
    ));
    assert!(CompilingMatcher::r#match(
        &constraint,
        Constraint::OP_EQ,
        "2"
    ));
    CompilingMatcher::clear();
    assert!(!CompilingMatcher::r#match(
        &constraint,
        Constraint::OP_EQ,
        "1"
    ));
    CompilingMatcher::clear();
    assert_eq!(2, constraint.calls.load(Ordering::SeqCst));
}
