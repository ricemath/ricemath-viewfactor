<?php

declare(strict_types=1);

namespace RiceMath\Viewfactor;

use FFI;
use FFI\CData;

/** Helpers for the generated classes. */
final class Support
{
    /** A C array of `$type` with the numbers of `$values` (at least one element). */
    public static function array(string $type, array $values): CData
    {
        $a = Library::ffi()->new($type . '[' . max(count($values), 1) . ']');
        $i = 0;
        foreach ($values as $v) {
            $a[$i++] = $v;
        }
        return $a;
    }

    /** A C array of `$count` zeros (at least one element). */
    public static function zeros(string $type, int $count): CData
    {
        return Library::ffi()->new($type . '[' . max($count, 1) . ']');
    }

    /** The first `$count` elements of a C array as a PHP list. */
    public static function list(CData $a, int $count): array
    {
        $out = [];
        for ($i = 0; $i < $count; $i++) {
            $out[] = $a[$i];
        }
        return $out;
    }

    /** A C measured value. */
    public static function measured(string $type, Measured $m): CData
    {
        $c = Library::ffi()->new($type);
        $c->value = $m->value;
        $c->std_dev = $m->stdDev;
        return $c;
    }

    /** A C rectangle from a list of four numbers: x0, x1, y0, y1. */
    public static function rect(string $type, array $r): CData
    {
        $c = Library::ffi()->new($type);
        [$c->x0, $c->x1, $c->y0, $c->y1] = array_values($r) + [0.0, 0.0, 0.0, 0.0];
        return $c;
    }

    /** A C rectangle from a list of four Measured values. */
    public static function rectMeasured(string $type, array $r): CData
    {
        $c = Library::ffi()->new($type);
        foreach (['x0', 'x1', 'y0', 'y1'] as $i => $field) {
            $m = $r[$i] ?? new Measured(0.0);
            $c->$field->value = $m->value;
            $c->$field->std_dev = $m->stdDev;
        }
        return $c;
    }

    /** The text of a note, or null for note 0. */
    public static function noteText(int $note): ?string
    {
        if ($note === 0) {
            return null;
        }
        return FFI::string(Library::ffi()->rm_viewfactor_note_text($note));
    }

    /** A result from a C measured output. */
    public static function measuredResult(CData $out): MeasuredResult
    {
        return new MeasuredResult($out->value, $out->std_dev, $out->note, self::noteText($out->note));
    }

    /** A result of a propagation. */
    public static function propagateResult(float $value, float $stdDev, int $note, ?array $gradient): PropagateResult
    {
        return new PropagateResult($value, $stdDev, $note, self::noteText($note), $gradient);
    }

    /** Throw the exception for a status code and the error detail. */
    public static function fail(int $code, CData $detail): never
    {
        $ffi = Library::ffi();
        $kindNumber = $ffi->rm_viewfactor_error_kind($code);
        $kind = ErrorKind::tryFrom($kindNumber) ?? ErrorKind::UnknownError;
        $set = $detail->set;
        $text = static fn (CData $c, int $size): string => explode("\0", FFI::string($c, $size), 2)[0];
        throw new ViewFactorException(
            $kind,
            $text($detail->field, 32),
            $text($detail->reason, 128),
            $code >= 256 ? intdiv($code, 256) - 1 : null,
            ($set & 1) !== 0 ? (int) $detail->expected : null,
            ($set & 2) !== 0 ? (int) $detail->found : null,
            ($set & 4) !== 0 ? (int) $detail->index : null,
            ($set & 8) !== 0 ? (float) $detail->expected_value : null,
            ($set & 16) !== 0 ? (float) $detail->found_value : null,
        );
    }
}
