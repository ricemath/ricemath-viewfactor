<?php

declare(strict_types=1);

// Replay the oracle fixtures of the repository through the PHP methods, at the tolerance of the Java test.

require __DIR__ . '/check.php';

use RiceMath\Viewfactor\ErrorKind;
use RiceMath\Viewfactor\ViewFactor;
use RiceMath\Viewfactor\ViewFactorException;

function num(string $s): float
{
    return match (strtolower($s)) {
        'inf', '+inf', 'infinity' => INF,
        '-inf', '-infinity' => -INF,
        'nan' => NAN,
        default => (float) $s,
    };
}

/** @return array{int, list<string>} the number of rows and the names that were replayed */
function replay(string $file, bool $single): array
{
    $eps = $single ? 2.0 ** -23 : 2.0 ** -52;
    $header = null;
    $rows = 0;
    $seen = [];
    foreach (file($file, FILE_IGNORE_NEW_LINES) ?: [] as $line) {
        if ($line === '' || $line[0] === '#') {
            continue;
        }
        $cells = explode("\t", $line);
        if ($header === null) {
            $header = array_flip($cells);
            continue;
        }
        $function = $cells[$header['function']];
        $error = $cells[$header['error']];
        $values = [];
        for ($i = 1; $i <= 9; $i++) {
            $cell = $cells[$header['a' . $i]];
            if ($cell !== '-') {
                $values[] = num($cell);
            }
        }
        $method = camel($function) . ($single ? 'F32' : '');
        if (!method_exists(ViewFactor::class, $method)) {
            ok(false, "$file: no PHP method for $function");
            continue;
        }
        $seen[$function] = true;
        $rows++;
        $where = "$file $function [" . implode(' ', array_map(static fn (float $v): string => is_nan($v) ? 'nan' : (string) $v, $values)) . ']';
        $reflection = new ReflectionMethod(ViewFactor::class, $method);
        $args = $values;
        if ($reflection->getParameters()[0]->getType()?->getName() === 'array') {
            $args = $reflection->getNumberOfParameters() === 3
                ? [array_slice($values, 0, 4), array_slice($values, 4, 4), $values[8]]
                : [$values];
        }
        $thrown = null;
        $result = null;
        try {
            $result = ViewFactor::$method(...$args);
        } catch (ViewFactorException $e) {
            $thrown = $e;
        }
        if ($error !== '-') {
            $good = $thrown !== null;
            if ($good && $error === 'NoValue') {
                $good = $thrown->kind === ErrorKind::NoValue;
            } elseif ($good && str_starts_with($error, 'InvalidInput:')) {
                $good = $thrown->kind === ErrorKind::InvalidInput
                    && $thrown->field === substr($error, strlen('InvalidInput:'));
            }
            ok($good, "$where: expected $error, got " . ($thrown?->getMessage() ?? 'a value'));
            continue;
        }
        ok($thrown === null, "$where: unexpected " . ($thrown?->getMessage() ?? ''));
        if ($thrown !== null) {
            continue;
        }
        $oracle = num($cells[$header['o']]);
        $bound = num($cells[$header['k']]) * $eps * num($cells[$header['scale']]);
        ok(!is_nan($result) && abs($result - $oracle) <= $bound, "$where: got $result oracle $oracle bound $bound");
        $x = $cells[$header['x']];
        if ($x !== '-') {
            $xv = num($x);
            ok(abs($result - $xv) <= $bound + abs($xv - $oracle), "$where: route X disagreement");
        }
    }
    return [$rows, array_keys($seen)];
}

[$rowsDouble, $namesDouble] = replay(repoRoot() . '/tests/fixtures/values.tsv', false);
[$rowsSingle, $namesSingle] = replay(repoRoot() . '/tests/fixtures/values_f32.tsv', true);
ok($rowsDouble + $rowsSingle > 1000, 'rows replayed: ' . ($rowsDouble + $rowsSingle));
$replayed = array_unique([...$namesDouble, ...$namesSingle]);
foreach (headerFunctions() as $name) {
    if (!in_array($name, $replayed, true) && !preg_match('/(_f32|_u|_propagate)(_f32)?$/', $name)) {
        echo "no replay data: $name (the fixtures have no row for this function, so there is nothing to compare)\n";
    }
}
echo "rows replayed: double $rowsDouble, float $rowsSingle\n";
done('replay');
