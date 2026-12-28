<?php
// DO NOT EDIT: written by tools/gen_php.py from the C headers.
declare(strict_types=1);

namespace RiceMath\Paraxial;

/** Value of the C type rm_paraxial_ray_matrix (the same class serves the float form). */
final readonly class RayMatrix
{
    public const C = 'rm_paraxial_ray_matrix';

    public function __construct(public float $a, public float $b, public float $c, public float $d)
    {
    }

    /** Read the value from C data. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            (float) $c->a,
            (float) $c->b,
            (float) $c->c,
            (float) $c->d
        );
    }

    /** Write the value into C data. */
    public function into(\FFI\CData $c): void
    {
        $c->a = $this->a;
        $c->b = $this->b;
        $c->c = $this->c;
        $c->d = $this->d;
    }

    /** Make C data that holds the value. */
    public function toC(\FFI $ffi, bool $f32 = false): \FFI\CData
    {
        $c = $ffi->new(self::C . ($f32 ? '_f32' : ''));
        $this->into($c);
        return $c;
    }
}

/** Value of the C type rm_paraxial_ray (the same class serves the float form). */
final readonly class Ray
{
    public const C = 'rm_paraxial_ray';

    public function __construct(public float $height, public float $slope)
    {
    }

    /** Read the value from C data. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            (float) $c->height,
            (float) $c->slope
        );
    }

    /** Write the value into C data. */
    public function into(\FFI\CData $c): void
    {
        $c->height = $this->height;
        $c->slope = $this->slope;
    }

    /** Make C data that holds the value. */
    public function toC(\FFI $ffi, bool $f32 = false): \FFI\CData
    {
        $c = $ffi->new(self::C . ($f32 ? '_f32' : ''));
        $this->into($c);
        return $c;
    }
}

/** Value of the C type rm_paraxial_complex (the same class serves the float form). */
final readonly class Complex
{
    public const C = 'rm_paraxial_complex';

    public function __construct(public float $re, public float $im)
    {
    }

    /** Read the value from C data. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            (float) $c->re,
            (float) $c->im
        );
    }

    /** Write the value into C data. */
    public function into(\FFI\CData $c): void
    {
        $c->re = $this->re;
        $c->im = $this->im;
    }

    /** Make C data that holds the value. */
    public function toC(\FFI $ffi, bool $f32 = false): \FFI\CData
    {
        $c = $ffi->new(self::C . ($f32 ? '_f32' : ''));
        $this->into($c);
        return $c;
    }
}

/** Value of the C type rm_paraxial_waist (the same class serves the float form). */
final readonly class Waist
{
    public const C = 'rm_paraxial_waist';

    public function __construct(public float $radius, public float $position)
    {
    }

    /** Read the value from C data. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            (float) $c->radius,
            (float) $c->position
        );
    }

    /** Write the value into C data. */
    public function into(\FFI\CData $c): void
    {
        $c->radius = $this->radius;
        $c->position = $this->position;
    }

    /** Make C data that holds the value. */
    public function toC(\FFI $ffi, bool $f32 = false): \FFI\CData
    {
        $c = $ffi->new(self::C . ($f32 ? '_f32' : ''));
        $this->into($c);
        return $c;
    }
}

/** Value of the C type rm_paraxial_image (the same class serves the float form). */
final readonly class Image
{
    public const C = 'rm_paraxial_image';

    public function __construct(public float $distance, public float $magnification)
    {
    }

    /** Read the value from C data. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            (float) $c->distance,
            (float) $c->magnification
        );
    }

    /** Write the value into C data. */
    public function into(\FFI\CData $c): void
    {
        $c->distance = $this->distance;
        $c->magnification = $this->magnification;
    }

    /** Make C data that holds the value. */
    public function toC(\FFI $ffi, bool $f32 = false): \FFI\CData
    {
        $c = $ffi->new(self::C . ($f32 ? '_f32' : ''));
        $this->into($c);
        return $c;
    }
}

