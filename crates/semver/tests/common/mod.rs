//! Shared by the tests: the recorded data providers
//! (`tests/data/providers.json`, `scripts/record.sh providers`), the
//! constraints they hold, and `matchCompiled()`.
//!
//! Upstream: none

#![allow(dead_code, reason = "each test file uses a part of the helpers")]
#![allow(
    clippy::expect_used,
    reason = "test helpers: a bad recording fails the test that reads it"
)]

use std::sync::LazyLock;

use php2rs_composer_semver::Compiled;
use php2rs_composer_semver::constraint::{
    Bound, Constraint, ConstraintInterface, MatchAllConstraint, MatchNoneConstraint,
    MultiConstraint, Operator,
};
use serde_json::Value;

static PROVIDERS: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../data/providers.json")).expect("providers.json")
});

/// One case of a data provider: its name and arguments.
pub struct Case {
    pub name: String,
    pub args: Vec<Value>,
}

impl Case {
    pub fn str(&self, i: usize) -> &str {
        self.args[i]
            .as_str()
            .unwrap_or_else(|| panic!("{}: argument {i} is not a string", self.name))
    }

    pub fn bool(&self, i: usize) -> bool {
        self.args[i]
            .as_bool()
            .unwrap_or_else(|| panic!("{}: argument {i} is not a bool", self.name))
    }

    pub fn strings(&self, i: usize) -> Vec<String> {
        self.args[i]
            .as_array()
            .unwrap_or_else(|| panic!("{}: argument {i} is not a list", self.name))
            .iter()
            .map(|v| v.as_str().unwrap_or_default().to_owned())
            .collect()
    }

    pub fn constraint(&self, i: usize) -> Box<dyn ConstraintInterface> {
        constraint(&self.args[i])
    }

    pub fn bound(&self, i: usize) -> Bound {
        bound(&self.args[i])
    }
}

/// The cases of `Class::testMethod`'s data provider, in PHPUnit's order.
pub fn cases(test: &str) -> Vec<Case> {
    PROVIDERS[test]
        .as_array()
        .unwrap_or_else(|| panic!("no provider recorded for {test}"))
        .iter()
        .map(|case| Case {
            name: case["name"].as_str().unwrap_or_default().to_owned(),
            args: case["args"].as_array().cloned().unwrap_or_default(),
        })
        .collect()
}

/// A recorded `Bound`.
pub fn bound(value: &Value) -> Bound {
    assert_eq!("Bound", value["class"], "{value}");
    Bound::new(
        value["version"].as_str().unwrap_or_default(),
        value["inclusive"].as_bool().unwrap_or_default(),
    )
}

/// A recorded constraint object.
pub fn constraint(value: &Value) -> Box<dyn ConstraintInterface> {
    match value["class"].as_str() {
        Some("Constraint") => Box::new(
            Constraint::new(
                value["operator"].as_str().unwrap_or_default(),
                value["version"].as_str().unwrap_or_default(),
            )
            .expect("a recorded constraint"),
        ),
        Some("MultiConstraint") => Box::new(
            MultiConstraint::new(
                constraints(&value["constraints"]),
                value["conjunctive"].as_bool().unwrap_or(true),
            )
            .expect("a recorded multi constraint"),
        ),
        Some("MatchAllConstraint") => Box::new(MatchAllConstraint::new()),
        Some("MatchNoneConstraint") => Box::new(MatchNoneConstraint::new()),
        _ => panic!("not a constraint: {value}"),
    }
}

/// A recorded list of constraint objects.
pub fn constraints(value: &Value) -> Vec<Box<dyn ConstraintInterface>> {
    value
        .as_array()
        .expect("a list of constraints")
        .iter()
        .map(constraint)
        .collect()
}

/// `new Constraint($operator, $version)` of a valid operator.
pub fn c(operator: &str, version: &str) -> Constraint {
    Constraint::new(operator, version).expect("a valid operator")
}

/// `new MultiConstraint($constraints, $conjunctive)`.
pub fn multi(constraints: Vec<Box<dyn ConstraintInterface>>, conjunctive: bool) -> MultiConstraint {
    MultiConstraint::new(constraints, conjunctive).expect("two or more constraints")
}

/// The tests' `matchCompiled()`: `eval()` of `compile()` with `$v` the
/// version and `$b` whether it is a branch.
pub fn match_compiled(constraint: &dyn ConstraintInterface, operator: &str, version: &str) -> bool {
    let operator = Operator::from_str_op(operator).expect("a known operator");
    let code = constraint.compile(operator);
    Compiled::parse(&code)
        .unwrap_or_else(|e| panic!("{code}: {e}"))
        .call(version, version.starts_with("dev-"))
}
