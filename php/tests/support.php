<?php

declare(strict_types=1);

// Helpers of the test programs. A failure is collected and printed at the end.

error_reporting(E_ALL);
ini_set('display_errors', '1');
set_error_handler(static function (int $no, string $message, string $file, int $line): bool {
    throw new ErrorException($message, 0, $no, $file, $line);
});

require_once dirname(__DIR__) . '/src/autoload.php';

const REPO = __DIR__ . '/../..';

/** @var array{checks: int, failures: list<string>} $T */
$T = ['checks' => 0, 'failures' => []];

function t_check(bool $ok, string $message): void
{
    global $T;
    $T['checks']++;
    if (!$ok) {
        $T['failures'][] = $message;
    }
}

function t_finish(string $name): never
{
    global $T;
    foreach (array_slice($T['failures'], 0, 40) as $f) {
        fwrite(STDERR, "$name: FAIL $f\n");
    }
    echo "$name: {$T['checks']} checks, " . count($T['failures']) . " failures\n";
    exit($T['failures'] === [] ? 0 : 1);
}

function t_camel(string $snake): string
{
    $parts = explode('_', $snake);
    return $parts[0] . implode('', array_map('ucfirst', array_slice($parts, 1)));
}

function t_number(string $text): float
{
    return match ($text) {
        'inf', '+inf', 'Infinity' => INF,
        '-inf', '-Infinity' => -INF,
        'nan', 'NaN' => NAN,
        default => (float) $text,
    };
}

/** @return list<float> */
function t_numbers(string $text): array
{
    if ($text === '-' || $text === '') {
        return [];
    }
    return array_map('t_number', explode(';', $text));
}

/** @return list<string> the data lines of a table file, with no comment lines */
function t_lines(string $relative): array
{
    $text = file_get_contents(REPO . '/' . $relative);
    if ($text === false) {
        throw new RuntimeException("cannot read $relative");
    }
    $out = [];
    foreach (explode("\n", $text) as $line) {
        if ($line !== '' && $line[0] !== '#') {
            $out[] = $line;
        }
    }
    return $out;
}

/**
 * Call a function of the catalog with the flat numbers of a data row.
 *
 * @param array<string, mixed> $entry
 * @param list<float> $a
 * @return list<float>
 */
function t_call(string $name, array $entry, array $a, bool $f32): array
{
    $ns = 'RiceMath\\Paraxial\\';
    $args = [];
    $at = 0;
    if ($name === 'system_seidel') {
        $n = intdiv(count($a) - 4, 3);
        $args = [array_slice($a, 0, $n), array_slice($a, $n, $n + 1), array_slice($a, 2 * $n + 1, $n - 1)];
        $at = 3 * $n;
    }
    foreach (array_slice($entry['p'], count($args)) as $spec) {
        if ($spec === 'f') {
            $args[] = $a[$at++];
        } elseif ($spec === 'i') {
            $args[] = (int) $a[$at++];
        } else {
            [$kind, $class, $size] = explode(':', $spec);
            $class = $ns . $class;
            $count = $kind === 'A' ? intdiv(count($a) - $at, (int) $size) : 1;
            $items = [];
            for ($k = 0; $k < $count; $k++) {
                $items[] = new $class(...array_slice($a, $at, (int) $size));
                $at += (int) $size;
            }
            $args[] = $kind === 'A' ? $items : $items[0];
        }
    }
    $method = $entry['m'] . ($f32 ? 'F32' : '');
    $result = ($ns . 'Paraxial')::$method(...$args);
    if (!is_object($result)) {
        return [(float) $result];
    }
    $out = [];
    foreach ($entry['r'] as $field) {
        $out[] = (float) $result->{t_camel($field)};
    }
    return $out;
}

/** Run another PHP program with the library and give its output and status. @return array{string, int} */
function t_run(string $file, array $env = []): array
{
    $cmd = [PHP_BINARY, '-d', 'ffi.enable=1', '-d', 'display_errors=1', $file];
    $proc = proc_open($cmd, [1 => ['pipe', 'w'], 2 => ['pipe', 'w']], $pipes, null, $env + getenv());
    if (!is_resource($proc)) {
        throw new RuntimeException('cannot start php');
    }
    $out = (string) stream_get_contents($pipes[1]) . (string) stream_get_contents($pipes[2]);
    return [$out, proc_close($proc)];
}
