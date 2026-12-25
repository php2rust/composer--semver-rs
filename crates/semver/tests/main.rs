//! The ports of composer/semver's tests, built as one binary.
//!
//! Upstream: none

#![allow(non_snake_case, reason = "the test names are PHPUnit's")]

mod common;

mod comparator_test;
mod compile_recorded;
mod compiling_matcher_test;
mod constraint;
mod generated_recorded;
mod intervals_test;
mod semver_test;
mod subsets_test;
mod version_parser_test;