/** Value of the C type rm_paraxial_cardinal_points_result (the same class serves the float form). */
final readonly class CardinalPointsResult
{
    public const C = 'rm_paraxial_cardinal_points_result';

    public function __construct(public float $power, public float $frontFocalPoint, public float $backFocalPoint, public float $frontPrincipalPoint, public float $backPrincipalPoint, public float $frontNodalPoint, public float $backNodalPoint)
    {
    }

    /** Read the value from C data. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            (float) $c->power,
            (float) $c->front_focal_point,
            (float) $c->back_focal_point,
            (float) $c->front_principal_point,
            (float) $c->back_principal_point,
            (float) $c->front_nodal_point,
            (float) $c->back_nodal_point
        );
    }

    /** Write the value into C data. */
    public function into(\FFI\CData $c): void
    {
        $c->power = $this->power;
        $c->front_focal_point = $this->frontFocalPoint;
        $c->back_focal_point = $this->backFocalPoint;
        $c->front_principal_point = $this->frontPrincipalPoint;
        $c->back_principal_point = $this->backPrincipalPoint;
        $c->front_nodal_point = $this->frontNodalPoint;
        $c->back_nodal_point = $this->backNodalPoint;
    }

    /** Make C data that holds the value. */
    public function toC(\FFI $ffi, bool $f32 = false): \FFI\CData
    {
        $c = $ffi->new(self::C . ($f32 ? '_f32' : ''));
        $this->into($c);
        return $c;
    }
}

/** Value of the C type rm_paraxial_seidel_sums (the same class serves the float form). */
final readonly class SeidelSums
{
    public const C = 'rm_paraxial_seidel_sums';

    public function __construct(public float $spherical, public float $coma, public float $astigmatism, public float $petzval, public float $distortion)
    {
    }

    /** Read the value from C data. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            (float) $c->spherical,
            (float) $c->coma,
            (float) $c->astigmatism,
            (float) $c->petzval,
            (float) $c->distortion
        );
    }

    /** Write the value into C data. */
    public function into(\FFI\CData $c): void
    {
        $c->spherical = $this->spherical;
        $c->coma = $this->coma;
        $c->astigmatism = $this->astigmatism;
        $c->petzval = $this->petzval;
        $c->distortion = $this->distortion;
    }

    /** Make C data that holds the value. */
    public function toC(\FFI $ffi, bool $f32 = false): \FFI\CData
    {
        $c = $ffi->new(self::C . ($f32 ? '_f32' : ''));
        $this->into($c);
        return $c;
    }
}

/** Value of the C type rm_measured (the same class serves the float form). */
final readonly class Measured
{
    public const C = 'rm_measured';

    public function __construct(public float $value, public float $stdDev)
    {
    }

    /** Read the value from C data. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            (float) $c->value,
            (float) $c->std_dev
        );
    }

    /** Write the value into C data. */
    public function into(\FFI\CData $c): void
    {
        $c->value = $this->value;
        $c->std_dev = $this->stdDev;
    }

    /** Make C data that holds the value. */
    public function toC(\FFI $ffi, bool $f32 = false): \FFI\CData
    {
        $c = $ffi->new(self::C . ($f32 ? '_f32' : ''));
        $this->into($c);
        return $c;
    }
}

/** Value of the C type rm_measured_out (the same class serves the float form). */
final readonly class MeasuredOut
{
    public const C = 'rm_measured_out';

    public function __construct(public float $value, public float $stdDev, public int $note)
    {
    }

    /** Read the value from C data. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            (float) $c->value,
            (float) $c->std_dev,
            (int) $c->note
        );
    }

    /** Write the value into C data. */
    public function into(\FFI\CData $c): void
    {
        $c->value = $this->value;
        $c->std_dev = $this->stdDev;
        $c->note = $this->note;
    }

    /** Make C data that holds the value. */
    public function toC(\FFI $ffi, bool $f32 = false): \FFI\CData
    {
        $c = $ffi->new(self::C . ($f32 ? '_f32' : ''));
        $this->into($c);
        return $c;
    }
}

/** Value of the C type rm_paraxial_measured_ray_matrix (the same class serves the float form). */
final readonly class MeasuredRayMatrix
{
    public const C = 'rm_paraxial_measured_ray_matrix';

    public function __construct(public Measured $a, public Measured $b, public Measured $c, public Measured $d)
    {
    }

    /** Read the value from C data. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            Measured::fromC($c->a),
            Measured::fromC($c->b),
            Measured::fromC($c->c),
            Measured::fromC($c->d)
        );
    }

    /** Write the value into C data. */
    public function into(\FFI\CData $c): void
    {
        $this->a->into($c->a);
        $this->b->into($c->b);
        $this->c->into($c->c);
        $this->d->into($c->d);
    }

    /** Make C data that holds the value. */
    public function toC(\FFI $ffi, bool $f32 = false): \FFI\CData
    {
        $c = $ffi->new(self::C . ($f32 ? '_f32' : ''));
        $this->into($c);
        return $c;
    }
}

