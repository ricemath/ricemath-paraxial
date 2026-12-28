<?php

declare(strict_types=1);

// Replay the data rows that the Java tests replay, with the same tolerances.

require __DIR__ . '/support.php';

use RiceMath\Paraxial\ErrorKind;
use RiceMath\Paraxial\Paraxial;
use RiceMath\Paraxial\ParaxialException;

$catalog = require __DIR__ . '/catalog.php';
$seen = [];

foreach ([false, true] as $f32) {
    $file = $f32 ? 'tests/fixtures/values_f32.tsv' : 'tests/fixtures/values.tsv';
    $eps = $f32 ? 2.0 ** -23 : 2.0 ** -52;
    $header = true;
    foreach (t_lines($file) as $line) {
        if ($header) {
            $header = false;
            continue;
        }
        $c = explode("\t", $line);
        $name = $c[0];
        $seen[$name] = true;
        $at = "$file $name {$c[1]} args={$c[2]}";
        if (!isset($catalog[$name])) {
            t_check(false, "$file: unknown function $name");
            continue;
        }
        $entry = $catalog[$name];
        $y = null;
        $error = null;
        try {
            $y = t_call($name, $entry, t_numbers($c[2]), $f32);
        } catch (ParaxialException $e) {
            $error = $e;
        }
        if ($c[3] !== '-') {
            if ($error === null) {
                t_check(false, "$at expected error {$c[3]}");
            } elseif ($c[3] === 'NoValue') {
                t_check($error->kind === ErrorKind::NoValue, "$at expected NoValue, got {$error->getMessage()}");
            } else {
                $want = substr($c[3], strpos($c[3], ':') + 1);
                t_check($error->kind === ErrorKind::InvalidInput && $error->field === $want, "$at expected {$c[3]}, got {$error->getMessage()}");
            }
            continue;
        }
        if ($error !== null) {
            t_check(false, "$at unexpected {$error->getMessage()}");
            continue;
        }
        $index = $c[1] === '-' ? 0 : array_search($c[1], $entry['r'], true);
        if ($index === false || !isset($y[$index])) {
            t_check(false, "$at unknown variant");
            continue;
        }
        $oracle = t_number($c[4]);
        $bound = (float) $c[7] * $eps * t_number($c[6]);
        $got = $y[$index];
        t_check(abs($got - $oracle) <= $bound, "$at got $got oracle $oracle bound $bound");
        if ($c[8] !== '-') {
            $x = t_numbers($c[8])[0];
            t_check(abs($got - $x) <= $bound + abs($x - $oracle), "$at got $got route X $x");
        }
    }
}
t_check(count($seen) >= 25, 'functions replayed: ' . count($seen));

// The mode functions: the same rows and bound as the Java test.
$rows = 0;
foreach (t_lines('tests/data/modes.tsv') as $line) {
    $f = explode("\t", $line);
    if (!isset($catalog[$f[0]])) {
        t_check(false, "unknown function {$f[0]}");
        continue;
    }
    $a = t_numbers($f[1]);
    $re = t_call($f[0], $catalog[$f[0]], $a, false);
    $bound = 256 * 2.0 ** -52 * t_number($f[6]);
    $im = $re[1] ?? 0.0;
    t_check(abs($re[0] - t_number($f[2])) <= $bound && abs($im - t_number($f[3])) <= $bound, $line);
    $seen[$f[0]] = true;
    $rows++;
}
t_check($rows >= 300, "mode rows replayed: $rows");
$d = Paraxial::hermiteGaussAmplitude(0, 0, 0.0, 0.0, 0.0, 0.001, 1e-6, 1.0);
$s = Paraxial::hermiteGaussAmplitudeF32(0, 0, 0.0, 0.0, 0.0, 0.001, 1e-6, 1.0);
t_check(abs($s->re - $d->re) < 1e-3 * $d->re && $s->im === 0.0, 'the float form gives the double value');
try {
    Paraxial::hermiteGaussAmplitude(0, 0, 0.0, 0.0, 0.0, -1.0, 1e-6, 1.0);
    t_check(false, 'a negative waist is rejected');
} catch (ParaxialException) {
    t_check(true, 'rejected');
}

foreach (array_keys($catalog) as $name) {
    if (!isset($seen[$name])) {
        echo "no replay data: $name (the data files have no row of this function)\n";
    }
}
t_finish('replay');
