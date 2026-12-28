<?php

declare(strict_types=1);

// The page: each example runs and gives the output that the page shows; each call is on the page.

require __DIR__ . '/support.php';

$page = (string) file_get_contents(REPO . '/php/README.md');
t_check(!str_contains($page, '<!-- package: in preparation -->'), 'the page still says in preparation');

preg_match_all('/```php\n(.*?)```\n\s*```text\n(.*?)```/s', $page, $m, PREG_SET_ORDER);
t_check(count($m) >= 2, 'the page needs the example and the error example, each with its output');
foreach ($m as $i => $block) {
    $file = sys_get_temp_dir() . '/paraxial_page_' . getmypid() . "_$i.php";
    $source = str_replace("require __DIR__ . '/vendor/autoload.php';", "require '" . REPO . "/php/src/autoload.php';", $block[1]);
    file_put_contents($file, $source);
    [$out, $status] = t_run($file);
    unlink($file);
    t_check($status === 0, "example $i exit status $status: $out");
    t_check(trim($out) === trim($block[2]), "example $i output differs: $out");
}

$wrapper = '';
foreach (glob(REPO . '/php/src/Paraxial*.php') ?: [] as $file) {
    $wrapper .= (string) file_get_contents($file);
}
preg_match_all('/public static function (\w+)\(/', $wrapper, $f);
foreach ($f[1] as $method) {
    t_check(str_contains($page, '`' . $method . '`'), "the page has no line for $method");
}
t_finish('page');
