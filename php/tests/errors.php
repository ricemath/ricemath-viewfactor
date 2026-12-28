<?php

declare(strict_types=1);

// Errors, the array and struct calls, and the uncertain calls.

require __DIR__ . '/check.php';

use RiceMath\Viewfactor\ErrorKind;
use RiceMath\Viewfactor\Measured;
use RiceMath\Viewfactor\ViewFactor;
use RiceMath\Viewfactor\ViewFactorException;
use RiceMath\Viewfactor\ViewFactorUncertain;

function caught(callable $call): ?ViewFactorException
{
    try {
        $call();
    } catch (ViewFactorException $e) {
        return $e;
    }
    return null;
}

// An error has the kind and the fields of the C error detail.
$e = caught(static fn () => ViewFactor::parallelRectangles(-1.0, 1.0, 1.0));
ok($e !== null && $e->kind === ErrorKind::InvalidInput, 'negative side: InvalidInput');
ok($e !== null && $e->field === 'a' && $e->reason !== '' && $e->position === 0, 'field, reason and position');
$e = caught(static fn () => ViewFactor::parallelRectangles(1.0, NAN, 1.0));
ok($e !== null && $e->position === 1 && $e->field === 'b', 'NaN in the second input');
$e = caught(static fn () => ViewFactor::reciprocity(0.5, 3.0, 1.0e-6));
ok($e !== null && $e->kind === ErrorKind::NoValue, 'no value');
$e = caught(static fn () => ViewFactor::parallelRectanglesF32(-1.0, 1.0, 1.0));
ok($e !== null && $e->kind === ErrorKind::InvalidInput, 'float form gives the same kind');

// Plain values.
ok(abs(ViewFactor::parallelRectangles(1.0, 1.0, 1.0) - 0.199825) < 1e-6, 'parallel rectangles');
ok(abs(ViewFactor::parallelRectanglesF32(1.0, 1.0, 1.0) - 0.199825) < 1e-6, 'parallel rectangles, float');
ok(str_starts_with(ViewFactor::version(), '0.'), 'version text: ' . ViewFactor::version());
ok(abs(ViewFactor::summationRemainder([0.2, 0.3]) - 0.5) < 1e-12, 'summation remainder');
$rect1 = [0.0, 1.0, 0.0, 1.0];
$rect2 = [0.0, 1.0, 0.0, 1.0];
ok(ViewFactor::parallelRectanglesOffset($rect1, $rect2, 1.0) > 0.0, 'rectangles with offset (struct pointers)');
ok(ViewFactor::shieldedPlatesExchange(0.8, 0.8, 0.1, 2) > 0.0, 'shielded plates (integer argument)');

// Arrays in and out.
$a = [0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 0.0];
$b = [0.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0, 1.0, 0.0, 0.0, 1.0];
$p = ViewFactor::polygonViewFactor($a, $b, 1.0e-6, 1.0e-6, 12, 20000);
ok(count($p) === 5 && abs($p[0] - 0.199825) < 1e-3, 'polygon view factor: ' . implode(' ', $p));
$q = ViewFactor::grayEnclosureHeatFlows(2, [0.0, 1.0, 1.0, 0.0], [1.0, 1.0], [1.0, 1.0], [2.0, 1.0]);
ok(count($q) === 2 && abs($q[0] + $q[1]) < 1e-9 && $q[0] > 0.0, 'gray enclosure: ' . implode(' ', $q));
$tri = ViewFactor::sphereToTriangle([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]);
ok($tri > 0.0 && $tri <= 1.0, "triangle call: $tri");

// Uncertain calls.
$m = ViewFactorUncertain::parallelRectangles(new Measured(1.0, 0.01), new Measured(1.0, 0.01), new Measured(1.0, 0.01));
ok($m->stdDev > 0.0 && abs($m->value - ViewFactor::parallelRectangles(1.0, 1.0, 1.0)) < 1e-15, 'measured value and std dev');
ok($m->note === 0 && $m->noteText === null, 'no note');
$e = caught(static fn () => ViewFactorUncertain::parallelRectangles(new Measured(1.0, -1.0), new Measured(1.0), new Measured(1.0)));
ok($e !== null && $e->field === 'std_dev', 'negative standard deviation');
$r = ViewFactorUncertain::parallelRectanglesPropagate([1.0, 1.0, 1.0], [0.01, 0.01, 0.01], null, true);
ok(abs($r->stdDev - $m->stdDev) < 1e-12 && $r->gradient !== null && count($r->gradient) === 3, 'propagate with gradient');
$r = ViewFactorUncertain::parallelRectanglesPropagateF32([1.0, 1.0, 1.0], [0.01, 0.01, 0.01]);
ok($r->gradient === null, 'propagate without gradient');
$corr = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];
$r2 = ViewFactorUncertain::parallelRectanglesPropagate([1.0, 1.0, 1.0], [0.01, 0.01, 0.01], null);
$r3 = ViewFactorUncertain::parallelRectanglesPropagate([1.0, 1.0, 1.0], [0.01, 0.01, 0.01], $corr);
ok(abs($r2->stdDev - $r3->stdDev) < 1e-15, 'identity matrix equals no matrix');
$mr = ViewFactorUncertain::parallelRectanglesOffset(
    array_map(static fn (float $x): Measured => Measured::exact($x), $rect1),
    array_map(static fn (float $x): Measured => Measured::exact($x), $rect2),
    new Measured(1.0, 0.0),
);
ok($mr->value > 0.0, 'measured rectangles');
done('errors');
