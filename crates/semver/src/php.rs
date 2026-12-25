//! The PHP functions composer/semver calls whose behaviour the port must
//! keep: `preg_match()` (the groups as PHP fills `$matches`), `preg_split()`,
//! `preg_replace()`, `preg_quote()`, `var_export()` of a string and
//! `version_compare()`. Written from PHP's documentation; no PHP source is
//! used.
//!
//! `version_compare()` follows PHP's documented algorithm (canonical
//! form, special forms `dev < alpha = a < beta = b < RC = rc < # < pl =
//! p`), as symfony--symfony-rs's asset-mapper port of it does;
//! `tests/data/versions.json` holds its results recorded from PHP 8.4.27.
//!
//! Upstream: none

use std::cmp::Ordering;
use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use php2rs_compatibility_tools::regex::{self, Pcre};

/// The groups of a match as `preg_match($pattern, $subject, $matches)`
/// fills `$matches`: groups after the last one that took part are left
/// out, and a group before it that did not take part is `""`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Matches {
    groups: Vec<String>,
    names: Vec<(String, usize)>,
}

impl Matches {
    /// `isset($matches[$n])`.
    pub const fn isset(&self, n: usize) -> bool {
        n < self.groups.len()
    }

    /// `$matches[$n]`, `""` when it is not set (a PHP warning and null).
    pub fn get(&self, n: usize) -> &str {
        self.groups.get(n).map_or("", String::as_str)
    }

    /// `empty($matches[$n])`: not set, `""` or `"0"`.
    pub fn empty(&self, n: usize) -> bool {
        matches!(self.get(n), "" | "0")
    }

    /// `$matches['name']`.
    pub fn named(&self, name: &str) -> &str {
        self.names
            .iter()
            .find(|(n, _)| n == name)
            .map_or("", |&(_, i)| self.get(i))
    }

    /// `$matches[$n]` and `$matches[$n + 1]`...: the groups as a list.
    pub fn groups(&self) -> &[String] {
        &self.groups
    }
}

/// The compiled patterns, by their source: PHP's PCRE cache.
static PATTERNS: LazyLock<Mutex<HashMap<String, Pcre>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// `$pattern` compiled. The patterns are composer/semver's own; one that
/// the translation refuses is a bug in this port.
///
/// # Panics
///
/// When the pattern cannot be translated: none of composer/semver's
/// patterns hits this (the tests run every one).
fn pattern(pattern: &str) -> Pcre {
    let cached = PATTERNS
        .lock()
        .ok()
        .and_then(|cache| cache.get(pattern).cloned());
    if let Some(compiled) = cached {
        return compiled;
    }
    #[expect(
        clippy::panic,
        reason = "the patterns are composer/semver's own, all of them tested"
    )]
    let compiled =
        Pcre::new(pattern.as_bytes()).unwrap_or_else(|e| panic!("pattern {pattern}: {e}"));
    if let Ok(mut cache) = PATTERNS.lock() {
        cache.insert(pattern.to_owned(), compiled.clone());
    }
    compiled
}

/// `preg_match($pattern, $subject, $matches)`: the groups, or `None`
/// when it does not match (a matching error, which needs a subject far
/// past composer/semver's inputs, counts as no match, as PHP's `false`).
pub fn preg_match(regex: &str, subject: &str) -> Option<Matches> {
    let compiled = pattern(regex);
    let groups = compiled.captures_from(subject.as_bytes(), 0).ok()??;
    let last = groups.iter().rposition(Option::is_some).unwrap_or(0);
    let groups = groups[..=last]
        .iter()
        .map(|g| g.map_or_else(String::new, |(s, e)| subject[s..e].to_owned()))
        .collect();
    let names = compiled
        .group_names()
        .into_iter()
        .enumerate()
        .filter_map(|(i, name)| Some((String::from_utf8_lossy(name?).into_owned(), i)))
        .collect();
    Some(Matches { groups, names })
}

/// `preg_split($pattern, $subject)` (no limit, no flags). An empty
/// match does not split (none of composer/semver's split patterns can
/// match the empty string).
pub fn preg_split(regex: &str, subject: &str) -> Vec<String> {
    let compiled = pattern(regex);
    let mut out = Vec::new();
    let mut last = 0;
    let mut pos = 0;
    while pos <= subject.len() {
        let Ok(Some(groups)) = compiled.captures_from(subject.as_bytes(), pos) else {
            break;
        };
        let Some((start, end)) = groups[0] else {
            break;
        };
        if start == end {
            pos = start + 1;
            continue;
        }
        out.push(subject[last..start].to_owned());
        last = end;
        pos = end;
    }
    out.push(subject[last..].to_owned());
    out
}

/// `preg_replace($pattern, $replacement, $subject)` with a replacement
/// that has no references.
pub fn preg_replace(regex: &str, replacement: &str, subject: &str) -> String {
    let compiled = pattern(regex);
    compiled
        .replace(subject.as_bytes(), replacement.as_bytes())
        .map_or_else(
            |_| String::new(),
            |out| String::from_utf8_lossy(&out).into_owned(),
        )
}

