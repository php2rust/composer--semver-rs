//! `compile()` writes the code PHP writes (tests/data/compile.json,
//! `scripts/record.sh compile`): every constraint of `ConstraintTest`'s
//! matrix and some parsed constraint strings, with each operator.
//!
//! Upstream: none

use php2rs_composer_semver::VersionParser;
use php2rs_composer_semver::constraint::{Constraint, ConstraintInterface, Operator};
use serde_json::Value;

const OPERATORS: [Operator; 6] = [
    Operator::Eq,
    Operator::Lt,
    Operator::Le,
    Operator::Gt,
    Operator::Ge,
    Operator::Ne,
];

#[test]
fn compile_writes_the_code_php_writes() {
    let rows: Value =
        serde_json::from_str(include_str!("data/compile.json")).expect("compile.json");
    let rows = rows.as_array().expect("a list");
    assert!(rows.len() > 40);
    for row in rows {
        let key = row["constraint"].as_str().unwrap_or_default();
        let constraint: Box<dyn ConstraintInterface> = match key.split_once(' ') {
            Some((operator, version))
                if Operator::from_str_op(operator).is_some() && !version.contains(' ') =>
            {
                Box::new(Constraint::new(operator, version).expect("a valid operator"))
            }
            _ => VersionParser::new().parse_constraints(key).expect("parsed"),
        };
        assert_eq!(
            row["parsed"].as_str(),
            Some(constraint.to_string().as_str()),
            "{key}"
        );
        for (operator, expected) in OPERATORS
            .iter()
            .zip(row["compile"].as_array().expect("codes"))
        {
            assert_eq!(
                expected.as_str(),
                Some(constraint.compile(*operator).as_str()),
                "{key} {operator:?}"
            );
        }
    }
}
