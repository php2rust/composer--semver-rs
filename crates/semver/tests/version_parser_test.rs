//! Port of `VersionParserTest.php`.
//!
//! Upstream: composer/semver tests/VersionParserTest.php

use php2rs_composer_semver::constraint::{ConstraintInterface, MatchAllConstraint};
use php2rs_composer_semver::{VersionParser, manipulate_version_string};

use crate::common::{c, cases, multi};

#[test]
fn testParseNumericAliasPrefix() {
    for case in cases("VersionParserTest::testParseNumericAliasPrefix") {
        let parser = VersionParser::new();

        assert_eq!(
            case.args[1].as_str(),
            parser.parse_numeric_alias_prefix(case.str(0)).as_deref(),
            "{}",
            case.name
        );
    }
}

#[test]
fn testIsValid() {
    for case in cases("VersionParserTest::testIsValid") {
        let parser = VersionParser::new();

        assert_eq!(case.bool(1), parser.is_valid(case.str(0)), "{}", case.name);
    }
}

#[test]
fn testNormalizeSucceeds() {
    for case in cases("VersionParserTest::testNormalizeSucceeds") {
        let parser = VersionParser::new();

        assert_eq!(
            Ok(case.str(1).to_owned()),
            parser.normalize(case.str(0), None),
            "{}",
            case.name
        );
    }
}

#[test]
fn testNormalizeFails() {
    for case in cases("VersionParserTest::testNormalizeFails") {
        let parser = VersionParser::new();
        let result = parser.normalize(case.str(0), None);
        assert_eq!(
            Some("UnexpectedValueException"),
            result
                .as_ref()
                .err()
                .map(php2rs_composer_semver::Error::class),
            "{}: {result:?}",
            case.name
        );
    }
}

/// `preg_match('{^([^,\s#]+)(?:#[^ ]+)? +as +([^,\s]+)$}', $fullInput, $match)`.
fn split_alias(full_input: &str) -> (String, String) {
    let (source, alias) = full_input
        .split_once(" as ")
        .unwrap_or_else(|| panic!("{full_input} did not match the regex"));
    let source = source.trim_end_matches(' ');
    let source = source.split_once('#').map_or(source, |(s, _)| s);
    (source.to_owned(), alias.trim_start_matches(' ').to_owned())
}

#[test]
fn testNormalizeFailsAndReportsAliasIssue() {
    for case in cases("VersionParserTest::testNormalizeFailsAndReportsAliasIssue") {
        let full_input = case.str(0);
        let (source, alias) = split_alias(full_input);
        let parser = VersionParser::new();
        parser
            .normalize(&source, Some(full_input))
            .expect("the source is valid");
        if let Err(e) = parser.normalize(&alias, Some(full_input)) {
            assert_eq!("UnexpectedValueException", e.class());
            assert_eq!(
                format!(
                    "Invalid version string \"{alias}\" in \"{full_input}\", the alias must be an exact version"
                ),
                e.message(),
                "{}",
                case.name
            );
        }
    }
}

#[test]
fn testNormalizeFailsAndReportsAliaseeIssue() {
    for case in cases("VersionParserTest::testNormalizeFailsAndReportsAliaseeIssue") {
        let full_input = case.str(0);
        let (source, alias) = split_alias(full_input);
        let parser = VersionParser::new();
        if let Err(e) = parser.normalize(&source, Some(full_input)) {
            assert_eq!("UnexpectedValueException", e.class());
            assert_eq!(
                format!(
                    "Invalid version string \"{source}\" in \"{full_input}\", the alias source must be an exact version, if it is a branch name you should prefix it with dev-"
                ),
                e.message(),
                "{}",
                case.name
            );
        }
        parser
            .normalize(&alias, Some(full_input))
            .expect("the alias is valid");
    }
}

#[test]
fn testNormalizeBranch() {
    for case in cases("VersionParserTest::testNormalizeBranch") {
        let parser = VersionParser::new();

        assert_eq!(
            case.str(1),
            parser.normalize_branch(case.str(0)),
            "{}",
            case.name
        );
    }
}

