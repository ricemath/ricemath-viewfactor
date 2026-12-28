<?php

declare(strict_types=1);

// Each C function of the headers needs a call in the wrapper, or a line in not-in-this-package.tsv.

require __DIR__ . '/check.php';

$names = headerFunctions();
ok(count($names) > 0, 'the headers have functions');
$source = '';
foreach (glob(dirname(__DIR__) . '/src/*.php') ?: [] as $file) {
    $source .= file_get_contents($file);
}
$excused = [];
foreach (file(dirname(__DIR__) . '/not-in-this-package.tsv', FILE_IGNORE_NEW_LINES) ?: [] as $i => $line) {
    if ($i === 0 || $line === '') {
        continue;
    }
    [$function, $reason] = explode("\t", $line, 2) + [1 => ''];
    ok(trim($reason) !== '', "not-in-this-package.tsv: no reason for $function");
    $excused[preg_replace('/^rm_viewfactor_/', '', $function)] = $reason;
}
foreach ($names as $name) {
    $called = str_contains($source, '->rm_viewfactor_' . $name . '(');
    if (isset($excused[$name])) {
        ok(!$called, "$name has a call and a line in not-in-this-package.tsv");
    } else {
        ok($called, "function $name has no PHP call and no line in not-in-this-package.tsv");
    }
}
foreach (array_keys($excused) as $name) {
    ok(in_array($name, $names, true), "not-in-this-package.tsv names $name, which is not in the headers");
}
// Each header function also has a declaration for FFI.
$declarations = (string) file_get_contents(dirname(__DIR__) . '/src/declarations.h');
foreach ($names as $name) {
    ok(str_contains($declarations, 'rm_viewfactor_' . $name . '('), "declarations.h lacks $name");
}
done('coverage');
