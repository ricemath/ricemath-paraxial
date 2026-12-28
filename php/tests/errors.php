<?php

declare(strict_types=1);

require __DIR__ . '/support.php';

use RiceMath\Paraxial\ErrorKind;
use RiceMath\Paraxial\Measured;
use RiceMath\Paraxial\Paraxial;
use RiceMath\Paraxial\ParaxialException;
use RiceMath\Paraxial\ParaxialUncertain;
use RiceMath\Paraxial\RayMatrix;

try {
    Paraxial::propagation(NAN);
    t_check(false, 'NaN is rejected');
} catch (ParaxialException $e) {
    t_check($e->kind === ErrorKind::InvalidInput, 'kind');
    t_check($e->field === 'distance', 'field ' . $e->field);
    t_check($e->reason !== '', 'reason');
    t_check($e->position === 0, 'position');
    t_check($e->getMessage() === 'INVALID_INPUT distance: must be finite', $e->getMessage());
}
try {
    Paraxial::matrixPower(new RayMatrix(1.0, 0.0, 0.0, 1.0), -1);
    t_check(false, 'a negative power is rejected');
} catch (ParaxialException $e) {
    t_check($e->kind === ErrorKind::InvalidInput && $e->field === 'n', 'range of a whole number');
}
$identity = Paraxial::systemMatrix([]);
t_check($identity->a === 1.0 && $identity->d === 1.0, 'an empty system is the identity');
try {
    ParaxialUncertain::thinLensPropagate([0.1, 0.2], [0.001, 0.001]);
    t_check(false, 'a wrong count is rejected');
} catch (ParaxialException $e) {
    t_check($e->field === 'values', 'count of values');
}
try {
    ParaxialUncertain::thinLensU(new Measured(NAN, 0.0));
    t_check(false, 'a NaN measured value is rejected');
} catch (ParaxialException $e) {
    t_check($e->kind === ErrorKind::InvalidInput, 'measured kind');
}
$r = ParaxialUncertain::thinLensU(new Measured(0.1, 0.001));
t_check($r->c->note === 0 && $r->c->stdDev > 0.0, 'the standard deviation of a measured result');
t_check(ParaxialUncertain::noteText(0) !== '' , 'note text');
$g = null;
$p = ParaxialUncertain::thinLensPropagate([0.1], [0.001], null, $g);
t_check(is_array($g) && count($g) === 4 && abs($p->c->value + 10.0) < 1e-9, 'gradient');
t_check(Paraxial::errorKindName(1) === 'invalid_input' || Paraxial::errorKindName(1) !== '', 'kind name');
t_check(Paraxial::version() !== '', 'version');
t_finish('errors');
