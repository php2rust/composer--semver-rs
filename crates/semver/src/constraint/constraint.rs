//! Port of `Constraint/Constraint.php`: one operator and one version.
//!
//! Upstream: composer/semver src/Constraint/Constraint.php

use std::any::Any;
use std::fmt;
use std::sync::OnceLock;

use super::{Bound, ConstraintInterface, instance_of, pretty_or};
use crate::error::{Error, Result};
use crate::php;

/// The operators: `Constraint::OP_EQ` ... `Constraint::OP_NE`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Operator {
    /// `OP_EQ` (0): `==`, `=`.
    Eq,
    /// `OP_LT` (1): `<`.
    Lt,
    /// `OP_LE` (2): `<=`.
    Le,
    /// `OP_GT` (3): `>`.
    Gt,
    /// `OP_GE` (4): `>=`.
    Ge,
    /// `OP_NE` (5): `!=`, `<>`.
    Ne,
}

impl Operator {
    /// `self::$transOpStr[$operator]`.
    pub fn from_str_op(operator: &str) -> Option<Self> {
        Some(match operator {
            "=" | "==" => Self::Eq,
            "<" => Self::Lt,
            "<=" => Self::Le,
            ">" => Self::Gt,
            ">=" => Self::Ge,
            "<>" | "!=" => Self::Ne,
            _ => return None,
        })
    }

    /// `self::$transOpInt[$operator]`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Eq => "==",
            Self::Lt => "<",
            Self::Le => "<=",
            Self::Gt => ">",
            Self::Ge => ">=",
            Self::Ne => "!=",
        }
    }

    /// The integer value of the `OP_*` constant.
    pub const fn value(self) -> i64 {
        match self {
            Self::Eq => 0,
            Self::Lt => 1,
            Self::Le => 2,
            Self::Gt => 3,
            Self::Ge => 4,
            Self::Ne => 5,
        }
    }
}

/// `Constraint`.
#[derive(Debug, Clone)]
pub struct Constraint {
    operator: Operator,
    version: String,
    pretty_string: Option<String>,
    bounds: OnceLock<(Bound, Bound)>,
}

impl PartialEq for Constraint {
    fn eq(&self, other: &Self) -> bool {
        self.operator == other.operator
            && self.version == other.version
            && self.pretty_string == other.pretty_string
    }
}

impl Eq for Constraint {}

/// `self::getSupportedOperators()` joined for the error message.
const SUPPORTED_OPERATORS: [&str; 8] = ["=", "==", "<", "<=", ">", ">=", "<>", "!="];

fn invalid_operator(operator: &str) -> Error {
    Error::InvalidArgument(format!(
        "Invalid operator \"{operator}\" given, expected one of: {}",
        SUPPORTED_OPERATORS.join(", ")
    ))
}

impl Constraint {
    /// `Constraint::OP_EQ`.
    pub const OP_EQ: Operator = Operator::Eq;
    /// `Constraint::OP_LT`.
    pub const OP_LT: Operator = Operator::Lt;
    /// `Constraint::OP_LE`.
    pub const OP_LE: Operator = Operator::Le;
    /// `Constraint::OP_GT`.
    pub const OP_GT: Operator = Operator::Gt;
    /// `Constraint::OP_GE`.
    pub const OP_GE: Operator = Operator::Ge;
    /// `Constraint::OP_NE`.
    pub const OP_NE: Operator = Operator::Ne;

    /// `new Constraint($operator, $version)`.
    pub fn new(operator: &str, version: impl Into<String>) -> Result<Self> {
        let operator = Operator::from_str_op(operator).ok_or_else(|| invalid_operator(operator))?;
        Ok(Self::with_operator(operator, version))
    }

    /// `new Constraint($operator, $version)` with an operator constant.
    pub fn with_operator(operator: Operator, version: impl Into<String>) -> Self {
        Self {
            operator,
            version: version.into(),
            pretty_string: None,
            bounds: OnceLock::new(),
        }
    }

    /// `getVersion()`.
    pub fn get_version(&self) -> &str {
        &self.version
    }

