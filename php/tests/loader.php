<?php

declare(strict_types=1);

// The loader order: RICEMATH_PARAXIAL_LIB, then php/lib/, then the system search.

require __DIR__ . '/support.php';

$probe = sys_get_temp_dir() . '/paraxial_loader_probe_' . getmypid() . '.php';
$code = '<?php require ' . var_export(dirname(__DIR__) . '/src/autoload.php', true) . ';'
    . 'try { echo RiceMath\\Paraxial\\Paraxial::version(); }'
    . ' catch (RiceMath\\Paraxial\\ParaxialException $e) { echo $e->kind->value, "|", $e->getMessage(); }';
file_put_contents($probe, $code);

$good = getenv('RICEMATH_PARAXIAL_LIB');
t_check($good !== false && is_file($good), 'RICEMATH_PARAXIAL_LIB must name the built library');
[$out] = t_run($probe, ['RICEMATH_PARAXIAL_LIB' => (string) $good]);
t_check(preg_match('/^\d+\.\d+\.\d+/', $out) === 1, "the variable loads the library: $out");

[$out] = t_run($probe, ['RICEMATH_PARAXIAL_LIB' => '/nonexistent/libricemath_paraxial_capi.so']);
t_check(str_starts_with($out, 'LIBRARY_NOT_FOUND|'), "a wrong path is an error: $out");
t_check(str_contains($out, '/nonexistent/libricemath_paraxial_capi.so'), 'the error names the variable path');
t_check(str_contains($out, 'php/lib/'), 'the error names php/lib/');
t_check(str_contains($out, 'system search'), 'the error names the system search');

[$out] = t_run($probe, ['RICEMATH_PARAXIAL_LIB' => '']);
t_check(str_contains($out, 'RICEMATH_PARAXIAL_LIB is not set'), "an unset variable is named: $out");
unlink($probe);
t_finish('loader');