fn parse(constraints: &str) -> Box<dyn ConstraintInterface> {
    VersionParser::new()
        .parse_constraints(constraints)
        .unwrap_or_else(|e| panic!("{constraints}: {e}"))
}

#[test]
fn testParseConstraintsIgnoresStabilityFlag() {
    assert_eq!(c("=", "1.0.0.0").to_string(), parse("1.0@dev").to_string());
    assert_eq!(
        c(">=", "1.0.0.0-beta").to_string(),
        parse(">=1.0@beta").to_string()
    );
    assert_eq!(
        c("=", "dev-load-varnish-only-when-used").to_string(),
        parse("dev-load-varnish-only-when-used as ^2.0@dev").to_string()
    );
    assert_eq!(
        c("=", "dev-load-varnish-only-when-used").to_string(),
        parse("dev-load-varnish-only-when-used@dev as ^2.0@dev").to_string()
    );
}

#[test]
fn testParseConstraintsIgnoresReferenceOnDevVersion() {
    assert_eq!(
        c("=", "1.0.9999999.9999999-dev").to_string(),
        parse("1.0.x-dev#abcd123").to_string()
    );
    assert_eq!(
        c("=", "1.0.9999999.9999999-dev").to_string(),
        parse("1.0.x-dev#trunk/@123").to_string()
    );
}

#[test]
fn testParseConstraintsFailsOnBadReference() {
    let parser = VersionParser::new();

    // the first call throws
    let result = parser
        .parse_constraints("1.0#abcd123")
        .map(|c| c.to_string());
    assert_eq!(
        Some("UnexpectedValueException"),
        result.err().map(|e| e.class())
    );
}

#[test]
fn testParseConstraintsNudgesRubyDevsTowardsThePathOfRighteousness() {
    let parser = VersionParser::new();
    let Err(error) = parser.parse_constraints("~>1.2") else {
        panic!("an exception");
    };
    assert_eq!("UnexpectedValueException", error.class());
    assert!(
        error
            .message()
            .contains("Invalid operator \"~>\", you probably meant to use the \"~\" operator")
    );
}

#[test]
fn testParseConstraintsSimple() {
    for case in cases("VersionParserTest::testParseConstraintsSimple") {
        assert_eq!(
            case.constraint(1).to_string(),
            parse(case.str(0)).to_string(),
            "{}",
            case.name
        );
    }
}

/// The ranges tests: `$min` and `$max` as one constraint, or `$max`
/// alone when `$min` is false.
fn check_range(test: &str) {
    for case in cases(test) {
        let expected: Box<dyn ConstraintInterface> = if case.args[1].is_object() {
            Box::new(multi(vec![case.constraint(1), case.constraint(2)], true))
        } else {
            case.constraint(2)
        };

        assert_eq!(
            expected.to_string(),
            parse(case.str(0)).to_string(),
            "{test} {}: {}",
            case.name,
            case.str(0)
        );
    }
}

#[test]
fn testParseConstraintsWildcard() {
    check_range("VersionParserTest::testParseConstraintsWildcard");
}

#[test]
fn testParseTildeWildcard() {
    check_range("VersionParserTest::testParseTildeWildcard");
}

#[test]
fn testParseCaretWildcard() {
    check_range("VersionParserTest::testParseCaretWildcard");
}

#[test]
fn testParseHyphen() {
    check_range("VersionParserTest::testParseHyphen");
}

#[test]
fn testParseConstraints() {
    for case in cases("VersionParserTest::testParseConstraints") {
        assert_eq!(case.str(1), parse(case.str(0)).to_string(), "{}", case.name);
    }
}

#[test]
fn testParseConstraintsMulti() {
    for case in cases("VersionParserTest::testParseConstraintsMulti") {
        let multi = multi(
            vec![Box::new(c(">", "2.0.0.0")), Box::new(c("<=", "3.0.0.0"))],
            true,
        );

        assert_eq!(
            multi.to_string(),
            parse(case.str(0)).to_string(),
            "{}",
            case.str(0)
        );
    }
}

