<?php

declare(strict_types=1);

namespace RiceMath\Paraxial;

/** The error of a call. It has the kind and the fields of the error detail of the C library. */
final class ParaxialException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        string $message,
        public readonly string $field = '',
        public readonly string $reason = '',
        public readonly ?int $position = null,
        public readonly ?int $expected = null,
        public readonly ?int $found = null,
        public readonly ?int $index = null,
        public readonly ?float $expectedValue = null,
        public readonly ?float $foundValue = null,
    ) {
        parent::__construct($message);
    }
}
