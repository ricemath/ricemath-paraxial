<?php

declare(strict_types=1);

namespace RiceMath\Paraxial;

/** Loads the C library and gives the helpers of the wrapper classes. */
final class Native
{
    public const LIBRARY = 'libricemath_paraxial_capi.so';
    private static ?\FFI $ffi = null;

    /** Give the FFI object. Load the library at the first call. */
    public static function ffi(): \FFI
    {
        if (self::$ffi !== null) {
            return self::$ffi;
        }
        if (!extension_loaded('ffi')) {
            throw new ParaxialException(
                ErrorKind::LibraryNotFound,
                'LIBRARY_NOT_FOUND: the PHP extension ffi is not loaded',
            );
        }
        $declarations = file_get_contents(__DIR__ . '/declarations.h');
        $tried = [];
        foreach (self::candidates() as [$label, $path]) {
            if ($path === null) {
                $tried[] = $label;
                continue;
            }
            try {
                self::$ffi = \FFI::cdef((string) $declarations, $path);
                return self::$ffi;
            } catch (\FFI\Exception $e) {
                $tried[] = $label . ' (' . $path . '): ' . $e->getMessage();
            }
        }
        throw new ParaxialException(
            ErrorKind::LibraryNotFound,
            'LIBRARY_NOT_FOUND: the library was not loaded. Tried: ' . implode('; ', $tried),
        );
    }

    /**
     * Give the places to try, in order.
     *
     * @return list<array{string, ?string}>
     */
    private static function candidates(): array
    {
        $found = [];
        $env = getenv('RICEMATH_PARAXIAL_LIB');
        if ($env === false || $env === '') {
            $found[] = ['RICEMATH_PARAXIAL_LIB is not set', null];
        } else {
            $found[] = ['RICEMATH_PARAXIAL_LIB', $env];
        }
        $local = dirname(__DIR__) . '/lib/' . self::LIBRARY;
        if (is_file($local)) {
            $found[] = ['php/lib/', $local];
        } else {
            $found[] = ['php/lib/ has no ' . self::LIBRARY, null];
        }
        $found[] = ['system search', self::LIBRARY];
        return $found;
    }

    /** Throw a ParaxialException when a status code is not zero. */
    public static function check(\FFI $f, int $code, \FFI\CData $d): void
    {
        if ($code === 0) {
            return;
        }
        $kind = ErrorKind::fromCode($f->rm_paraxial_error_kind($code));
        $set = (int) $d->set;
        $field = \FFI::string($d->field);
        $reason = \FFI::string($d->reason);
        $position = intdiv($code, 256) - 1;
        $text = $kind->value . ($field !== '' ? ' ' . $field : '') . ($reason !== '' ? ': ' . $reason : '');
        throw new ParaxialException(
            $kind,
            $text,
            $field,
            $reason,
            $position >= 0 ? $position : null,
            ($set & 1) !== 0 ? (int) $d->expected : null,
            ($set & 2) !== 0 ? (int) $d->found : null,
            ($set & 4) !== 0 ? (int) $d->index : null,
            ($set & 8) !== 0 ? (float) $d->expected_value : null,
            ($set & 16) !== 0 ? (float) $d->found_value : null,
        );
    }

    /** Check that a whole number fits the C type. */
    public static function int(string $ctype, int $value, string $name): int
    {
        [$low, $high] = $ctype === 'uint32_t' ? [0, 4294967295] : [-2147483648, 2147483647];
        if ($value < $low || $value > $high) {
            throw new ParaxialException(
                ErrorKind::InvalidInput,
                "INVALID_INPUT $name: out of range",
                $name,
                'out of range',
            );
        }
        return $value;
    }

    /**
     * Make a C array of numbers. A count of null allows any length.
     *
     * @param array<int|float> $values
     */
    public static function floats(\FFI $f, string $ctype, array $values, string $name, ?int $count = null): \FFI\CData
    {
        $values = array_values($values);
        if ($count !== null && count($values) !== $count) {
            throw new ParaxialException(
                ErrorKind::InvalidInput,
                "INVALID_INPUT $name: needs $count numbers",
                $name,
                "needs $count numbers",
            );
        }
        $array = $f->new($ctype . '[' . max(1, count($values)) . ']');
        foreach ($values as $i => $v) {
            $array[$i] = $v;
        }
        return $array;
    }

    /**
     * Make a C array of squares from rows, in row order.
     *
     * @param array<array<int|float>> $rows
     */
    public static function matrix(\FFI $f, string $ctype, array $rows, int $size): \FFI\CData
    {
        $rows = array_values($rows);
        $flat = [];
        foreach ($rows as $row) {
            $flat = array_merge($flat, array_values($row));
        }
        if (count($rows) !== $size || count($flat) !== $size * $size) {
            throw new ParaxialException(
                ErrorKind::InvalidInput,
                "INVALID_INPUT corr: needs a $size by $size matrix",
                'corr',
                "needs a $size by $size matrix",
            );
        }
        return self::floats($f, $ctype, $flat, 'corr');
    }

    /**
     * Make a C array of structures.
     *
     * @param array<object> $items
     */
    public static function structs(\FFI $f, string $ctype, array $items): \FFI\CData
    {
        $items = array_values($items);
        $array = $f->new($ctype . '[' . max(1, count($items)) . ']');
        foreach ($items as $i => $item) {
            $item->into($array[$i]);
        }
        return $array;
    }

    /**
     * Read a matrix of rows from C data.
     *
     * @return list<list<float>>
     */
    public static function rows(\FFI\CData $data, int $rows, int $cols): array
    {
        $out = [];
        for ($r = 0; $r < $rows; $r++) {
            $row = [];
            for ($c = 0; $c < $cols; $c++) {
                $row[] = (float) $data[$r * $cols + $c];
            }
            $out[] = $row;
        }
        return $out;
    }
}
