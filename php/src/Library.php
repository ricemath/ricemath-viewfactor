<?php

declare(strict_types=1);

namespace RiceMath\Viewfactor;

use FFI;

/** Loads the C library one time. */
final class Library
{
    private static ?FFI $ffi = null;

    /** The name of the C library file on this system. */
    public static function fileName(): string
    {
        $base = 'ricemath_viewfactor_capi';
        return match (PHP_OS_FAMILY) {
            'Windows' => $base . '.dll',
            'Darwin' => 'lib' . $base . '.dylib',
            default => 'lib' . $base . '.so',
        };
    }

    /** The places that the loader tries, in order. */
    public static function candidates(): array
    {
        $list = [];
        $env = getenv('RICEMATH_VIEWFACTOR_LIB');
        if (is_string($env) && $env !== '') {
            $list[] = $env;
        }
        $list[] = dirname(__DIR__) . DIRECTORY_SEPARATOR . 'lib' . DIRECTORY_SEPARATOR . self::fileName();
        $list[] = self::fileName();
        return $list;
    }

    /** The FFI object of the C library. */
    public static function ffi(): FFI
    {
        return self::$ffi ??= self::load();
    }

    private static function load(): FFI
    {
        if (!extension_loaded('ffi')) {
            throw new ViewFactorException(ErrorKind::LoadFailed, '', 'the PHP extension ffi is not loaded');
        }
        $code = (string) file_get_contents(__DIR__ . DIRECTORY_SEPARATOR . 'declarations.h');
        $tried = [];
        foreach (self::candidates() as $path) {
            if (str_contains($path, DIRECTORY_SEPARATOR) && !is_file($path)) {
                $tried[] = $path . ' (no such file)';
                continue;
            }
            try {
                return FFI::cdef($code, $path);
            } catch (\FFI\Exception $e) {
                $tried[] = $path . ' (' . $e->getMessage() . ')';
            }
        }
        throw new ViewFactorException(
            ErrorKind::LoadFailed,
            'RICEMATH_VIEWFACTOR_LIB',
            'cannot load the C library; tried: ' . implode('; ', $tried),
        );
    }
}
