//! Port of `VersionParser.php`: normalizes versions and branch names,
//! reads stabilities and parses constraint strings.
//!
//! Upstream: composer/semver src/VersionParser.php

use std::array;

use crate::constraint::{Constraint, ConstraintInterface, MatchAllConstraint, MultiConstraint};
use crate::error::{Error, Result};
use crate::php::{self, Matches, preg_match, preg_quote, preg_replace, preg_split};

/// Regex to match pre-release data (sort of).
///
/// Due to backwards compatibility:
///   - Instead of enforcing hyphen, an underscore, dot or nothing at all are also accepted.
///   - Only stabilities as recognized by Composer are allowed to precede a numerical identifier.
///   - Numerical-only pre-release identifiers are not supported, see tests.
///
/// ```text
///                         |--------------|
/// [major].[minor].[patch] -[pre-release] +[build-metadata]
/// ```
const MODIFIER_REGEX: &str =
    r"[._-]?(?:(stable|beta|b|RC|alpha|a|patch|pl|p)((?:[.-]?\d+)*+)?)?([.-]?dev)?";

const STABILITIES_REGEX: &str = "stable|RC|beta|alpha|dev";

/// `VersionParser`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct VersionParser;

/// A stability: `stable`, `RC`, `beta`, `alpha` or `dev`.
pub type Stability = &'static str;

impl VersionParser {
    /// `new VersionParser()`.
    pub const fn new() -> Self {
        Self
    }

    /// `VersionParser::parseStability($version)`: the stability of a
    /// version.
    pub fn parse_stability(version: &str) -> Stability {
        let version = preg_replace("{#.+$}", "", version);

        if version.starts_with("dev-") || version.ends_with("-dev") {
            return "dev";
        }

        let lower = php::strtolower(&version);
        let pattern = format!("{{{MODIFIER_REGEX}(?:\\+.*)?$}}i");
        let Some(m) = preg_match(&pattern, &lower) else {
            return "stable";
        };

        if !m.empty(3) {
            return "dev";
        }

        if !m.empty(1) {
            match m.get(1) {
                "beta" | "b" => return "beta",
                "alpha" | "a" => return "alpha",
                "rc" => return "RC",
                _ => {}
            }
        }

        "stable"
    }

    /// `VersionParser::normalizeStability($stability)`.
    pub fn normalize_stability(stability: &str) -> Result<Stability> {
        let stability = php::strtolower(stability);

        Ok(match stability.as_str() {
            "stable" => "stable",
            "rc" => "RC",
            "beta" => "beta",
            "alpha" => "alpha",
            "dev" => "dev",
            _ => {
                return Err(Error::InvalidArgument(format!(
                    "Invalid stability string \"{stability}\", expected one of stable, RC, beta, alpha or dev"
                )));
            }
        })
    }

    /// `isValid($version)`.
    pub fn is_valid(self, version: &str) -> bool {
        self.normalize(version, None).is_ok()
    }

