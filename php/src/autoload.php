<?php

declare(strict_types=1);

spl_autoload_register(static function (string $class): void {
    $prefix = 'RiceMath\\Paraxial\\';
    if (!str_starts_with($class, $prefix)) {
        return;
    }
    $name = substr($class, strlen($prefix));
    $file = __DIR__ . '/' . $name . '.php';
    if (is_file($file)) {
        require $file;
        return;
    }
    // The generated value classes share one file.
    require_once __DIR__ . '/Types.php';
});
