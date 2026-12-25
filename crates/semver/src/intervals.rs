//! Port of `Intervals.php`: constraints as sets of numeric intervals and
//! branch names, for subset and intersection checks and for compacting.
//!
//! Upstream: composer/semver src/Intervals.php

use std::cell::RefCell;
use std::collections::HashMap;
use std::mem;

use crate::constraint::{
    Constraint, ConstraintInterface, MatchAllConstraint, MatchNoneConstraint, MultiConstraint,
    instance_of,
};
use crate::interval::{DevIntervals, Interval};
use crate::php;

/// What `Intervals::get()` returns: `array('numeric' => Interval[],
/// 'branches' => array('names' => ..., 'exclude' => ...))`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IntervalSet {
    /// `numeric`.
    pub numeric: Vec<Interval>,
    /// `branches`.
    pub branches: DevIntervals,
}

thread_local! {
    /// `self::$intervalsCache` (PHP's static, per thread here).
    static INTERVALS_CACHE: RefCell<HashMap<String, IntervalSet>> = RefCell::new(HashMap::new());
    /// `self::$compactedCache`.
    static COMPACTED_CACHE: RefCell<HashMap<String, Box<dyn ConstraintInterface>>> =
        RefCell::new(HashMap::new());
}

/// `self::$opSortOrder`.
fn op_sort_order(operator: &str) -> i64 {
    match operator {
        ">=" => -3,
        "<" => -2,
        ">" => 2,
        "<=" => 3,
        _ => 0,
    }
}

/// `Intervals`.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Intervals;

impl Intervals {
    /// `Intervals::clear()`: empties the caches.
    pub fn clear() {
        INTERVALS_CACHE.with(|cache| cache.borrow_mut().clear());
        COMPACTED_CACHE.with(|cache| cache.borrow_mut().clear());
    }

    /// `Intervals::isSubsetOf($candidate, $constraint)`: whether
    /// `candidate` is a subset of `constraint`.
    pub fn is_subset_of(
        candidate: &dyn ConstraintInterface,
        constraint: &dyn ConstraintInterface,
    ) -> bool {
        if instance_of::<MatchAllConstraint>(constraint).is_some() {
            return true;
        }

        if instance_of::<MatchNoneConstraint>(candidate).is_some()
            || instance_of::<MatchNoneConstraint>(constraint).is_some()
        {
            return false;
        }

        let intersection = MultiConstraint::create_pair(candidate, constraint);
        let intersection_intervals = Self::get(&intersection);
        let candidate_intervals = Self::get(candidate);
        if intersection_intervals.numeric.len() != candidate_intervals.numeric.len() {
            return false;
        }

        for (index, interval) in intersection_intervals.numeric.iter().enumerate() {
            let Some(candidate_interval) = candidate_intervals.numeric.get(index) else {
                return false;
            };

            if candidate_interval.get_start().to_string() != interval.get_start().to_string() {
                return false;
            }

            if candidate_interval.get_end().to_string() != interval.get_end().to_string() {
                return false;
            }
        }

        if intersection_intervals.branches.exclude != candidate_intervals.branches.exclude {
            return false;
        }
        if intersection_intervals.branches.names.len() != candidate_intervals.branches.names.len() {
            return false;
        }
        for (index, name) in &intersection_intervals.branches.names {
            let candidate_name = candidate_intervals
                .branches
                .names
                .iter()
                .find(|(key, _)| key == index)
                .map(|(_, name)| name);
            if candidate_name != Some(name) {
                return false;
            }
        }

        true
    }

    /// `Intervals::haveIntersections($a, $b)`: whether the constraints
    /// intersect.
    pub fn have_intersections(a: &dyn ConstraintInterface, b: &dyn ConstraintInterface) -> bool {
        if instance_of::<MatchNoneConstraint>(a).is_some()
            || instance_of::<MatchNoneConstraint>(b).is_some()
        {
            return false;
        }

        if instance_of::<MatchAllConstraint>(a).is_some()
            || instance_of::<MatchAllConstraint>(b).is_some()
        {
            return true;
        }

        let intersection_intervals =
            Self::generate_intervals(&MultiConstraint::create_pair(a, b), true);

        !intersection_intervals.numeric.is_empty()
            || intersection_intervals.branches.exclude
            || !intersection_intervals.branches.names.is_empty()
    }

