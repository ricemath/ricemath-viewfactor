<?php

declare(strict_types=1);

// Small helpers for the test programs: count the checks and give exit code 1 on a failure.

require dirname(__DIR__) . '/autoload.php';

error_reporting(E_ALL);
set_error_handler(static function (int $no, string $message, string $file, int $line): bool {
    fwrite(STDERR, "PHP message: $message in $file:$line\n");
    exit(1);
});

$GLOBALS['checks'] = 0;
$GLOBALS['failures'] = 0;

function ok(bool $condition, string $what): void
{
    $GLOBALS['checks']++;
    if (!$condition) {
        $GLOBALS['failures']++;
        fwrite(STDERR, "FAIL: $what\n");
    }
}

function done(string $name): never
{
    $failures = $GLOBALS['failures'];
    $checks = $GLOBALS['checks'];
    if ($failures > 0) {
        fwrite(STDERR, "$name: $failures of $checks checks failed\n");
        exit(1);
    }
    echo "$name: $checks checks passed\n";
    exit(0);
}

function repoRoot(): string
{
    return dirname(__DIR__, 2);
}

function camel(string $snake): string
{
    $parts = explode('_', $snake);
    return array_shift($parts) . implode('', array_map('ucfirst', $parts));
}

/** The names of the C functions in the headers, without the prefix. */
function headerFunctions(): array
{
    $names = [];
    foreach (glob(repoRoot() . '/capi/include/ricemath_viewfactor*.h') ?: [] as $file) {
        $text = (string) file_get_contents($file);
        $text = (string) preg_replace('~/\*.*?\*/~s', '', $text);
        preg_match_all('/^[A-Za-z0-9_ ]+\*?\s*rm_viewfactor_(\w+)\(/m', $text, $m);
        array_push($names, ...$m[1]);
    }
    return array_values(array_unique($names));
}
