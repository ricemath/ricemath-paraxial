<?php

declare(strict_types=1);

namespace RiceMath\Paraxial;

/** The kind of an error. */
enum ErrorKind: string
{
    case InvalidInput = 'INVALID_INPUT';
    case NoValue = 'NO_VALUE';
    case NullPointer = 'NULL_POINTER';
    case Panic = 'PANIC';
    case UnknownError = 'UNKNOWN_ERROR';
    case LibraryNotFound = 'LIBRARY_NOT_FOUND';

    /** Give the kind of a number of the C library. */
    public static function fromCode(int $kind): self
    {
        return match ($kind) {
            1 => self::InvalidInput,
            2 => self::NoValue,
            3 => self::NullPointer,
            4 => self::Panic,
            default => self::UnknownError,
        };
    }
}
