<?php

declare(strict_types=1);

namespace RiceMath\Viewfactor;

/** A number with its standard deviation. */
final readonly class Measured
{
    public function __construct(public float $value, public float $stdDev = 0.0)
    {
    }

    /** An input with no uncertainty. */
    public static function exact(float $value): self
    {
        return new self($value, 0.0);
    }
}
