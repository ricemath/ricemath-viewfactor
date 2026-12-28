<?php

declare(strict_types=1);

namespace RiceMath\Viewfactor;

/** A result with a standard deviation. A note of 0 means that there is nothing to report. */
final readonly class MeasuredResult
{
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
        public ?string $noteText,
    ) {
    }
}
