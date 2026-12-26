# Differences from PHP

This is the complete list of the known differences between
`php2rs-composer-semver` and `composer/semver` 3.6.2. Each one has its
reason, and the test that fixes the behaviour of the port. "Types" in the last column
means that the compiler enforces it.

Review: tests and source compared with the PHP source on 2026-12-26
(`parity/ported-test-audit.tsv`). 9,000 generated versions, constraints and pairs of
constraints give the same results as PHP 8.4.27 (`tests/generated_recorded.rs`).
Approved by the owner on 2026-12-26.

| No. | In PHP | In this port | Reason | Test |
|---|---|---|---|---|
| 1 | A version or a constraint string can hold any bytes. | It is `&str`: text that is not UTF-8 must be converted first. | Rust strings are UTF-8. | Types |
| 2 | The methods throw `UnexpectedValueException`, `InvalidArgumentException` or `LogicException`. | They return `Err` with the same class name and the same message. | Rust has no exceptions. | `generated_recorded.rs`, `version_parser_test.rs::testNormalizeFails` |
| 3 | `CompilingMatcher` runs the result of `compile()` with `eval()`. It uses `matches()` if `disable_functions` disables `eval()`. | A small reader (`Compiled`) runs the same code. It reads only the part of PHP that `compile()` writes. For other code, the port uses `matches()`. | Rust cannot run PHP code. | `compile_recorded.rs`, `compiling_matcher_test.rs` |
| 4 | The caches of `Intervals` and `CompilingMatcher` are static properties of the process. | Each thread has its own caches, and `clear()` empties the caches of the thread that calls it. | PHP has one thread for each request. | `compiling_matcher_test.rs::testReusesCompiledCheckerAndClearsBothCaches` |
| 5 | A constraint is an object, and two constraints can share one part. | A constraint is a value. `MultiConstraint` owns its parts, and a copy is independent. | Rust ownership. | Types |
| 6 | The operators of `compile()` and `CompilingMatcher::match()` are the integers `Constraint::OP_*`. | They are the enum `Operator`, with the same constant names. | An invalid number cannot be written. | Types |
| 7 | `parseNumericAliasPrefix()` returns `false` for a branch without a number. | It returns `None`. | Rust's type for "no value". | `version_parser_test.rs::testParseNumericAliasPrefix` |
| 8 | `Intervals` throws an `UnexpectedValueException` for a constraint class that a program adds. | Such a constraint has no intervals. | The functions of `Intervals` return no error, and only a new implementation of the trait can cause one. | None |
