//! The `eval()` that `CompilingMatcher` and the tests run on the code that
//! `ConstraintInterface::compile()` returns: `function($v, $b){return
//! CODE;}`. The code is PHP, as upstream writes it; this module reads the
//! part of PHP that `compile()` writes (`true`, `false`, `$v`, `$b`,
//! single- or double-quoted strings, `!`, `===`, `!==`, `&&`, `||`,
//! parentheses and `\version_compare()` with three arguments) and
//! evaluates it with PHP's precedence and truthiness.
//!
//! Upstream: none

use crate::error::{Error, Result};
use crate::php;

/// A compiled checker: `function($v, $b){return CODE;}`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Compiled(Expr);

#[derive(Debug, Clone, PartialEq, Eq)]
enum Expr {
    Bool(bool),
    Str(String),
    V,
    B,
    Not(Box<Self>),
    Identical(Box<Self>, Box<Self>),
    NotIdentical(Box<Self>, Box<Self>),
    And(Box<Self>, Box<Self>),
    Or(Box<Self>, Box<Self>),
    VersionCompare(Box<Self>, Box<Self>, Box<Self>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Value {
    Bool(bool),
    Str(String),
}

impl Value {
    /// PHP's conversion to bool: `""` and `"0"` are false.
    fn truthy(&self) -> bool {
        match self {
            Self::Bool(b) => *b,
            Self::Str(s) => !matches!(s.as_str(), "" | "0"),
        }
    }

    /// PHP's conversion to string: `true` is `"1"`, `false` is `""`.
    fn into_string(self) -> String {
        match self {
            Self::Bool(true) => "1".into(),
            Self::Bool(false) => String::new(),
            Self::Str(s) => s,
        }
    }
}

impl Compiled {
    /// Reads `CODE` of `return CODE;`.
    pub fn parse(code: &str) -> Result<Self> {
        let mut parser = Parser {
            src: code.as_bytes(),
            pos: 0,
        };
        let expr = parser.or()?;
        parser.space();
        if parser.pos != parser.src.len() {
            return Err(parser.error());
        }
        Ok(Self(expr))
    }

    /// Calls the checker with `$v` and `$b`.
    pub fn call(&self, v: &str, b: bool) -> bool {
        eval(&self.0, v, b).truthy()
    }
}

fn eval(expr: &Expr, v: &str, b: bool) -> Value {
    match expr {
        Expr::Bool(x) => Value::Bool(*x),
        Expr::Str(s) => Value::Str(s.clone()),
        Expr::V => Value::Str(v.to_owned()),
        Expr::B => Value::Bool(b),
        Expr::Not(e) => Value::Bool(!eval(e, v, b).truthy()),
        Expr::Identical(l, r) => Value::Bool(eval(l, v, b) == eval(r, v, b)),
        Expr::NotIdentical(l, r) => Value::Bool(eval(l, v, b) != eval(r, v, b)),
        Expr::And(l, r) => Value::Bool(eval(l, v, b).truthy() && eval(r, v, b).truthy()),
        Expr::Or(l, r) => Value::Bool(eval(l, v, b).truthy() || eval(r, v, b).truthy()),
        Expr::VersionCompare(l, r, op) => {
            let l = eval(l, v, b).into_string();
            let r = eval(r, v, b).into_string();
            let op = eval(op, v, b).into_string();
            Value::Bool(php::version_compare_op(l.as_bytes(), r.as_bytes(), &op).unwrap_or(false))
        }
    }
}

struct Parser<'a> {
    src: &'a [u8],
    pos: usize,
}

impl Parser<'_> {
    fn error(&self) -> Error {
        Error::Logic(format!(
            "syntax error in compiled constraint code at offset {}",
            self.pos
        ))
    }

    fn space(&mut self) {
        while self.src.get(self.pos).is_some_and(u8::is_ascii_whitespace) {
            self.pos += 1;
        }
    }

    fn eat(&mut self, token: &str) -> bool {
        self.space();
        if self.src[self.pos..].starts_with(token.as_bytes()) {
            self.pos += token.len();
            true
        } else {
            false
        }
    }

    fn expect(&mut self, token: &str) -> Result<()> {
        if self.eat(token) {
            Ok(())
        } else {
            Err(self.error())
        }
    }

    fn or(&mut self) -> Result<Expr> {
        let mut left = self.and()?;
        while self.eat("||") {
            left = Expr::Or(Box::new(left), Box::new(self.and()?));
        }
        Ok(left)
    }

