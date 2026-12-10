//! The exceptions composer/semver throws, as one error type: the PHP
//! class (`\InvalidArgumentException`, `\UnexpectedValueException`,
//! `\LogicException`, `\RuntimeException`) and upstream's message.
//!
//! Upstream: none

use std::{error, fmt, result};

/// A thrown exception.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Error {
    /// `\InvalidArgumentException`.
    InvalidArgument(String),
    /// `\UnexpectedValueException`.
    UnexpectedValue(String),
    /// `\LogicException`.
    Logic(String),
    /// `\RuntimeException`.
    Runtime(String),
}

impl Error {
    /// The PHP class name, e.g. `UnexpectedValueException`.
    pub const fn class(&self) -> &'static str {
        match self {
            Self::InvalidArgument(_) => "InvalidArgumentException",
            Self::UnexpectedValue(_) => "UnexpectedValueException",
            Self::Logic(_) => "LogicException",
            Self::Runtime(_) => "RuntimeException",
        }
    }

    /// `getMessage()`.
    pub fn message(&self) -> &str {
        match self {
            Self::InvalidArgument(m)
            | Self::UnexpectedValue(m)
            | Self::Logic(m)
            | Self::Runtime(m) => m,
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.message())
    }
}

impl error::Error for Error {}

/// A result whose error is a thrown exception.
pub type Result<T, E = Error> = result::Result<T, E>;
