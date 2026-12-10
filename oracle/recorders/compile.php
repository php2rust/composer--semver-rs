<?php
// The code compile() returns (scripts/record.sh compile), which the port
// must write as upstream does: for each constraint of ConstraintTest's
// matrix and of some parsed constraint strings, compile() with each
// operator constant.
//
//   php oracle/recorders/compile.php > crates/semver/tests/data/compile.json

require __DIR__ . '/lib/bootstrap.php';

use Composer\Semver\Constraint\Constraint;
use Composer\Semver\VersionParser;

$constraints = [];
foreach (\Composer\Semver\Constraint\ConstraintTest::matrix() as $args) {
    $constraints[$args[0] . ' ' . $args[1]] = new Constraint($args[0], $args[1]);
}
$parser = new VersionParser();
foreach (['^1.2 || ~2.0', '>=1.0 <2.0 !=1.5', 'dev-master || ^3.0', '*', '1.0.0', "1.0 - 2.0", ">2.0@stable,<=3.0@dev"] as $string) {
    $constraints[$string] = $parser->parseConstraints($string);
}

$out = [];
foreach ($constraints as $key => $constraint) {
    $row = ['constraint' => $key, 'parsed' => (string) $constraint, 'compile' => []];
    foreach ([Constraint::OP_EQ, Constraint::OP_LT, Constraint::OP_LE, Constraint::OP_GT, Constraint::OP_GE, Constraint::OP_NE] as $op) {
        $row['compile'][] = $constraint->compile($op);
    }
    $out[] = $row;
}
write_json($out);