/// `preg_quote($str)`.
pub fn preg_quote(s: &str) -> String {
    String::from_utf8_lossy(&regex::preg_quote(s.as_bytes(), None)).into_owned()
}

/// `var_export($string, true)`: single quotes, `\` and `'` escaped.
pub fn var_export(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('\'');
    for c in s.chars() {
        if c == '\\' || c == '\'' {
            out.push('\\');
        }
        out.push(c);
    }
    out.push('\'');
    out
}

/// `strtolower()`: ASCII letters only, as PHP 8.
pub fn strtolower(s: &str) -> String {
    s.to_ascii_lowercase()
}

/// `trim()`: `" \t\n\r\0\x0B"` from both ends.
pub fn trim(s: &str) -> &str {
    s.trim_matches([' ', '\t', '\n', '\r', '\0', '\x0B'])
}

/// `$s += $n` for a string of digits, with or without a sign: the sum as a
/// string, and whether it is below zero. A number outside of the int range
/// is a float, as in PHP (`99999999999999999999` + 1 is `1.0E+20`).
pub fn add_to_numeric_string(s: &str, n: i64) -> (String, bool) {
    let (sign, digits) = s.strip_prefix('-').map_or(("", s), |digits| ("-", digits));
    let end = digits
        .find(|c: char| !c.is_ascii_digit())
        .unwrap_or(digits.len());
    let number = format!("{sign}{}", if end == 0 { "0" } else { &digits[..end] });
    if let Some(sum) = number.parse::<i64>().ok().and_then(|i| i.checked_add(n)) {
        return (sum.to_string(), sum < 0);
    }
    #[expect(
        clippy::cast_precision_loss,
        reason = "PHP adds an int to a float in the same way"
    )]
    let sum = number.parse::<f64>().unwrap_or_default() + n as f64;
    if sum.is_infinite() {
        return (if sum < 0.0 { "-INF" } else { "INF" }.to_owned(), sum < 0.0);
    }
    // PHP writes 14 significant digits (the `precision` setting's default),
    // with an exponent for a float this large: 1.0E+20, 9.2233720368548E+18.
    let text = format!("{sum:.13e}");
    let (mantissa, exponent) = text.split_once('e').unwrap_or((&text, "0"));
    let mantissa = mantissa.trim_end_matches('0');
    let fraction = if mantissa.ends_with('.') { "0" } else { "" };
    (format!("{mantissa}{fraction}E+{exponent}"), sum < 0.0)
}

/// `version_compare($version1, $version2)`: -1, 0 or 1.
pub fn version_compare(version1: &[u8], version2: &[u8]) -> i32 {
    match (version1.is_empty(), version2.is_empty()) {
        (true, true) => return 0,
        (true, false) => return -1,
        (false, true) => return 1,
        (false, false) => {}
    }
    let v1 = canonical(version1);
    let v2 = canonical(version2);
    compare_canonical(&v1, &v2)
}

/// `version_compare($version1, $version2, $operator)` for `<`, `lt`,
/// `<=`, `le`, `>`, `gt`, `>=`, `ge`, `==`, `=`, `eq`, `!=`, `<>` and
/// `ne`; `None` for another operator (PHP's `ValueError`).
pub fn version_compare_op(version1: &[u8], version2: &[u8], operator: &str) -> Option<bool> {
    let c = version_compare(version1, version2);
    Some(match operator {
        "<" | "lt" => c == -1,
        "<=" | "le" => c != 1,
        ">" | "gt" => c == 1,
        ">=" | "ge" => c != -1,
        "==" | "=" | "eq" => c == 0,
        "!=" | "<>" | "ne" => c != 0,
        _ => return None,
    })
}

/// The canonical form: `-`, `_` and `+` become `.`, a `.` goes between
/// a digit and a non-digit, other non-alphanumeric characters become `.`,
/// and no two dots follow each other. A version that starts with `#` is
/// kept as it is.
fn canonical(version: &[u8]) -> Vec<u8> {
    if version.first() == Some(&b'#') {
        return version.to_vec();
    }
    let digit = |c: u8| c.is_ascii_digit() && c != b'.';
    let non_digit = |c: u8| !c.is_ascii_digit() && c != b'.';
    let mut out = Vec::with_capacity(version.len() * 2);
    let Some((&first, rest)) = version.split_first() else {
        return out;
    };
    out.push(first);
    let mut lp = first;
    for &c in rest {
        let last_is_dot = out.last() == Some(&b'.');
        if matches!(c, b'-' | b'_' | b'+') {
            if !last_is_dot {
                out.push(b'.');
            }
        } else if (non_digit(lp) && digit(c)) || (digit(lp) && non_digit(c)) {
            if !last_is_dot {
                out.push(b'.');
            }
            out.push(c);
        } else if !c.is_ascii_alphanumeric() {
            if !last_is_dot {
                out.push(b'.');
            }
        } else {
            out.push(c);
        }
        lp = c;
    }
    // PHP 8.4 drops a trailing dot (PHP 8.3 kept it: "1." < "1").
    if out.last() == Some(&b'.') {
        out.pop();
    }
    out
}

