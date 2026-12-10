<?php
// Shared by the recorders: autoloads composer/semver's src/ and tests/
// from upstream/ (scripts/fetch-upstream.sh), gives PHPUnit's TestCase as
// a stub (only the data providers are called), and exports values as JSON.

spl_autoload_register(function (string $class): void {
    if ($class === 'PHPUnit\Framework\TestCase') {
        eval('namespace PHPUnit\Framework; abstract class TestCase {}');
        return;
    }
    $prefix = 'Composer\\Semver\\';
    if (!str_starts_with($class, $prefix)) {
        return;
    }
    $relative = str_replace('\\', '/', substr($class, strlen($prefix))) . '.php';
    foreach (['src', 'tests'] as $dir) {
        $path = __DIR__ . "/../../../upstream/composer/semver/$dir/$relative";
        if (is_file($path)) {
            require $path;
            return;
        }
    }
});

/** A value as JSON data: objects as {"class": short name, ...}. */
function export_value(mixed $value): mixed
{
    if (is_array($value)) {
        if (array_is_list($value)) {
            return array_map('export_value', $value);
        }
        $out = [];
        foreach ($value as $k => $v) {
            $out[] = ['key' => $k, 'value' => export_value($v)];
        }
        return ['map' => $out];
    }
    if ($value instanceof \Composer\Semver\Constraint\Bound) {
        return ['class' => 'Bound', 'version' => $value->getVersion(), 'inclusive' => $value->isInclusive()];
    }
    if ($value instanceof \Composer\Semver\Constraint\Constraint) {
        return ['class' => 'Constraint', 'operator' => $value->getOperator(), 'version' => $value->getVersion()];
    }
    if ($value instanceof \Composer\Semver\Constraint\MultiConstraint) {
        return [
            'class' => 'MultiConstraint',
            'conjunctive' => $value->isConjunctive(),
            'constraints' => array_map('export_value', $value->getConstraints()),
        ];
    }
    if ($value instanceof \Composer\Semver\Constraint\MatchAllConstraint) {
        return ['class' => 'MatchAllConstraint'];
    }
    if ($value instanceof \Composer\Semver\Constraint\MatchNoneConstraint) {
        return ['class' => 'MatchNoneConstraint'];
    }
    if (is_object($value)) {
        throw new LogicException('cannot export ' . get_class($value));
    }
    return $value;
}

function write_json(mixed $data): void
{
    echo json_encode($data, JSON_PRETTY_PRINT | JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE | JSON_THROW_ON_ERROR), "\n";
}
