<a href="https://php2rust.io"><img src="https://raw.githubusercontent.com/php2rust/.github/main/php2rust.svg" alt="php2rust — PHP to Rust" width="360" height="88"></a>

[Website](https://php2rust.io) · [All projects](https://github.com/php2rust)

_php2rust is an independent project. It is not affiliated with, or endorsed by, the authors of the original PHP software._

# php2rs-composer-semver

A port of `composer/semver` 3.6.2 (`b3f93f75`), the
version that symfony/asset-mapper's `"composer/semver": "^3.0"` installs.
MIT; composer/semver source and tests copyright Composer.
Unofficial, not affiliated with or endorsed by the Composer project or PHP.

Versions and constraints are strings, as in PHP. A constraint is a value:
`ConstraintInterface` is a trait, `MultiConstraint` owns its constraints
as boxes, and `instance_of()` stands for `instanceof`. `compile()` returns
the PHP code upstream returns; `Compiled` reads that code and runs it, which
is the `eval()` of `CompilingMatcher` and of the tests. PHP's static caches
(`Intervals`, `CompilingMatcher`) are per thread. Nothing outside this table
is claimed.

| Contract | Source | Evidence |
|---|---|---|
| `VersionParser`: `normalize()` (aliases, stability flags, build metadata, classical and date versions, dev branches; upstream's messages, also for a bad alias or alias source), `isValid()`, `parseStability()`, `normalizeStability()`, `normalizeBranch()`, `normalizeDefaultBranch()`, `parseNumericAliasPrefix()`, `parseConstraints()` (OR and AND groups, `@stability` flags, `#refs`, wildcards, tilde, caret, X and hyphen ranges, operators; upstream's messages) | `VersionParser.php` | VersionParserTest (28 of 28) |
| `Constraint` (operators, `matches()`, `matchSpecific()`, `versionCompare()`, bounds, `compile()`), `MultiConstraint` (conjunctive and disjunctive, `create()` with contiguous OR groups merged, bounds, `compile()`), `MatchAllConstraint`, `MatchNoneConstraint`, `Bound`, `ConstraintInterface` | `Constraint/*.php` | ConstraintTest (9 of 9), MultiConstraintTest (18 of 18), MatchAllConstraintTest (2 of 2), MatchNoneConstraintTest (2 of 2); `compile()` of 43 constraints with each operator recorded from PHP |
| `Intervals`: `get()`, `isSubsetOf()`, `haveIntersections()`, `compactConstraint()`, `clear()`; `Interval` | `Intervals.php`, `Interval.php` | IntervalsTest (4 of 4), SubsetsTest (3 of 3) |
| `Semver` (`satisfies()`, `satisfiedBy()`, `sort()`, `rsort()`), `Comparator`, `CompilingMatcher` (both caches) | `Semver.php`, `Comparator.php`, `CompilingMatcher.php` | SemverTest (4 of 4), ComparatorTest (7 of 7), CompilingMatcherTest (4 of 4) |
| PHP functions: `version_compare()` (with and without an operator), `preg_match()`'s `$matches`, `preg_split()`, `var_export()` of a string | none (`src/php.rs`) | `version_compare()` of 2,601 pairs recorded from PHP 8.4.27 |

The tests' data providers are recorded from PHP
(`scripts/record.sh providers` writes `tests/data/providers.json`); the
tests run upstream's assertions over them.
