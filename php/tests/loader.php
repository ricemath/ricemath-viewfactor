<?php

declare(strict_types=1);

// The loader order and the error that names what was tried.

require __DIR__ . '/check.php';

use RiceMath\Viewfactor\Library;

/** Run a PHP snippet in a new process with the given value of RICEMATH_VIEWFACTOR_LIB (null: not set). */
function child(?string $lib, string $code): string
{
    $env = getenv();
    unset($env['RICEMATH_VIEWFACTOR_LIB']);
    if ($lib !== null) {
        $env['RICEMATH_VIEWFACTOR_LIB'] = $lib;
    }
    $env['LD_LIBRARY_PATH'] = '';
    $php = escapeshellarg(PHP_BINARY);
    $autoload = escapeshellarg(dirname(__DIR__) . '/autoload.php');
    $script = "require $autoload; use RiceMath\\Viewfactor\\ViewFactor; use RiceMath\\Viewfactor\\ViewFactorException; $code";
    $process = proc_open(
        [PHP_BINARY, '-d', 'ffi.enable=1', '-r', $script],
        [1 => ['pipe', 'w'], 2 => ['pipe', 'w']],
        $pipes,
        null,
        $env,
    );
    $out = stream_get_contents($pipes[1]) . stream_get_contents($pipes[2]);
    proc_close($process);
    unset($php);
    return $out;
}

$names = Library::candidates();
ok(count($names) >= 2, 'the loader has candidates');
$bad = sys_get_temp_dir() . '/no-such-viewfactor-library.so';
$try = 'try { ViewFactor::version(); echo "loaded"; } catch (ViewFactorException $e) { echo $e->kind->name, ": ", $e->getMessage(); }';
$out = child($bad, $try);
ok(str_contains($out, 'LoadFailed') && str_contains($out, $bad), "a bad path is named in the error: $out");
ok(str_contains($out, Library::fileName()), 'the error names the other places that were tried');
$real = (string) getenv('RICEMATH_VIEWFACTOR_LIB');
ok($real !== '' && is_file($real), 'RICEMATH_VIEWFACTOR_LIB names the built library');
ok(str_contains(child($real, $try), 'loaded'), 'the variable loads the library');
ok(Library::candidates()[0] === $real, 'the variable comes first');
$first = child(null, $try);
ok(str_contains($first, 'LoadFailed') || str_contains($first, 'loaded'), 'no variable: the folder lib and the system are tried');
done('loader');
