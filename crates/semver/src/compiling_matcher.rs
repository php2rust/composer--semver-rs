//! Port of `CompilingMatcher.php`: matches versions against a constraint
//! through the code its `compile()` returns, with caches.
//!
//! `eval()` is [`Compiled`]; it is always available, so upstream's
//! `disable_functions` check has no counterpart. Code that [`Compiled`]
//! cannot read (no `compile()` of this crate writes such code) falls back
//! to upstream's path for a disabled `eval()`: `matches()`.
//!
//! Upstream: composer/semver src/CompilingMatcher.php

use std::cell::RefCell;
use std::collections::HashMap;

use crate::compiled::Compiled;
use crate::constraint::{Constraint, ConstraintInterface, Operator};

thread_local! {
    /// `self::$compiledCheckerCache` (PHP's static, per thread here).
    static COMPILED_CHECKER_CACHE: RefCell<HashMap<(Operator, String), Option<Compiled>>> =
        RefCell::new(HashMap::new());
    /// `self::$resultCache`.
    static RESULT_CACHE: RefCell<HashMap<(Operator, String, String), bool>> =
        RefCell::new(HashMap::new());
}

/// `CompilingMatcher`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CompilingMatcher;

impl CompilingMatcher {
    /// `CompilingMatcher::clear()`: empties both caches.
    pub fn clear() {
        RESULT_CACHE.with(|cache| cache.borrow_mut().clear());
        COMPILED_CHECKER_CACHE.with(|cache| cache.borrow_mut().clear());
    }

    /// `CompilingMatcher::match($constraint, $operator, $version)`:
    /// whether `new Constraint($operator, $version)` matches the
    /// constraint.
    pub fn r#match(
        constraint: &dyn ConstraintInterface,
        operator: Operator,
        version: &str,
    ) -> bool {
        let constraint_string = constraint.to_string();
        let result_key = (operator, constraint_string.clone(), version.to_owned());

        if let Some(result) = RESULT_CACHE.with(|cache| cache.borrow().get(&result_key).copied()) {
            return result;
        }

        let checker_key = (operator, constraint_string);
        let checker =
            COMPILED_CHECKER_CACHE.with(|cache| cache.borrow().get(&checker_key).cloned());
        let checker = checker.unwrap_or_else(|| {
            let code = constraint.compile(operator);
            let compiled = Compiled::parse(&code).ok();
            COMPILED_CHECKER_CACHE.with(|cache| {
                cache.borrow_mut().insert(checker_key, compiled.clone());
            });
            compiled
        });

        let result = checker.map_or_else(
            || constraint.matches(&Constraint::with_operator(operator, version)),
            |checker| checker.call(version, version.starts_with("dev-")),
        );
        RESULT_CACHE.with(|cache| cache.borrow_mut().insert(result_key, result));
        result
    }
}