#[test]
fn testParseConstraintsMultiWithStabilitySuffix() {
    let expected = multi(
        vec![
            Box::new(c(">=", "1.1.0.0-alpha4")),
            Box::new(c("<", "1.2.9999999.9999999-dev")),
        ],
        true,
    );
    assert_eq!(
        expected.to_string(),
        parse(">=1.1.0-alpha4,<1.2.x-dev").to_string()
    );

    let expected = multi(
        vec![
            Box::new(c(">=", "1.1.0.0-alpha4")),
            Box::new(c("<", "1.2.0.0-beta2")),
        ],
        true,
    );
    assert_eq!(
        expected.to_string(),
        parse(">=1.1.0-alpha4,<1.2-beta2").to_string()
    );
}

#[test]
fn testParseConstraintsMultiDisjunctiveHasPrioOverConjuctive() {
    for case in
        cases("VersionParserTest::testParseConstraintsMultiDisjunctiveHasPrioOverConjuctive")
    {
        let multi1 = multi(
            vec![Box::new(c(">", "2.0.0.0")), Box::new(c("<", "2.0.5.0-dev"))],
            true,
        );
        let multi2 = multi(vec![Box::new(multi1), Box::new(c(">", "2.0.6.0"))], false);

        assert_eq!(
            multi2.to_string(),
            parse(case.str(0)).to_string(),
            "{}",
            case.str(0)
        );
    }
}

#[test]
fn testParseConstraintsMultiWithStabilities() {
    let expected = multi(
        vec![
            Box::new(c(">", "2.0.0.0")),
            Box::new(c("<=", "3.0.0.0-dev")),
        ],
        true,
    );

    assert_eq!(
        expected.to_string(),
        parse(">2.0@stable,<=3.0@dev").to_string()
    );
}

#[test]
fn testParseConstraintsMultiWithStabilitiesWildcard() {
    let expected = multi(
        vec![
            Box::new(c(">", "2.0.0.0")),
            Box::new(MatchAllConstraint::new()),
        ],
        true,
    );

    assert_eq!(expected.to_string(), parse(">2.0@stable,@dev").to_string());
}

#[test]
fn testParseConstraintsMultiWithStabilitiesZero() {
    let expected = multi(
        vec![Box::new(c(">", "2.0.0.0")), Box::new(c("==", "0.0.0.0"))],
        false,
    );

    assert_eq!(
        expected.to_string(),
        parse(">2.0@stable || 0@dev").to_string()
    );
}

#[test]
fn testParseConstraintsFails() {
    for case in cases("VersionParserTest::testParseConstraintsFails") {
        let parser = VersionParser::new();
        let result = parser.parse_constraints(case.str(0));
        assert_eq!(
            Some("UnexpectedValueException"),
            result
                .as_ref()
                .err()
                .map(php2rs_composer_semver::Error::class),
            "{}: {:?}",
            case.name,
            result.map(|c| c.to_string())
        );
    }
}

#[test]
fn testParseStability() {
    for case in cases("VersionParserTest::testParseStability") {
        assert_eq!(
            case.str(0),
            VersionParser::parse_stability(case.str(1)),
            "{}: {}",
            case.name,
            case.str(1)
        );
    }
}

#[test]
fn testNormalizeStability() {
    let stability = "rc";
    let expected_value = "RC";
    let result = VersionParser::normalize_stability(stability);

    assert_eq!(Ok(expected_value), result);

    let stability = "BeTa";
    let expected_value = "beta";
    let result = VersionParser::normalize_stability(stability);

    assert_eq!(Ok(expected_value), result);
}

#[test]
fn testManipulateVersionStringWithReturnNull() {
    let position = 1;
    let increment = 2;
    let matches: Vec<String> = ["-1", "-3", "-2", "-5", "-9"].map(String::from).to_vec();
    let result = manipulate_version_string(&matches, position, increment, "0");

    assert_eq!(None, result);
}

#[test]
fn testComplexConjunctive() {
    let version = c("=", "1.0.1.0");

    let parsed = parse("~0.1 || ~1.0 !=1.0.1");

    assert!(
        !parsed.matches(&version),
        "\"~0.1 || ~1.0 !=1.0.1\" should not allow version \"1.0.1.0\""
    );
}
