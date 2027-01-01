<?php

declare(strict_types=1);

// The page: no "in preparation" line, the example runs and gives the printed output, each function is in the table.

require __DIR__ . '/check.php';

$page = (string) file_get_contents(dirname(__DIR__) . '/README.md');
ok(!str_contains($page, '<!-- package: in preparation -->'), 'the page is not marked in preparation');
ok(str_contains($page, '## Release notes'), 'the page has release notes');
foreach (['Maven Central', 'NuGet'] as $banned) {
    ok(!str_contains($page, $banned), "the page does not mention $banned");
}
ok(str_contains($page, 'composer require ricemath/viewfactor'), 'the page gives the Composer install command');
preg_match('/```php\n(.*?)```\n\n```text\n(.*?)```/s', $page, $m);
ok(count($m) === 3, 'the page has an example and its output');
$example = $m[1] ?? '';
$expected = $m[2] ?? '';
$dir = repoRoot() . '/target/php';
if (!is_dir($dir)) {
    mkdir($dir, 0777, true);
}
file_put_contents("$dir/example.php", $example);
$process = proc_open(
    [PHP_BINARY, '-d', 'ffi.enable=1', '-d', 'error_reporting=-1', "$dir/example.php"],
    [1 => ['pipe', 'w'], 2 => ['pipe', 'w']],
    $pipes,
    repoRoot(),
);
$actual = stream_get_contents($pipes[1]) . stream_get_contents($pipes[2]);
$status = proc_close($process);
ok($status === 0, "the example exits with $status");
ok($actual === $expected, "the example output differs from the page:\n$actual");
foreach (headerFunctions() as $name) {
    if (preg_match('/(_f32|_u|_propagate|_ratio|_i64)(_f32)?$/', $name) || in_array($name, ['error_kind', 'error_kind_name', 'note_text'], true)) {
        continue;
    }
    $needle = '| `' . camel($name) . '` |';
    ok(str_contains($page, $needle) || str_contains($page, "`rm_viewfactor_$name`"), "the table lacks a line for $name");
}
done('page');