/// The order of a special form, by the longest name that starts it
/// (in PHP's list order); -6 for none.
fn special_form_order(form: &[u8]) -> i32 {
    const FORMS: [(&[u8], i32); 10] = [
        (b"dev", 0),
        (b"alpha", 1),
        (b"a", 1),
        (b"beta", 2),
        (b"b", 2),
        (b"RC", 3),
        (b"rc", 3),
        (b"#", 4),
        (b"pl", 5),
        (b"p", 5),
    ];
    FORMS
        .iter()
        .find(|(name, _)| form.starts_with(name))
        .map_or(-6, |(_, order)| *order)
}

fn compare_special(a: &[u8], b: &[u8]) -> i32 {
    match special_form_order(a).cmp(&special_form_order(b)) {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}

/// `strtol($s, NULL, 10)` of a part that starts with a digit.
fn strtol(part: &[u8]) -> i64 {
    part.iter()
        .take_while(|c| c.is_ascii_digit())
        .fold(0_i64, |n, &c| {
            n.saturating_mul(10).saturating_add(i64::from(c - b'0'))
        })
}

const NUMBER: &[u8] = b"#N#";

/// PHP's walk over the two canonical versions: part by part while both
/// have text left and each part so far was followed by a dot; then, if
/// the parts were equal, what follows the last part decides.
fn compare_canonical(v1: &[u8], v2: &[u8]) -> i32 {
    let (mut p1, mut p2) = (v1, v2);
    let (mut n1, mut n2) = (true, true);
    let mut compare = 0;
    while !p1.is_empty() && !p2.is_empty() && n1 && n2 {
        let (part1, rest1) = split_part(p1);
        let (part2, rest2) = split_part(p2);
        n1 = rest1.is_some();
        n2 = rest2.is_some();
        let d1 = part1.first().is_some_and(u8::is_ascii_digit);
        let d2 = part2.first().is_some_and(u8::is_ascii_digit);
        compare = match (d1, d2) {
            (true, true) => match strtol(part1).cmp(&strtol(part2)) {
                Ordering::Less => -1,
                Ordering::Equal => 0,
                Ordering::Greater => 1,
            },
            (false, false) => compare_special(part1, part2),
            (true, false) => compare_special(NUMBER, part2),
            (false, true) => compare_special(part1, NUMBER),
        };
        if compare != 0 {
            return compare;
        }
        if let Some(rest) = rest1 {
            p1 = rest;
        }
        if let Some(rest) = rest2 {
            p2 = rest;
        }
    }
    if n1 {
        if p1.first().is_some_and(u8::is_ascii_digit) {
            1
        } else {
            version_compare(p1, NUMBER)
        }
    } else if n2 {
        if p2.first().is_some_and(u8::is_ascii_digit) {
            -1
        } else {
            version_compare(NUMBER, p2)
        }
    } else {
        compare
    }
}

/// The text up to the first dot, and what follows the dot if there is
/// one.
fn split_part(s: &[u8]) -> (&[u8], Option<&[u8]>) {
    s.iter()
        .position(|&c| c == b'.')
        .map_or((s, None), |i| (&s[..i], Some(&s[i + 1..])))
}

#[cfg(test)]
mod tests {
    /// `version_compare()` with and without an operator, on every pair of
    /// the recorded versions (tests/data/versions.json).
    #[test]
    fn version_compare_matches_php() {
        let data = include_str!("../tests/data/versions.json");
        let rows: serde_json::Value = serde_json::from_str(data).unwrap_or_default();
        let rows = rows.as_array().cloned().unwrap_or_default();
        assert!(rows.len() > 1600);
        let mut wrong = Vec::new();
        for row in rows {
            let a = row["a"].as_str().unwrap_or_default();
            let b = row["b"].as_str().unwrap_or_default();
            let expected = row["compare"].as_i64().unwrap_or(2);
            if i64::from(super::version_compare(a.as_bytes(), b.as_bytes())) != expected {
                wrong.push(format!("{a:?} {b:?}: {expected}"));
            }
            for (operator, expected) in row["operators"].as_object().cloned().unwrap_or_default() {
                let got = super::version_compare_op(a.as_bytes(), b.as_bytes(), &operator);
                if got != expected.as_bool() {
                    wrong.push(format!("{a:?} {operator} {b:?}: {expected}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:#?}");
    }

    #[test]
    fn var_export_quotes() {
        assert_eq!(r"'a\'b\\c'", super::var_export(r"a'b\c"));
    }
}