    /// `Intervals::compactConstraint($constraint)`: the constraint in its
    /// simplest form (a `MultiConstraint` only is changed).
    pub fn compact_constraint(
        constraint: &dyn ConstraintInterface,
    ) -> Box<dyn ConstraintInterface> {
        let Some(multi) = instance_of::<MultiConstraint>(constraint) else {
            return constraint.clone_box();
        };

        let key = constraint.to_string();
        if let Some(cached) = COMPACTED_CACHE.with(|cache| cache.borrow().get(&key).cloned()) {
            return cached;
        }
        let compacted = Self::do_compact_constraint(multi);
        COMPACTED_CACHE.with(|cache| cache.borrow_mut().insert(key, compacted.clone()));
        compacted
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one upstream method, kept in one piece to follow it"
    )]
    fn do_compact_constraint(constraint: &MultiConstraint) -> Box<dyn ConstraintInterface> {
        let intervals = Self::generate_intervals(constraint, false);
        let mut constraints: Vec<Box<dyn ConstraintInterface>> = Vec::new();
        let mut has_numeric_match_all = false;
        let from_zero = Interval::from_zero().to_string();
        let until_positive_infinity = Interval::until_positive_infinity().to_string();

        if intervals.numeric.len() == 1
            && intervals.numeric[0].get_start().to_string() == from_zero
            && intervals.numeric[0].get_end().to_string() == until_positive_infinity
        {
            constraints.push(Box::new(intervals.numeric[0].get_start().clone()));
            has_numeric_match_all = true;
        } else {
            // A bare != N matches all dev-* versions, so if the numeric part is the whole line minus some points,
            // only compact it into unbounded != constraints when the branches already match all dev versions
            let numeric = &intervals.numeric;
            let count = numeric.len();
            let mut skip_not_equal = false;
            if !intervals.branches.exclude
                && count > 1
                && numeric[0].get_start().to_string() == from_zero
                && numeric[count - 1].get_end().to_string() == until_positive_infinity
            {
                skip_not_equal = true;
                for i in 0..count - 1 {
                    if numeric[i].get_end().get_operator() != "<"
                        || numeric[i + 1].get_start().get_operator() != ">"
                        || numeric[i].get_end().get_version()
                            != numeric[i + 1].get_start().get_version()
                    {
                        skip_not_equal = false;
                        break;
                    }
                }
            }

            let mut un_equal_constraints: Vec<Box<dyn ConstraintInterface>> = Vec::new();
            for i in 0..count {
                let interval = &numeric[i];

                // if current interval ends with < N and next interval begins with > N we can swap this out for != N
                // but this needs to happen as a conjunctive expression together with the start of the current interval
                // and end of next interval, so [>=M, <N] || [>N, <P] => [>=M, !=N, <P] but M/P can be skipped if
                // they are zero/+inf
                if !skip_not_equal && interval.get_end().get_operator() == "<" && i + 1 < count {
                    let next_interval = &numeric[i + 1];
                    if interval.get_end().get_version() == next_interval.get_start().get_version()
                        && next_interval.get_start().get_operator() == ">"
                    {
                        // only add a start if we didn't already do so, can be skipped if we're looking at second
                        // interval in [>=M, <N] || [>N, <P] || [>P, <Q] where unEqualConstraints currently contains
                        // [>=M, !=N] already and we only want to add !=P right now
                        if un_equal_constraints.is_empty()
                            && interval.get_start().to_string() != from_zero
                        {
                            un_equal_constraints.push(Box::new(interval.get_start().clone()));
                        }
                        un_equal_constraints.push(Box::new(Constraint::with_operator(
                            Constraint::OP_NE,
                            interval.get_end().get_version(),
                        )));
                        continue;
                    }
                }

                if !un_equal_constraints.is_empty() {
                    // this is where the end of the following interval of a != constraint is added as explained above
                    if interval.get_end().to_string() != until_positive_infinity {
                        un_equal_constraints.push(Box::new(interval.get_end().clone()));
                    }

                    // count is 1 if entire constraint is just one != expression
                    let group = mem::take(&mut un_equal_constraints);
                    constraints.push(multi_or_single(group, true));
                    continue;
                }

                // convert back >= x - <= x intervals to == x
                if interval.get_start().get_version() == interval.get_end().get_version()
                    && interval.get_start().get_operator() == ">="
                    && interval.get_end().get_operator() == "<="
                {
                    constraints.push(Box::new(Constraint::with_operator(
                        Constraint::OP_EQ,
                        interval.get_start().get_version(),
                    )));
                    continue;
                }

                if interval.get_start().to_string() == from_zero {
                    constraints.push(Box::new(interval.get_end().clone()));
                } else if interval.get_end().to_string() == until_positive_infinity {
                    constraints.push(Box::new(interval.get_start().clone()));
                } else {
                    constraints.push(multi_or_single(
                        vec![
                            Box::new(interval.get_start().clone()),
                            Box::new(interval.get_end().clone()),
                        ],
                        true,
                    ));
                }
            }
        }

        let mut dev_constraints: Vec<Box<dyn ConstraintInterface>> = Vec::new();

        if intervals.branches.names.is_empty() {
            if intervals.branches.exclude && has_numeric_match_all {
                return Box::new(MatchAllConstraint::new());
            }
            // otherwise constraint should contain a != operator and already cover this
        } else {
            for (_, branch_name) in &intervals.branches.names {
                dev_constraints.push(Box::new(Constraint::with_operator(
                    if intervals.branches.exclude {
                        Constraint::OP_NE
                    } else {
                        Constraint::OP_EQ
                    },
                    branch_name.clone(),
                )));
            }

            // excluded branches, e.g. != dev-foo are conjunctive with the interval, so
            // > 2.0 != dev-foo must return a conjunctive constraint
            if intervals.branches.exclude {
                if constraints.len() > 1 {
                    let mut all: Vec<Box<dyn ConstraintInterface>> =
                        vec![multi_or_single(constraints, false)];
                    all.extend(dev_constraints);
                    return multi_or_single(all, true);
                }

                if constraints.len() == 1 && constraints[0].to_string() == from_zero {
                    return multi_or_single(dev_constraints, true);
                }

                constraints.extend(dev_constraints);
                return multi_or_single(constraints, true);
            }

            // otherwise devConstraints contains a list of == operators for branches which are disjunctive with the
            // rest of the constraint
            constraints.extend(dev_constraints);
        }

        if constraints.is_empty() {
            return Box::new(MatchNoneConstraint::new());
        }

        multi_or_single(constraints, false)
    }

    /// `Intervals::get($constraint)`: the numeric intervals and the
    /// branches of a constraint, cached by its string form.
    pub fn get(constraint: &dyn ConstraintInterface) -> IntervalSet {
        let key = constraint.to_string();

        if let Some(cached) = INTERVALS_CACHE.with(|cache| cache.borrow().get(&key).cloned()) {
            return cached;
        }
        let intervals = Self::generate_intervals(constraint, false);
        INTERVALS_CACHE.with(|cache| cache.borrow_mut().insert(key, intervals.clone()));
        intervals
    }

    #[expect(
        clippy::too_many_lines,
        reason = "one upstream method, kept in one piece to follow it"
    )]
    fn generate_intervals(
        constraint: &dyn ConstraintInterface,
        stop_on_first_valid_interval: bool,
    ) -> IntervalSet {
        if instance_of::<MatchAllConstraint>(constraint).is_some() {
            return IntervalSet {
                numeric: vec![Interval::new(
                    Interval::from_zero(),
                    Interval::until_positive_infinity(),
                )],
                branches: Interval::any_dev(),
            };
        }

        if instance_of::<MatchNoneConstraint>(constraint).is_some() {
            return IntervalSet {
                numeric: Vec::new(),
                branches: Interval::no_dev(),
            };
        }

        if let Some(single) = instance_of::<Constraint>(constraint) {
            return Self::generate_single_constraint_intervals(single);
        }

        let Some(multi) = instance_of::<MultiConstraint>(constraint) else {
            // Upstream throws \UnexpectedValueException for another class;
            // the four classes above are all there are.
            return IntervalSet {
                numeric: Vec::new(),
                branches: Interval::no_dev(),
            };
        };

        let mut numeric_groups = Vec::new();
        let mut constraint_branches = Vec::new();
        for c in multi.get_constraints() {
            let res = Self::get(&**c);
            numeric_groups.push(res.numeric);
            constraint_branches.push(res.branches);
        }

        let mut branches;
        if multi.is_disjunctive() {
            branches = Interval::no_dev();
            for b in constraint_branches {
                if b.exclude {
                    if branches.exclude {
                        // disjunctive constraint, so only exclude what's excluded in all constraints
                        // !=a,!=b || !=b,!=c => !=b
                        branches.names = array_intersect(&branches.names, &b.names);
                    } else {
                        // disjunctive constraint so exclude all names which are not explicitly included in the alternative
                        // (==b || ==c) || !=a,!=b => !=a
                        branches.exclude = true;
                        branches.names = array_diff(&b.names, &branches.names);
                    }
                } else if branches.exclude {
                    // disjunctive constraint so exclude all names which are not explicitly included in the alternative
                    // !=a,!=b || (==b || ==c) => !=a
                    branches.names = array_diff(&branches.names, &b.names);
                } else {
                    // disjunctive constraint, so just add all the other branches
                    // (==a || ==b) || ==c => ==a || ==b || ==c
                    branches.names = array_merge(&branches.names, &b.names);
                }
            }
        } else {
            branches = Interval::any_dev();
            for b in constraint_branches {
                if b.exclude {
                    if branches.exclude {
                        // conjunctive, so just add all branch names to be excluded
                        // !=a && !=b => !=a,!=b
                        branches.names = array_merge(&branches.names, &b.names);
                    } else {
                        // conjunctive, so only keep included names which are not excluded
                        // (==a||==c) && !=a,!=b => ==c
                        branches.names = array_diff(&branches.names, &b.names);
                    }
                } else if branches.exclude {
                    // conjunctive, so only keep included names which are not excluded
                    // !=a,!=b && (==a||==c) => ==c
                    branches.names = array_diff(&b.names, &branches.names);
                    branches.exclude = false;
                } else {
                    // conjunctive, so only keep names that are included in both
                    // (==a||==b) && (==a||==c) => ==a
                    branches.names = array_intersect(&branches.names, &b.names);
                }
            }
        }

        // reindex, as the array functions above keep the keys and is_subset_of compares the names by index
        branches.names = array_merge(&array_unique(&branches.names), &[]);

        if numeric_groups.len() == 1 {
            return IntervalSet {
                numeric: numeric_groups.remove(0),
                branches,
            };
        }

        // (version, operator, is start)
        let mut borders: Vec<(String, &'static str, bool)> = Vec::new();
        for group in &numeric_groups {
            for interval in group {
                borders.push((
                    interval.get_start().get_version().to_owned(),
                    interval.get_start().get_operator(),
                    true,
                ));
                borders.push((
                    interval.get_end().get_version().to_owned(),
                    interval.get_end().get_operator(),
                    false,
                ));
            }
        }

        // usort() is stable since PHP 8.0, as sort_by() is.
        borders.sort_by(|a, b| {
            let order = php::version_compare(a.0.as_bytes(), b.0.as_bytes());
            if order == 0 {
                return (op_sort_order(a.1) - op_sort_order(b.1)).cmp(&0);
            }
            order.cmp(&0)
        });

        let mut active_intervals: usize = 0;
        let mut intervals = Vec::new();
        let activation_threshold = if multi.is_conjunctive() {
            numeric_groups.len()
        } else {
            1
        };
        let mut start: Option<Constraint> = None;
        for (version, operator, is_start) in borders {
            if is_start {
                active_intervals += 1;
            } else {
                active_intervals = active_intervals.saturating_sub(1);
            }
            match start.take() {
                None if active_intervals >= activation_threshold => {
                    start = Constraint::new(operator, version).ok();
                }
                Some(open) if active_intervals < activation_threshold => {
                    // filter out invalid intervals like > x - <= x, or >= x - < x
                    let empty =
                        php::version_compare(open.get_version().as_bytes(), version.as_bytes())
                            == 0
                            && ((open.get_operator() == ">" && operator == "<=")
                                || (open.get_operator() == ">=" && operator == "<"));
                    if !empty {
                        if let Ok(end) = Constraint::new(operator, version) {
                            intervals.push(Interval::new(open, end));
                        }

                        if stop_on_first_valid_interval {
                            break;
                        }
                    }
                }
                other => start = other,
            }
        }

        IntervalSet {
            numeric: intervals,
            branches,
        }
    }

    fn generate_single_constraint_intervals(constraint: &Constraint) -> IntervalSet {
        let op = constraint.get_operator();

        // handle branch constraints first
        if constraint.get_version().starts_with("dev-") {
            let mut intervals = Vec::new();
            let mut branches = Interval::no_dev();

            // != dev-foo means any numeric version may match, we treat >/< like != they are not really defined for branches
            if op == "!=" {
                intervals.push(Interval::new(
                    Interval::from_zero(),
                    Interval::until_positive_infinity(),
                ));
                branches = DevIntervals {
                    names: vec![(0, constraint.get_version().to_owned())],
                    exclude: true,
                };
            } else if op == "==" {
                branches
                    .names
                    .push((0, constraint.get_version().to_owned()));
            }

            return IntervalSet {
                numeric: intervals,
                branches,
            };
        }

        if op.starts_with('>') {
            // > & >=
            return IntervalSet {
                numeric: vec![Interval::new(
                    constraint.clone(),
                    Interval::until_positive_infinity(),
                )],
                branches: Interval::no_dev(),
            };
        }
        if op.starts_with('<') {
            // < & <=
            // filter out the invalid interval >= 0.0.0.0-dev - < 0.0.0.0-dev
            if op == "<" && constraint.get_version() == "0.0.0.0-dev" {
                return IntervalSet {
                    numeric: Vec::new(),
                    branches: Interval::no_dev(),
                };
            }

            return IntervalSet {
                numeric: vec![Interval::new(Interval::from_zero(), constraint.clone())],
                branches: Interval::no_dev(),
            };
        }
        if op == "!=" {
            // convert !=x to intervals of 0 - <x && >x - +inf + dev*
            return IntervalSet {
                numeric: vec![
                    Interval::new(
                        Interval::from_zero(),
                        Constraint::with_operator(Constraint::OP_LT, constraint.get_version()),
                    ),
                    Interval::new(
                        Constraint::with_operator(Constraint::OP_GT, constraint.get_version()),
                        Interval::until_positive_infinity(),
                    ),
                ],
                branches: Interval::any_dev(),
            };
        }

        // convert ==x to an interval of >=x - <=x
        IntervalSet {
            numeric: vec![Interval::new(
                Constraint::with_operator(Constraint::OP_GE, constraint.get_version()),
                Constraint::with_operator(Constraint::OP_LE, constraint.get_version()),
            )],
            branches: Interval::no_dev(),
        }
    }
}