    /// `normalize($version, $fullVersion)`: normalizes a version string
    /// to be able to perform comparisons on it. `full_version` is the
    /// complete version string, for the error message.
    pub fn normalize(self, version: &str, full_version: Option<&str>) -> Result<String> {
        let mut version = php::trim(version).to_owned();
        let orig_version = version.clone();
        let full_version = full_version.map_or_else(|| version.clone(), str::to_owned);

        // strip off aliasing
        if let Some(m) = preg_match(r"{^([^,\s]++) ++as ++([^,\s]++)$}", &version) {
            m.get(1).clone_into(&mut version);
        }

        // strip off stability flag
        if let Some(m) = preg_match(&format!("{{@(?:{STABILITIES_REGEX})$}}i"), &version) {
            version.truncate(version.len() - m.get(0).len());
        }

        // normalize master/trunk/default branches to dev-name for BC with 1.x as these used to be valid constraints
        if matches!(version.as_str(), "master" | "trunk" | "default") {
            version = format!("dev-{version}");
        }

        // if requirement is branch-like, use full name
        if version
            .get(..4)
            .is_some_and(|p| p.eq_ignore_ascii_case("dev-"))
        {
            return Ok(format!("dev-{}", &version[4..]));
        }

        // strip off build metadata
        if let Some(m) = preg_match(r"{^([^,\s+]++)\+[^\s]++$}", &version) {
            m.get(1).clone_into(&mut version);
        }

        let mut matched: Option<(Matches, usize)> = None;
        // match classical versioning
        if let Some(m) = preg_match(
            &format!(r"{{^v?(\d{{1,5}}+)(\.\d++)?(\.\d++)?(\.\d++)?{MODIFIER_REGEX}$}}i"),
            &version,
        ) {
            let part = |n: usize| {
                if m.empty(n) {
                    ".0".to_owned()
                } else {
                    m.get(n).to_owned()
                }
            };
            version = format!("{}{}{}{}", m.get(1), part(2), part(3), part(4));
            matched = Some((m, 5));
        // match date(time) based versioning
        } else if let Some(m) = preg_match(
            &format!(
                r"{{^v?(\d{{4}}(?:[.:-]?\d{{2}}){{1,6}}(?:[.:-]?\d{{1,3}}){{0,2}}){MODIFIER_REGEX}$}}i"
            ),
            &version,
        ) {
            version = preg_replace(r"{\D}", ".", m.get(1));
            matched = Some((m, 2));
        }

        // add version modifiers if a version was matched
        if let Some((m, index)) = matched {
            if !m.empty(index) {
                if m.get(index) == "stable" {
                    return Ok(version);
                }
                version.push('-');
                version.push_str(&expand_stability(m.get(index)));
                if m.isset(index + 1) && !m.get(index + 1).is_empty() {
                    version.push_str(m.get(index + 1).trim_start_matches(['.', '-']));
                }
            }

            if !m.empty(index + 2) {
                version.push_str("-dev");
            }

            return Ok(version);
        }

        // match dev branches
        if let Some(m) = preg_match(r"{(.*?)[.-]?dev$}i", &version) {
            let normalized = self.normalize_branch(m.get(1));
            // a branch ending with -dev is only valid if it is numeric
            // if it gets prefixed with dev- it means the branch name should
            // have had a dev- prefix already when passed to normalize
            if !normalized.contains("dev-") {
                return Ok(normalized);
            }
        }

        let mut extra_message = String::new();
        let quoted = preg_quote(&version);
        if preg_match(
            &format!("{{ +as +{quoted}(?:@(?:{STABILITIES_REGEX}))?$}}"),
            &full_version,
        )
        .is_some()
        {
            extra_message = format!(" in \"{full_version}\", the alias must be an exact version");
        } else if preg_match(
            &format!("{{^{quoted}(?:@(?:{STABILITIES_REGEX}))? +as +}}"),
            &full_version,
        )
        .is_some()
        {
            extra_message = format!(
                " in \"{full_version}\", the alias source must be an exact version, if it is a branch name you should prefix it with dev-"
            );
        }

        Err(Error::UnexpectedValue(format!(
            "Invalid version string \"{orig_version}\"{extra_message}"
        )))
    }

    /// `parseNumericAliasPrefix($branch)`: the numeric prefix of an alias
    /// (`2.1.` of `2.1.x-dev`), or `None` (PHP's `false`).
    #[expect(clippy::unused_self, reason = "an instance method upstream")]
    pub fn parse_numeric_alias_prefix(self, branch: &str) -> Option<String> {
        preg_match(r"{^(?P<version>(\d++\.)*\d++)(?:\.x)?-dev$}i", branch)
            .map(|m| format!("{}.", m.named("version")))
    }

    /// `normalizeBranch($name)`: normalizes a branch name to be able to
    /// perform comparisons on it.
    #[expect(clippy::unused_self, reason = "an instance method upstream")]
    pub fn normalize_branch(self, name: &str) -> String {
        let name = php::trim(name);

        if let Some(m) = preg_match(
            r"{^v?(\d++)(\.(?:\d++|[xX*]))?(\.(?:\d++|[xX*]))?(\.(?:\d++|[xX*]))?$}i",
            name,
        ) {
            let mut version = String::new();
            for i in 1..5 {
                if m.isset(i) {
                    version.push_str(&m.get(i).replace(['*', 'X'], "x"));
                } else {
                    version.push_str(".x");
                }
            }

            return format!("{}-dev", version.replace('x', "9999999"));
        }

        format!("dev-{name}")
    }

    /// `normalizeDefaultBranch($name)`: `dev-master`, `dev-default` and
    /// `dev-trunk` to `9999999-dev` (deprecated upstream).
    #[expect(clippy::unused_self, reason = "an instance method upstream")]
    pub fn normalize_default_branch(self, name: &str) -> String {
        if matches!(name, "dev-master" | "dev-default" | "dev-trunk") {
            return "9999999-dev".into();
        }

        name.to_owned()
    }