    /// `getOperator()`: `==`, `<`, `<=`, `>`, `>=` or `!=`.
    pub const fn get_operator(&self) -> &'static str {
        self.operator.as_str()
    }

    /// The operator constant.
    pub const fn operator(&self) -> Operator {
        self.operator
    }

    /// `Constraint::getSupportedOperators()`.
    pub fn get_supported_operators() -> Vec<&'static str> {
        SUPPORTED_OPERATORS.to_vec()
    }

    /// `Constraint::getOperatorConstant($operator)`.
    pub fn get_operator_constant(operator: &str) -> Option<Operator> {
        Operator::from_str_op(operator)
    }

    /// `versionCompare($a, $b, $operator, $compareBranches)`.
    #[expect(clippy::unused_self, reason = "an instance method upstream")]
    pub fn version_compare(
        &self,
        a: &str,
        b: &str,
        operator: &str,
        compare_branches: bool,
    ) -> Result<bool> {
        if Operator::from_str_op(operator).is_none() {
            return Err(invalid_operator(operator));
        }
        Ok(version_compare(a, b, operator, compare_branches))
    }

    /// `matchSpecific($provider, $compareBranches)`.
    pub fn match_specific(&self, provider: &Self, compare_branches: bool) -> bool {
        let no_equal_op = self.operator.as_str().replace('=', "");
        let provider_no_equal_op = provider.operator.as_str().replace('=', "");

        let is_equal_op = self.operator == Operator::Eq;
        let is_non_equal_op = self.operator == Operator::Ne;
        let is_provider_equal_op = provider.operator == Operator::Eq;
        let is_provider_non_equal_op = provider.operator == Operator::Ne;

        // '!=' operator is match when other operator is not '==' operator or version is not match
        // these kinds of comparisons always have a solution
        if is_non_equal_op || is_provider_non_equal_op {
            if is_non_equal_op
                && !is_provider_non_equal_op
                && !is_provider_equal_op
                && provider.version.starts_with("dev-")
            {
                return false;
            }

            if is_provider_non_equal_op
                && !is_non_equal_op
                && !is_equal_op
                && self.version.starts_with("dev-")
            {
                return false;
            }

            if !is_equal_op && !is_provider_equal_op {
                return true;
            }
            return version_compare(&provider.version, &self.version, "!=", compare_branches);
        }

        // an example for the condition is <= 2.0 & < 1.0
        // these kinds of comparisons always have a solution
        if self.operator != Operator::Eq && no_equal_op == provider_no_equal_op {
            return !(self.version.starts_with("dev-") || provider.version.starts_with("dev-"));
        }

        let version1 = if is_equal_op {
            &self.version
        } else {
            &provider.version
        };
        let version2 = if is_equal_op {
            &provider.version
        } else {
            &self.version
        };
        let operator = if is_equal_op {
            provider.operator
        } else {
            self.operator
        };

        if version_compare(version1, version2, operator.as_str(), compare_branches) {
            // special case, e.g. require >= 1.0 and provide < 1.0
            // 1.0 >= 1.0 but 1.0 is outside of the provided interval

            return !(provider.operator.as_str() == provider_no_equal_op
                && self.operator.as_str() != no_equal_op
                && php::version_compare(provider.version.as_bytes(), self.version.as_bytes())
                    == 0);
        }

        false
    }

    fn bounds(&self) -> &(Bound, Bound) {
        self.bounds.get_or_init(|| {
            // Branches
            if self.version.starts_with("dev-") {
                return (Bound::zero(), Bound::positive_infinity());
            }

            match self.operator {
                Operator::Eq => (
                    Bound::new(self.version.clone(), true),
                    Bound::new(self.version.clone(), true),
                ),
                Operator::Lt => (Bound::zero(), Bound::new(self.version.clone(), false)),
                Operator::Le => (Bound::zero(), Bound::new(self.version.clone(), true)),
                Operator::Gt => (
                    Bound::new(self.version.clone(), false),
                    Bound::positive_infinity(),
                ),
                Operator::Ge => (
                    Bound::new(self.version.clone(), true),
                    Bound::positive_infinity(),
                ),
                Operator::Ne => (Bound::zero(), Bound::positive_infinity()),
            }
        })
    }
}

