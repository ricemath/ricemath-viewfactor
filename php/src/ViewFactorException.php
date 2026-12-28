<?php

declare(strict_types=1);

namespace RiceMath\Viewfactor;

/** The one exception of the package. It has the kind and the fields of the C error detail. */
final class ViewFactorException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly string $field = '',
        public readonly string $reason = '',
        public readonly ?int $position = null,
        public readonly ?int $expected = null,
        public readonly ?int $found = null,
        public readonly ?int $index = null,
        public readonly ?float $expectedValue = null,
        public readonly ?float $foundValue = null,
    ) {
        $text = $kind->name;
        if ($field !== '') {
            $text .= ' (' . $field . ')';
        }
        if ($reason !== '') {
            $text .= ': ' . $reason;
        }
        parent::__construct($text, $kind->value);
    }
}
