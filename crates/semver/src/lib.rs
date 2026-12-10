//! A port of composer/semver 3.6.0: Composer's version normalization,
//! constraint parsing and matching, comparison, sorting and interval
//! arithmetic. The crate README lists what is ported.
//!
//! Upstream: none

mod comparator;
mod compiled;
mod compiling_matcher;
pub mod constraint;
mod error;
mod interval;
mod intervals;
mod php;
mod semver;
mod version_parser;

pub use comparator::Comparator;
pub use compiled::Compiled;
pub use compiling_matcher::CompilingMatcher;
pub use error::{Error, Result};
pub use interval::{DevIntervals, Interval};
pub use intervals::{IntervalSet, Intervals};
pub use semver::Semver;
pub use version_parser::{Stability, VersionParser, manipulate_version_string};