    fn and(&mut self) -> Result<Expr> {
        let mut left = self.comparison()?;
        while self.eat("&&") {
            left = Expr::And(Box::new(left), Box::new(self.comparison()?));
        }
        Ok(left)
    }

    fn comparison(&mut self) -> Result<Expr> {
        let left = self.unary()?;
        if self.eat("===") {
            return Ok(Expr::Identical(Box::new(left), Box::new(self.unary()?)));
        }
        if self.eat("!==") {
            return Ok(Expr::NotIdentical(Box::new(left), Box::new(self.unary()?)));
        }
        Ok(left)
    }

    fn unary(&mut self) -> Result<Expr> {
        if self.eat("!") {
            return Ok(Expr::Not(Box::new(self.unary()?)));
        }
        self.primary()
    }

    fn primary(&mut self) -> Result<Expr> {
        if self.eat("(") {
            let inner = self.or()?;
            self.expect(")")?;
            return Ok(inner);
        }
        if self.eat("\\version_compare") || self.eat("version_compare") {
            self.expect("(")?;
            let a = self.or()?;
            self.expect(",")?;
            let b = self.or()?;
            self.expect(",")?;
            let op = self.or()?;
            self.expect(")")?;
            return Ok(Expr::VersionCompare(Box::new(a), Box::new(b), Box::new(op)));
        }
        if self.eat("true") {
            return Ok(Expr::Bool(true));
        }
        if self.eat("false") {
            return Ok(Expr::Bool(false));
        }
        if self.eat("$v") {
            return Ok(Expr::V);
        }
        if self.eat("$b") {
            return Ok(Expr::B);
        }
        self.space();
        match self.src.get(self.pos) {
            Some(b'\'') => self.single_quoted(),
            Some(b'"') => self.double_quoted(),
            _ => Err(self.error()),
        }
    }

    /// `'...'`: `\'` and `\\` are escapes, any other `\` is kept.
    fn single_quoted(&mut self) -> Result<Expr> {
        self.pos += 1;
        let mut out = Vec::new();
        loop {
            match self.src.get(self.pos) {
                None => return Err(self.error()),
                Some(b'\'') => break,
                Some(b'\\') if matches!(self.src.get(self.pos + 1), Some(b'\'' | b'\\')) => {
                    out.push(self.src[self.pos + 1]);
                    self.pos += 2;
                }
                Some(&c) => {
                    out.push(c);
                    self.pos += 1;
                }
            }
        }
        self.pos += 1;
        Ok(Expr::Str(String::from_utf8_lossy(&out).into_owned()))
    }

    /// `"..."` without variables: `\\`, `\"`, `\$`, `\n`, `\t`, `\r`
    /// are escapes, any other `\` is kept.
    fn double_quoted(&mut self) -> Result<Expr> {
        self.pos += 1;
        let mut out = Vec::new();
        loop {
            match self.src.get(self.pos) {
                None | Some(b'$') => return Err(self.error()),
                Some(b'"') => break,
                Some(b'\\') => {
                    let escaped = match self.src.get(self.pos + 1) {
                        Some(&c @ (b'\\' | b'"' | b'$')) => Some(c),
                        Some(b'n') => Some(b'\n'),
                        Some(b't') => Some(b'\t'),
                        Some(b'r') => Some(b'\r'),
                        _ => None,
                    };
                    if let Some(c) = escaped {
                        out.push(c);
                        self.pos += 2;
                    } else {
                        out.push(b'\\');
                        self.pos += 1;
                    }
                }
                Some(&c) => {
                    out.push(c);
                    self.pos += 1;
                }
            }
        }
        self.pos += 1;
        Ok(Expr::Str(String::from_utf8_lossy(&out).into_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::Compiled;

    #[test]
    fn evaluates_compiled_code() {
        let cases: [(&str, &str, bool, bool); 8] = [
            ("true", "1", false, true),
            ("!$b", "1", true, false),
            ("$b && $v === 'dev-foo'", "dev-foo", true, true),
            ("!$b || $v !== 'dev-foo'", "dev-foo", true, false),
            ("\\version_compare($v, '1.0', '==')", "1.0.0", false, false),
            ("!$b && \\version_compare('2.0', $v, '<')", "3", false, true),
            (
                "(!$b)&&($b || \\version_compare($v, '1', '!='))",
                "2",
                false,
                true,
            ),
            ("$v === \"2\"", "2", false, true),
        ];
        for (code, v, b, expected) in cases {
            assert_eq!(
                Ok(expected),
                Compiled::parse(code).map(|c| c.call(v, b)),
                "{code}"
            );
        }
    }
}
