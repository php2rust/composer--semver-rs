<?php
// The data providers of the upstream tests (scripts/record.sh providers):
// for each test method with a @dataProvider, its cases with their names
// and arguments, in PHPUnit's order. The Rust tests run the upstream
// assertions over these cases.
//
//   php oracle/recorders/providers.php > crates/semver/tests/data/providers.json

require __DIR__ . '/lib/bootstrap.php';

$base = __DIR__ . '/../../upstream/composer/semver/tests';
$files = new RecursiveIteratorIterator(new RecursiveDirectoryIterator($base, FilesystemIterator::SKIP_DOTS));
$paths = [];
foreach ($files as $file) {
    if (str_ends_with($file->getFilename(), 'Test.php')) {
        $paths[] = substr($file->getPathname(), strlen($base) + 1);
    }
}
sort($paths);

$out = [];
foreach ($paths as $path) {
    $class = 'Composer\\Semver\\' . str_replace(['/', '.php'], ['\\', ''], $path);
    $reflection = new ReflectionClass($class);
    foreach ($reflection->getMethods() as $method) {
        $doc = $method->getDocComment() ?: '';
        if (!preg_match('/@dataProvider\s+(\w+)/', $doc, $m)) {
            continue;
        }
        $cases = [];
        foreach ($reflection->getMethod($m[1])->invoke(null) as $name => $args) {
            $cases[] = ['name' => (string) $name, 'args' => array_map('export_value', array_values($args))];
        }
        $out[$reflection->getShortName() . '::' . $method->getName()] = $cases;
    }
}
write_json($out);