/** Value of the C type rm_paraxial_measured_complex (the same class serves the float form). */
final readonly class MeasuredComplex
{
    public const C = 'rm_paraxial_measured_complex';

    public function __construct(public Measured $re, public Measured $im)
    {
    }

    /** Read the value from C data. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            Measured::fromC($c->re),
            Measured::fromC($c->im)
        );
    }

    /** Write the value into C data. */
    public function into(\FFI\CData $c): void
    {
        $this->re->into($c->re);
        $this->im->into($c->im);
    }

    /** Make C data that holds the value. */
    public function toC(\FFI $ffi, bool $f32 = false): \FFI\CData
    {
        $c = $ffi->new(self::C . ($f32 ? '_f32' : ''));
        $this->into($c);
        return $c;
    }
}

/** Value of the C type rm_paraxial_measured_ray (the same class serves the float form). */
final readonly class MeasuredRay
{
    public const C = 'rm_paraxial_measured_ray';

    public function __construct(public Measured $height, public Measured $slope)
    {
    }

    /** Read the value from C data. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            Measured::fromC($c->height),
            Measured::fromC($c->slope)
        );
    }

    /** Write the value into C data. */
    public function into(\FFI\CData $c): void
    {
        $this->height->into($c->height);
        $this->slope->into($c->slope);
    }

    /** Make C data that holds the value. */
    public function toC(\FFI $ffi, bool $f32 = false): \FFI\CData
    {
        $c = $ffi->new(self::C . ($f32 ? '_f32' : ''));
        $this->into($c);
        return $c;
    }
}

/** Value of the C type rm_paraxial_measured_waist (the same class serves the float form). */
final readonly class MeasuredWaist
{
    public const C = 'rm_paraxial_measured_waist';

    public function __construct(public Measured $radius, public Measured $position)
    {
    }

    /** Read the value from C data. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            Measured::fromC($c->radius),
            Measured::fromC($c->position)
        );
    }

    /** Write the value into C data. */
    public function into(\FFI\CData $c): void
    {
        $this->radius->into($c->radius);
        $this->position->into($c->position);
    }

    /** Make C data that holds the value. */
    public function toC(\FFI $ffi, bool $f32 = false): \FFI\CData
    {
        $c = $ffi->new(self::C . ($f32 ? '_f32' : ''));
        $this->into($c);
        return $c;
    }
}

/** Value of the C type rm_paraxial_measured_seidel_sums (the same class serves the float form). */
final readonly class MeasuredSeidelSums
{
    public const C = 'rm_paraxial_measured_seidel_sums';

    public function __construct(public Measured $spherical, public Measured $coma, public Measured $astigmatism, public Measured $petzval, public Measured $distortion)
    {
    }

    /** Read the value from C data. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            Measured::fromC($c->spherical),
            Measured::fromC($c->coma),
            Measured::fromC($c->astigmatism),
            Measured::fromC($c->petzval),
            Measured::fromC($c->distortion)
        );
    }

    /** Write the value into C data. */
    public function into(\FFI\CData $c): void
    {
        $this->spherical->into($c->spherical);
        $this->coma->into($c->coma);
        $this->astigmatism->into($c->astigmatism);
        $this->petzval->into($c->petzval);
        $this->distortion->into($c->distortion);
    }

    /** Make C data that holds the value. */
    public function toC(\FFI $ffi, bool $f32 = false): \FFI\CData
    {
        $c = $ffi->new(self::C . ($f32 ? '_f32' : ''));
        $this->into($c);
        return $c;
    }
}

/** Value of the C type rm_paraxial_measured_out_ray_matrix (the same class serves the float form). */
final readonly class MeasuredOutRayMatrix
{
    public const C = 'rm_paraxial_measured_out_ray_matrix';

    public function __construct(public MeasuredOut $a, public MeasuredOut $b, public MeasuredOut $c, public MeasuredOut $d)
    {
    }

    /** Read the value from C data. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            MeasuredOut::fromC($c->a),
            MeasuredOut::fromC($c->b),
            MeasuredOut::fromC($c->c),
            MeasuredOut::fromC($c->d)
        );
    }

    /** Write the value into C data. */
    public function into(\FFI\CData $c): void
    {
        $this->a->into($c->a);
        $this->b->into($c->b);
        $this->c->into($c->c);
        $this->d->into($c->d);
    }

    /** Make C data that holds the value. */
    public function toC(\FFI $ffi, bool $f32 = false): \FFI\CData
    {
        $c = $ffi->new(self::C . ($f32 ? '_f32' : ''));
        $this->into($c);
        return $c;
    }
}

