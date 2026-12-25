<?php
// Generated version and constraint strings (scripts/record.sh generated):
// what the public API gives for each. The generator has a fixed seed
// (mt_srand), so the corpus is the same on every run.
//
//   {"versions": [[input, normalize() or null, message or null,
//                  parseStability(), normalizeBranch()]],
//    "constraints": [[input, string form or null, message or null,
//                     compactConstraint(), lower bound, upper bound]],
//    "pairs": [[a, b, matches, haveIntersections, isSubsetOf]]}
//
//   php oracle/recorders/generated.php

require __DIR__ . '/lib/bootstrap.php';

use Composer\Semver\Intervals;
use Composer\Semver\VersionParser;

mt_srand(20261226);

function pick(array $list): string
{
    return $list[mt_rand(0, count($list) - 1)];
}

function number(): string
{
    return pick(['0', '0', '1', '1', '2', '3', '9', '10', '007', '20', '2010', '99999', '123456',
        '9223372036854775807', '9223372036854775808', '99999999999999999999']);
}

function small(): string
{
    return pick(['0', '1', '1', '2', '2', '3']);
}

function version(callable $number): string
{
    $parts = [];
    for ($n = mt_rand(1, 4); $n > 0; $n--) {
        $parts[] = $number();
    }
    $version = pick(['', '', '', '', 'v']) . implode('.', $parts);
    if (mt_rand(0, 2) === 0) {
        $version .= pick(['-', '-', '.', '_', ''])
            . pick(['stable', 'beta', 'b', 'RC', 'rc', 'alpha', 'a', 'patch', 'pl', 'p', 'dev', 'foo'])
            . pick(['', '1', '2', '.3', '-4', '.1.2', '-dev', '1-dev']);
    }
    if (mt_rand(0, 9) === 0) {
        $version .= pick(['+build', '+1.2', '#ref', '@dev', '@beta', '@stable', ' as 1.0', '-dev', '.x-dev', ' ', "\n", 'é']);
    }

    return $version;
}

function branch(): string
{
    return pick(['dev-', 'dev-', 'dev-', 'DEV-', ''])
        . pick(['master', 'trunk', 'default', 'foo', 'bar', 'feature/x', '1.x', '1.0.x', '2.x-dev', 'foo-dev', "o'x", 'a\\b', 'é', '']);
}

function constraint(callable $number): string
{
    switch (mt_rand(0, 9)) {
        case 0: return pick(['*', 'x', 'X.*', 'v*', '*.*', '@dev', '@stable', '', ' ', '<>*']);
        case 1: return version($number) . '.' . pick(['*', 'x', 'X', '*.*', 'x-dev', '*-dev']);
        case 2: return version($number) . pick([' - ', '  -  ', ' -', '- ']) . version($number);
        case 3: return pick(['', '=', '!=', '==', '<>', '>', '<=']) . branch();
        case 4:
        case 5: return pick(['^', '~', '^', '~', '~>', '^ ']) . version($number);
        default:
            return pick(['', '>', '>=', '<', '<=', '=', '==', '!=', '<>', '=>', '> ', '>= ', '< ', '!= ']) . version($number);
    }
}

function constraints(callable $number): string
{
    $out = constraint($number);
    for ($n = pick(['0', '0', '1', '1', '2', '3']); $n > 0; $n--) {
        $out .= pick([' ', ' ', ',', ', ', ' , ', '|', '||', ' || ', ' | ']) . constraint($number);
    }

    return $out;
}

/** @return array{0: mixed, 1: ?string} the result and the exception's message */
function attempt(callable $call): array
{
    try {
        return [$call(), null];
    } catch (\Exception $e) {
        return [null, get_class($e) . ': ' . $e->getMessage()];
    }
}

$parser = new VersionParser();
$out = ['versions' => [], 'constraints' => [], 'pairs' => []];

for ($i = 0; $i < 2000; $i++) {
    $input = mt_rand(0, 4) === 0 ? branch() : version('number');
    $out['versions'][] = [
        $input,
        ...attempt(fn () => $parser->normalize($input)),
        VersionParser::parseStability($input),
        $parser->normalizeBranch($input),
    ];
}

$parsed = [];
for ($i = 0; $i < 3000; $i++) {
    // Small numbers give constraints that touch each other.
    $input = constraints($i % 3 === 0 ? 'number' : 'small');
    [$constraint, $error] = attempt(fn () => $parser->parseConstraints($input));
    $row = [$input, $constraint === null ? null : (string) $constraint, $error];
    if ($constraint !== null) {
        $parsed[] = $input;
        $row[] = (string) Intervals::compactConstraint($constraint);
        $row[] = (string) $constraint->getLowerBound();
        $row[] = (string) $constraint->getUpperBound();
    }
    $out['constraints'][] = $row;
}

for ($i = 0; $i < 4000; $i++) {
    $a = pick($parsed);
    $b = pick($parsed);
    $x = $parser->parseConstraints($a);
    $y = $parser->parseConstraints($b);
    $out['pairs'][] = [$a, $b, $x->matches($y), Intervals::haveIntersections($x, $y), Intervals::isSubsetOf($x, $y)];
}

// One row on each line.
$sections = [];
foreach ($out as $name => $rows) {
    $lines = array_map(static fn (array $row): string => json_encode($row, JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR), $rows);
    $sections[] = json_encode($name) . ": [\n" . implode(",\n", $lines) . "\n]";
}
echo "{\n", implode(",\n", $sections), "\n}\n";
