<?php

declare(strict_types=1);

namespace RiceMath\Viewfactor;

/** A result of a correlated propagation. The gradient is null when it was not asked for. */
final readonly class PropagateResult
{
    /** @param list<float>|null $gradient */
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
        public ?string $noteText,
        public ?array $gradient,
    ) {
    }
}