/// `new MultiConstraint($constraints, $conjunctive)` for two or more
/// constraints, else the one constraint (the callers' `count > 1`
/// checks).
fn multi_or_single(
    mut constraints: Vec<Box<dyn ConstraintInterface>>,
    conjunctive: bool,
) -> Box<dyn ConstraintInterface> {
    if constraints.len() == 1 {
        return constraints.remove(0);
    }
    match MultiConstraint::new(constraints, conjunctive) {
        Ok(multi) => Box::new(multi),
        Err(_) => Box::new(MatchNoneConstraint::new()),
    }
}

/// `array_merge()` of two lists: renumbered from 0.
fn array_merge(a: &[(usize, String)], b: &[(usize, String)]) -> Vec<(usize, String)> {
    a.iter()
        .chain(b)
        .enumerate()
        .map(|(key, (_, name))| (key, name.clone()))
        .collect()
}

/// `array_diff($a, $b)`: the entries of `a` whose value is not in `b`,
/// keys kept.
fn array_diff(a: &[(usize, String)], b: &[(usize, String)]) -> Vec<(usize, String)> {
    a.iter()
        .filter(|(_, name)| !b.iter().any(|(_, other)| other == name))
        .cloned()
        .collect()
}

/// `array_intersect($a, $b)`: the entries of `a` whose value is in `b`,
/// keys kept.
fn array_intersect(a: &[(usize, String)], b: &[(usize, String)]) -> Vec<(usize, String)> {
    a.iter()
        .filter(|(_, name)| b.iter().any(|(_, other)| other == name))
        .cloned()
        .collect()
}

/// `array_unique()`: the first entry of each value, keys kept.
fn array_unique(a: &[(usize, String)]) -> Vec<(usize, String)> {
    let mut out: Vec<(usize, String)> = Vec::new();
    for (key, name) in a {
        if !out.iter().any(|(_, seen)| seen == name) {
            out.push((*key, name.clone()));
        }
    }
    out
}
