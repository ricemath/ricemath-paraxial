<?php

declare(strict_types=1);

// Each function of the C headers needs a call in the wrapper, or a line in not-in-this-package.tsv.

require __DIR__ . '/support.php';

$names = [];
foreach (glob(REPO . '/capi/include/*.h') ?: [] as $header) {
    foreach (explode("\n", (string) file_get_contents($header)) as $line) {
        if (preg_match('/^(?:int32_t|const char \*)\s*(rm_paraxial_\w+)\(/', $line, $m)) {
            $names[$m[1]] = true;
        }
    }
}
t_check($names !== [], 'no function was found in the C headers');

$wrapper = '';
foreach (glob(REPO . '/php/src/Paraxial*.php') ?: [] as $file) {
    $wrapper .= (string) file_get_contents($file);
}
$excluded = [];
foreach (t_lines('php/not-in-this-package.tsv') as $line) {
    $cols = explode("\t", $line);
    t_check(count($cols) === 2 && trim($cols[1]) !== '', "not-in-this-package.tsv needs a reason: $line");
    $excluded[$cols[0]] = true;
    t_check(isset($names[$cols[0]]), "not-in-this-package.tsv names a function that is not in the headers: {$cols[0]}");
}
$called = 0;
foreach (array_keys($names) as $name) {
    $has = str_contains($wrapper, '$f->' . $name . '(');
    $called += $has ? 1 : 0;
    t_check($has || isset($excluded[$name]), "no PHP call and no line in not-in-this-package.tsv for $name");
}
echo "coverage: $called functions have a call, " . count($excluded) . " are excluded\n";
t_finish('coverage');