/** Value of the C type rm_paraxial_measured_out_complex (the same class serves the float form). */
final readonly class MeasuredOutComplex
{
    public const C = 'rm_paraxial_measured_out_complex';

    public function __construct(public MeasuredOut $re, public MeasuredOut $im)
    {
    }

    /** Read the value from C data. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            MeasuredOut::fromC($c->re),
            MeasuredOut::fromC($c->im)
        );
    }

    /** Write the value into C data. */
    public function into(\FFI\CData $c): void
    {
        $this->re->into($c->re);
        $this->im->into($c->im);
    }

    /** Make C data that holds the value. */
    public function toC(\FFI $ffi, bool $f32 = false): \FFI\CData
    {
        $c = $ffi->new(self::C . ($f32 ? '_f32' : ''));
        $this->into($c);
        return $c;
    }
}

/** Value of the C type rm_paraxial_measured_out_ray (the same class serves the float form). */
final readonly class MeasuredOutRay
{
    public const C = 'rm_paraxial_measured_out_ray';

    public function __construct(public MeasuredOut $height, public MeasuredOut $slope)
    {
    }

    /** Read the value from C data. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            MeasuredOut::fromC($c->height),
            MeasuredOut::fromC($c->slope)
        );
    }

    /** Write the value into C data. */
    public function into(\FFI\CData $c): void
    {
        $this->height->into($c->height);
        $this->slope->into($c->slope);
    }

    /** Make C data that holds the value. */
    public function toC(\FFI $ffi, bool $f32 = false): \FFI\CData
    {
        $c = $ffi->new(self::C . ($f32 ? '_f32' : ''));
        $this->into($c);
        return $c;
    }
}

/** Value of the C type rm_paraxial_measured_out_waist (the same class serves the float form). */
final readonly class MeasuredOutWaist
{
    public const C = 'rm_paraxial_measured_out_waist';

    public function __construct(public MeasuredOut $radius, public MeasuredOut $position)
    {
    }

    /** Read the value from C data. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            MeasuredOut::fromC($c->radius),
            MeasuredOut::fromC($c->position)
        );
    }

    /** Write the value into C data. */
    public function into(\FFI\CData $c): void
    {
        $this->radius->into($c->radius);
        $this->position->into($c->position);
    }

    /** Make C data that holds the value. */
    public function toC(\FFI $ffi, bool $f32 = false): \FFI\CData
    {
        $c = $ffi->new(self::C . ($f32 ? '_f32' : ''));
        $this->into($c);
        return $c;
    }
}

/** Value of the C type rm_paraxial_measured_out_image (the same class serves the float form). */
final readonly class MeasuredOutImage
{
    public const C = 'rm_paraxial_measured_out_image';

    public function __construct(public MeasuredOut $distance, public MeasuredOut $magnification)
    {
    }

    /** Read the value from C data. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            MeasuredOut::fromC($c->distance),
            MeasuredOut::fromC($c->magnification)
        );
    }

    /** Write the value into C data. */
    public function into(\FFI\CData $c): void
    {
        $this->distance->into($c->distance);
        $this->magnification->into($c->magnification);
    }

    /** Make C data that holds the value. */
    public function toC(\FFI $ffi, bool $f32 = false): \FFI\CData
    {
        $c = $ffi->new(self::C . ($f32 ? '_f32' : ''));
        $this->into($c);
        return $c;
    }
}

/** Value of the C type rm_paraxial_measured_out_pair (the same class serves the float form). */
final readonly class MeasuredOutPair
{
    public const C = 'rm_paraxial_measured_out_pair';

    public function __construct(public MeasuredOut $first, public MeasuredOut $second)
    {
    }

    /** Read the value from C data. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            MeasuredOut::fromC($c->first),
            MeasuredOut::fromC($c->second)
        );
    }

    /** Write the value into C data. */
    public function into(\FFI\CData $c): void
    {
        $this->first->into($c->first);
        $this->second->into($c->second);
    }

    /** Make C data that holds the value. */
    public function toC(\FFI $ffi, bool $f32 = false): \FFI\CData
    {
        $c = $ffi->new(self::C . ($f32 ? '_f32' : ''));
        $this->into($c);
        return $c;
    }
}