    /// `parseConstraints($constraints)`: parses a constraint string into
    /// `MultiConstraint` and/or `Constraint` objects.
    pub fn parse_constraints(self, constraints: &str) -> Result<Box<dyn ConstraintInterface>> {
        let pretty_constraint = constraints.to_owned();

        let or_constraints = preg_split(r"{\s*\|\|?\s*}", php::trim(constraints));
        let mut or_groups: Vec<Box<dyn ConstraintInterface>> = Vec::new();

        for or_constraint in &or_constraints {
            let and_constraints = preg_split(
                r"{(?<!^|as|[=>< ,]) *(?<!-)[, ](?!-) *(?!,|as|$)}",
                or_constraint,
            );
            let mut constraint_objects = Vec::new();
            for and_constraint in &and_constraints {
                constraint_objects.extend(self.parse_constraint(and_constraint)?);
            }

            let constraint: Box<dyn ConstraintInterface> = if constraint_objects.len() == 1 {
                constraint_objects.remove(0)
            } else {
                Box::new(MultiConstraint::new(constraint_objects, true)?)
            };

            or_groups.push(constraint);
        }

        let mut parsed_constraint = MultiConstraint::create(or_groups, false);

        parsed_constraint.set_pretty_string(Some(pretty_constraint));

        Ok(parsed_constraint)
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one upstream method, kept in one piece to follow it"
    )]
    fn parse_constraint(self, constraint: &str) -> Result<Vec<Box<dyn ConstraintInterface>>> {
        let mut constraint = constraint.to_owned();
        // strip off aliasing
        if let Some(m) = preg_match(r"{^([^,\s]++) ++as ++([^,\s]++)$}", &constraint) {
            m.get(1).clone_into(&mut constraint);
        }

        // strip @stability flags, and keep it for later use
        let mut stability_modifier = None;
        if let Some(m) = preg_match(
            &format!(r"{{^([^,\s]*?)@({STABILITIES_REGEX})$}}i"),
            &constraint,
        ) {
            constraint = if m.get(1).is_empty() {
                "*".to_owned()
            } else {
                m.get(1).to_owned()
            };
            if m.get(2) != "stable" {
                stability_modifier = Some(m.get(2).to_owned());
            }
        }

        // get rid of #refs as those are used by composer only
        if let Some(m) = preg_match(r"{^(dev-[^,\s@]+?|[^,\s@]+?\.x-dev)#.+$}i", &constraint) {
            m.get(1).clone_into(&mut constraint);
        }

        if let Some(m) = preg_match(r"{^(v)?[xX*](\.[xX*])*$}i", &constraint) {
            if !m.empty(1) || !m.empty(2) {
                return Ok(vec![Box::new(Constraint::new(">=", "0.0.0.0-dev")?)]);
            }

            return Ok(vec![Box::new(MatchAllConstraint::new())]);
        }

        let version_regex = format!(
            r"v?(\d++)(?:\.(\d++))?(?:\.(\d++))?(?:\.(\d++))?(?:{MODIFIER_REGEX}|\.([xX*][.-]?dev))(?:\+[^\s]+)?"
        );

        // Tilde Range
        //
        // Like wildcard constraints, unsuffixed tilde constraints say that they must be greater than the previous
        // version, to ensure that unstable instances of the current version are allowed. However, if a stability
        // suffix is added to the constraint, then a >= match on the current version is used instead.
        if let Some(m) = preg_match(&format!("{{^~>?{version_regex}$}}i"), &constraint) {
            if constraint.starts_with("~>") {
                return Err(Error::UnexpectedValue(format!(
                    "Could not parse version constraint {constraint}: Invalid operator \"~>\", you probably meant to use the \"~\" operator"
                )));
            }

            // Work out which position in the version we are operating at
            let mut position = if m.isset(4) && !m.get(4).is_empty() {
                4
            } else if m.isset(3) && !m.get(3).is_empty() {
                3
            } else if m.isset(2) && !m.get(2).is_empty() {
                2
            } else {
                1
            };

            // when matching 2.x-dev or 3.0.x-dev we have to shift the second or third number, despite no second/third number matching above
            if !m.empty(8) {
                position += 1;
            }

            // Calculate the stability suffix
            let stability_suffix = if m.empty(5) && m.empty(7) && m.empty(8) {
                "-dev"
            } else {
                ""
            };

            let low_version =
                self.normalize(&format!("{constraint}{stability_suffix}")[1..], None)?;
            let lower_bound = Constraint::new(">=", low_version)?;

            // For upper bound, we increment the position of one more significance,
            // but highPosition = 0 would be illegal
            let high_position = 1.max(position - 1);
            let high_version = format!(
                "{}-dev",
                manipulate_version_string(m.groups(), high_position, 1, "0").unwrap_or_default()
            );
            let upper_bound = Constraint::new("<", high_version)?;

            return Ok(vec![Box::new(lower_bound), Box::new(upper_bound)]);
        }

        // Caret Range
        //
        // Allows changes that do not modify the left-most non-zero digit in the [major, minor, patch] tuple.
        // In other words, this allows patch and minor updates for versions 1.0.0 and above, patch updates for
        // versions 0.X >=0.1.0, and no updates for versions 0.0.X
        if let Some(m) = preg_match(&format!("{{^\\^{version_regex}($)}}i"), &constraint) {
            // Work out which position in the version we are operating at
            let position = if m.get(1) != "0" || m.get(2).is_empty() {
                1
            } else if m.get(2) != "0" || m.get(3).is_empty() {
                2
            } else {
                3
            };

            // Calculate the stability suffix
            let stability_suffix = if m.empty(5) && m.empty(7) && m.empty(8) {
                "-dev"
            } else {
                ""
            };

            let low_version =
                self.normalize(&format!("{constraint}{stability_suffix}")[1..], None)?;
            let lower_bound = Constraint::new(">=", low_version)?;

            // For upper bound, we increment the position of one more significance,
            // but highPosition = 0 would be illegal
            let high_version = format!(
                "{}-dev",
                manipulate_version_string(m.groups(), position, 1, "0").unwrap_or_default()
            );
            let upper_bound = Constraint::new("<", high_version)?;

            return Ok(vec![Box::new(lower_bound), Box::new(upper_bound)]);
        }

        // X Range
        //
        // Any of X, x, or * may be used to "stand in" for one of the numeric values in the [major, minor, patch] tuple.
        // A partial version range is treated as an X-Range, so the special character is in fact optional.
        if let Some(m) = preg_match(
            r"{^v?(\d++)(?:\.(\d++))?(?:\.(\d++))?(?:\.[xX*])++$}",
            &constraint,
        ) {
            let position = if m.isset(3) && !m.get(3).is_empty() {
                3
            } else if m.isset(2) && !m.get(2).is_empty() {
                2
            } else {
                1
            };

            let low_version = format!(
                "{}-dev",
                manipulate_version_string(m.groups(), position, 0, "0").unwrap_or_default()
            );
            let high_version = format!(
                "{}-dev",
                manipulate_version_string(m.groups(), position, 1, "0").unwrap_or_default()
            );

            if low_version == "0.0.0.0-dev" {
                return Ok(vec![Box::new(Constraint::new("<", high_version)?)]);
            }

            return Ok(vec![
                Box::new(Constraint::new(">=", low_version)?),
                Box::new(Constraint::new("<", high_version)?),
            ]);
        }

        // Hyphen Range
        //
        // Specifies an inclusive set. If a partial version is provided as the first version in the inclusive range,
        // then the missing pieces are replaced with zeroes. If a partial version is provided as the second version in
        // the inclusive range, then all versions that start with the supplied parts of the tuple are accepted, but
        // nothing that would be greater than the provided tuple parts.
        if let Some(m) = preg_match(
            &format!("{{^(?P<from>{version_regex}) +- +(?P<to>{version_regex})($)}}i"),
            &constraint,
        ) {
            // Calculate the stability suffix
            let low_stability_suffix = if m.empty(6) && m.empty(8) && m.empty(9) {
                "-dev"
            } else {
                ""
            };

            let low_version = self.normalize(m.named("from"), None)?;
            let lower_bound =
                Constraint::new(">=", format!("{low_version}{low_stability_suffix}"))?;

            // `$empty`: empty(), except that "0" is not empty
            let is_empty = |n: usize| m.get(n).is_empty();

            let upper_bound =
                if (!is_empty(12) && !is_empty(13)) || !m.empty(15) || !m.empty(17) || !m.empty(18)
                {
                    let high_version = self.normalize(m.named("to"), None)?;
                    Constraint::new("<=", high_version)?
                } else {
                    let high_match = [
                        String::new(),
                        m.get(11).to_owned(),
                        m.get(12).to_owned(),
                        m.get(13).to_owned(),
                        m.get(14).to_owned(),
                    ];

                    // validate to version
                    self.normalize(m.named("to"), None)?;

                    let high_version = format!(
                        "{}-dev",
                        manipulate_version_string(
                            &high_match,
                            if is_empty(12) { 1 } else { 2 },
                            1,
                            "0"
                        )
                        .unwrap_or_default()
                    );
                    Constraint::new("<", high_version)?
                };

            return Ok(vec![Box::new(lower_bound), Box::new(upper_bound)]);
        }

        // Basic Comparators
        let mut error = None;
        if let Some(m) = preg_match(r"{^(<>|!=|>=?|<=?|==?)?\s*(.*)}", &constraint) {
            match self.basic_comparator(&m, stability_modifier.as_deref()) {
                Ok(constraint) => return Ok(vec![Box::new(constraint)]),
                Err(e) => error = Some(e),
            }
        }

        let mut message = format!("Could not parse version constraint {constraint}");
        if let Some(e) = error {
            message.push_str(": ");
            message.push_str(e.message());
        }

        Err(Error::UnexpectedValue(message))
    }

    /// The `try` block of the basic comparators.
    fn basic_comparator(self, m: &Matches, stability_modifier: Option<&str>) -> Result<Constraint> {
        let mut version = match self.normalize(m.get(2), None) {
            Ok(version) => version,
            Err(e) => {
                // recover from an invalid constraint like foobar-dev which should be dev-foobar
                // except if the constraint uses a known operator, in which case it must be a parse error
                let operand = m.get(2);
                if operand.ends_with("-dev")
                    && preg_match(r"{^[0-9a-zA-Z-./]+$}", operand).is_some()
                {
                    self.normalize(&format!("dev-{}", &operand[..operand.len() - 4]), None)?
                } else {
                    return Err(e);
                }
            }
        };

        let op = if m.get(1).is_empty() { "=" } else { m.get(1) };

        if let Some(modifier) = stability_modifier.filter(|s| !matches!(*s, "" | "0"))
            && op != "=="
            && op != "="
            && Self::parse_stability(&version) == "stable"
        {
            version.push('-');
            version.push_str(modifier);
        } else if (op == "<" || op == ">=")
            && preg_match(&format!("/-{MODIFIER_REGEX}$/i"), m.get(2)).is_none()
            && !m.get(2).starts_with("dev-")
        {
            version.push_str("-dev");
        }

        Constraint::new(op, version)
    }
}