/// `versionCompare()` with a known operator.
fn version_compare(a: &str, b: &str, operator: &str, compare_branches: bool) -> bool {
    let a_is_branch = a.starts_with("dev-");
    let b_is_branch = b.starts_with("dev-");

    if operator == "!=" && (a_is_branch || b_is_branch) {
        return a != b;
    }

    if a_is_branch && b_is_branch {
        return operator == "==" && a == b;
    }

    // when branches are not comparable, we make sure dev branches never match anything
    if !compare_branches && (a_is_branch || b_is_branch) {
        return false;
    }

    php::version_compare_op(a.as_bytes(), b.as_bytes(), operator).unwrap_or(false)
}

impl ConstraintInterface for Constraint {
    fn matches(&self, provider: &dyn ConstraintInterface) -> bool {
        if let Some(provider) = instance_of::<Self>(provider) {
            return self.match_specific(provider, false);
        }

        // turn matching around to find a match
        provider.matches(self)
    }

    fn compile(&self, other_operator: Operator) -> String {
        let version = php::var_export(&self.version);
        if self.version.starts_with("dev-") {
            if self.operator == Operator::Eq {
                if other_operator == Operator::Eq {
                    return format!("$b && $v === {version}");
                }
                if other_operator == Operator::Ne {
                    return format!("!$b || $v !== {version}");
                }
                return "false".into();
            }

            if self.operator == Operator::Ne {
                if other_operator == Operator::Eq {
                    return format!("!$b || $v !== {version}");
                }
                if other_operator == Operator::Ne {
                    return "true".into();
                }
                return "!$b".into();
            }

            return "false".into();
        }

        if self.operator == Operator::Eq {
            if other_operator == Operator::Eq {
                return format!("\\version_compare($v, {version}, '==')");
            }
            if other_operator == Operator::Ne {
                return format!("$b || \\version_compare($v, {version}, '!=')");
            }

            return format!(
                "!$b && \\version_compare({version}, $v, '{}')",
                other_operator.as_str()
            );
        }

        if self.operator == Operator::Ne {
            if other_operator == Operator::Eq {
                return format!("$b || (!$b && \\version_compare($v, {version}, '!='))");
            }

            if other_operator == Operator::Ne {
                return "true".into();
            }
            return "!$b".into();
        }

        if matches!(self.operator, Operator::Lt | Operator::Le) {
            if matches!(other_operator, Operator::Lt | Operator::Le) {
                return "!$b".into();
            }
        } else if matches!(other_operator, Operator::Gt | Operator::Ge) {
            // $this->operator must be self::OP_GT || self::OP_GE here
            return "!$b".into();
        }

        if other_operator == Operator::Ne {
            return "true".into();
        }

        let code_comparison = format!(
            "\\version_compare($v, {version}, '{}')",
            self.operator.as_str()
        );
        if (self.operator == Operator::Le && other_operator == Operator::Gt)
            || (self.operator == Operator::Ge && other_operator == Operator::Lt)
        {
            return format!("!$b && \\version_compare($v, {version}, '!=') && {code_comparison}");
        }

        format!("!$b && {code_comparison}")
    }

    fn get_upper_bound(&self) -> Bound {
        self.bounds().1.clone()
    }

    fn get_lower_bound(&self) -> Bound {
        self.bounds().0.clone()
    }

    fn get_pretty_string(&self) -> String {
        pretty_or(self.pretty_string.as_ref(), || self.to_string())
    }

    fn set_pretty_string(&mut self, pretty_string: Option<String>) {
        self.pretty_string = pretty_string;
    }

    fn clone_box(&self) -> Box<dyn ConstraintInterface> {
        Box::new(self.clone())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }
}

impl fmt::Display for Constraint {
    /// `__toString()`: `>= 1.0.0.0`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} {}", self.operator.as_str(), self.version)
    }
}