/** Value of the C type rm_paraxial_measured_out_seidel_sums (the same class serves the float form). */
final readonly class MeasuredOutSeidelSums
{
    public const C = 'rm_paraxial_measured_out_seidel_sums';

    public function __construct(public MeasuredOut $spherical, public MeasuredOut $coma, public MeasuredOut $astigmatism, public MeasuredOut $petzval, public MeasuredOut $distortion)
    {
    }

    /** Read the value from C data. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            MeasuredOut::fromC($c->spherical),
            MeasuredOut::fromC($c->coma),
            MeasuredOut::fromC($c->astigmatism),
            MeasuredOut::fromC($c->petzval),
            MeasuredOut::fromC($c->distortion)
        );
    }

    /** Write the value into C data. */
    public function into(\FFI\CData $c): void
    {
        $this->spherical->into($c->spherical);
        $this->coma->into($c->coma);
        $this->astigmatism->into($c->astigmatism);
        $this->petzval->into($c->petzval);
        $this->distortion->into($c->distortion);
    }

    /** Make C data that holds the value. */
    public function toC(\FFI $ffi, bool $f32 = false): \FFI\CData
    {
        $c = $ffi->new(self::C . ($f32 ? '_f32' : ''));
        $this->into($c);
        return $c;
    }
}

/** Value of the C type rm_paraxial_measured_out_cardinal_points (the same class serves the float form). */
final readonly class MeasuredOutCardinalPoints
{
    public const C = 'rm_paraxial_measured_out_cardinal_points';

    public function __construct(public MeasuredOut $power, public MeasuredOut $frontFocalPoint, public MeasuredOut $backFocalPoint, public MeasuredOut $frontPrincipalPoint, public MeasuredOut $backPrincipalPoint, public MeasuredOut $frontNodalPoint, public MeasuredOut $backNodalPoint)
    {
    }

    /** Read the value from C data. */
    public static function fromC(\FFI\CData $c): self
    {
        return new self(
            MeasuredOut::fromC($c->power),
            MeasuredOut::fromC($c->front_focal_point),
            MeasuredOut::fromC($c->back_focal_point),
            MeasuredOut::fromC($c->front_principal_point),
            MeasuredOut::fromC($c->back_principal_point),
            MeasuredOut::fromC($c->front_nodal_point),
            MeasuredOut::fromC($c->back_nodal_point)
        );
    }

    /** Write the value into C data. */
    public function into(\FFI\CData $c): void
    {
        $this->power->into($c->power);
        $this->frontFocalPoint->into($c->front_focal_point);
        $this->backFocalPoint->into($c->back_focal_point);
        $this->frontPrincipalPoint->into($c->front_principal_point);
        $this->backPrincipalPoint->into($c->back_principal_point);
        $this->frontNodalPoint->into($c->front_nodal_point);
        $this->backNodalPoint->into($c->back_nodal_point);
    }

    /** Make C data that holds the value. */
    public function toC(\FFI $ffi, bool $f32 = false): \FFI\CData
    {
        $c = $ffi->new(self::C . ($f32 ? '_f32' : ''));
        $this->into($c);
        return $c;
    }
}

/** Result with more than one value. */
final readonly class MirrorSpotRadiiResult
{
    public function __construct(public float $mirror1, public float $mirror2)
    {
    }
}

/** Result with more than one value. */
final readonly class ModeMatchingDistancesResult
{
    public function __construct(public float $distanceIn, public float $distanceOut)
    {
    }
}

/** Result with more than one value. */
final readonly class AchromatPowersResult
{
    public function __construct(public float $power1, public float $power2)
    {
    }
}

/** Result with more than one value. */
final readonly class ModeMatchingDistancesUResult
{
    public function __construct(public MeasuredOut $distanceIn, public MeasuredOut $distanceOut)
    {
    }
}

/** Result with more than one value. */
final readonly class ModeMatchingDistancesPropagateResult
{
    public function __construct(public MeasuredOut $distanceIn, public MeasuredOut $distanceOut)
    {
    }
}

/** Result with more than one value. */
final readonly class MirrorSpotRadiiUResult
{
    public function __construct(public MeasuredOut $mirror1, public MeasuredOut $mirror2)
    {
    }
}

/** Result with more than one value. */
final readonly class MirrorSpotRadiiPropagateResult
{
    public function __construct(public MeasuredOut $mirror1, public MeasuredOut $mirror2)
    {
    }
}

/** Result with more than one value. */
final readonly class AchromatPowersUResult
{
    public function __construct(public MeasuredOut $power1, public MeasuredOut $power2)
    {
    }
}

/** Result with more than one value. */
final readonly class AchromatPowersPropagateResult
{
    public function __construct(public MeasuredOut $power1, public MeasuredOut $power2)
    {
    }
}