/// `manipulateVersionString($matches, $position, $increment, $pad)`.
///
/// Increments, decrements or pads a version number; `None` (PHP's null)
/// on a carry overflow. Private upstream (its test calls it through
/// reflection).
pub fn manipulate_version_string(
    matches: &[String],
    position: usize,
    increment: i64,
    pad: &str,
) -> Option<String> {
    let mut parts: [String; 5] = array::from_fn(|i| matches.get(i).cloned().unwrap_or_default());
    let mut position = position;
    for i in (1..=4).rev() {
        if i > position {
            pad.clone_into(&mut parts[i]);
        } else if i == position && increment != 0 {
            // PHP's `+=`: the leading (signed) integer of the string
            let value = leading_int(&parts[i]).saturating_add(increment);
            parts[i] = value.to_string();
            // If $matches[$i] was 0, carry the decrement
            if value < 0 {
                pad.clone_into(&mut parts[i]);
                position -= 1;

                // Return null on a carry overflow
                if i == 1 {
                    return None;
                }
            }
        }
    }

    Some(format!(
        "{}.{}.{}.{}",
        parts[1], parts[2], parts[3], parts[4]
    ))
}

/// The integer at the start of a numeric string (`"-3"`, `"12"`), 0 for
/// none.
fn leading_int(s: &str) -> i64 {
    let (sign, digits) = s.strip_prefix('-').map_or((1, s), |rest| (-1, rest));
    let digits: String = digits.chars().take_while(char::is_ascii_digit).collect();
    digits.parse::<i64>().map_or(0, |n| sign * n)
}

/// `expandStability($stability)`: expand shorthand stability string to
/// long version.
fn expand_stability(stability: &str) -> String {
    let stability = php::strtolower(stability);

    match stability.as_str() {
        "a" => "alpha".into(),
        "b" => "beta".into(),
        "p" | "pl" => "patch".into(),
        "rc" => "RC".into(),
        _ => stability,
    }
}
