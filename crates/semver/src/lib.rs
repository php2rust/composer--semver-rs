//! An unofficial Rust port of
//! [composer/semver](https://github.com/composer/semver) 3.6.2: version
//! normalization, constraints, comparison and sorting, as Composer does them.
//!
//! ```
//! use php2rs_composer_semver::{Comparator, Semver, VersionParser};
//!
//! assert!(Semver::satisfies("1.2.3", "^1.0")?);
//! assert!(Comparator::greater_than("2.0.0", "2.0.0-beta1"));
//! assert_eq!(Semver::sort(&["1.10", "1.9", "1.10-RC1"])?, ["1.9", "1.10-RC1", "1.10"]);
//! assert_eq!(VersionParser::new().normalize("v1.2", None)?, "1.2.0.0");
//! # Ok::<(), php2rs_composer_semver::Error>(())
//! ```
//!
//! [`Semver`] and [`Comparator`] are the usual entry points. [`VersionParser`]
//! turns strings into normalized versions and [`constraint`] objects, and
//! [`Intervals`] does arithmetic on constraints.
//!
//! The [list of differences from PHP][differences] is in the repository.
//!
//! [differences]: https://github.com/php2rust/composer--semver-rs/blob/main/docs/differences.md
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
