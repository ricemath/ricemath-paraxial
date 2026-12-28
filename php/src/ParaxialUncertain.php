<?php
// DO NOT EDIT: written by tools/gen_php.py from the C headers.
declare(strict_types=1);

namespace RiceMath\Paraxial;

/** Static methods that call the C library. */
final class ParaxialUncertain
{
    /** Call the C function rm_paraxial_propagation_u. */
    public static function propagationU(Measured $distance): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $distanceC = $distance->toC($f, false);
        $out = $f->new('rm_paraxial_measured_out_ray_matrix');
        $code = $f->rm_paraxial_propagation_u($distanceC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_propagation_propagate. */
    public static function propagationPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 1);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 1);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 1);
        $gradC = $want ? $f->new('double[4]') : null;
        $out = $f->new('rm_paraxial_measured_out_ray_matrix');
        $code = $f->rm_paraxial_propagation_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 4, 1);
        }
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_thin_lens_u. */
    public static function thinLensU(Measured $focalLength): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $focalLengthC = $focalLength->toC($f, false);
        $out = $f->new('rm_paraxial_measured_out_ray_matrix');
        $code = $f->rm_paraxial_thin_lens_u($focalLengthC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_thin_lens_propagate. */
    public static function thinLensPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 1);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 1);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 1);
        $gradC = $want ? $f->new('double[4]') : null;
        $out = $f->new('rm_paraxial_measured_out_ray_matrix');
        $code = $f->rm_paraxial_thin_lens_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 4, 1);
        }
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_curved_mirror_u. */
    public static function curvedMirrorU(Measured $curvature): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $curvatureC = $curvature->toC($f, false);
        $out = $f->new('rm_paraxial_measured_out_ray_matrix');
        $code = $f->rm_paraxial_curved_mirror_u($curvatureC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_curved_mirror_propagate. */
    public static function curvedMirrorPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 1);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 1);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 1);
        $gradC = $want ? $f->new('double[4]') : null;
        $out = $f->new('rm_paraxial_measured_out_ray_matrix');
        $code = $f->rm_paraxial_curved_mirror_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 4, 1);
        }
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_curved_interface_u. */
    public static function curvedInterfaceU(Measured $curvature, Measured $indexBefore, Measured $indexAfter): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $curvatureC = $curvature->toC($f, false);
        $indexBeforeC = $indexBefore->toC($f, false);
        $indexAfterC = $indexAfter->toC($f, false);
        $out = $f->new('rm_paraxial_measured_out_ray_matrix');
        $code = $f->rm_paraxial_curved_interface_u($curvatureC, $indexBeforeC, $indexAfterC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_curved_interface_propagate. */
    public static function curvedInterfacePropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 3);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 3);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 3);
        $gradC = $want ? $f->new('double[12]') : null;
        $out = $f->new('rm_paraxial_measured_out_ray_matrix');
        $code = $f->rm_paraxial_curved_interface_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 4, 3);
        }
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_grin_medium_u. */
    public static function grinMediumU(Measured $length, Measured $gradient): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $lengthC = $length->toC($f, false);
        $gradientC = $gradient->toC($f, false);
        $out = $f->new('rm_paraxial_measured_out_ray_matrix');
        $code = $f->rm_paraxial_grin_medium_u($lengthC, $gradientC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_grin_medium_propagate. */
    public static function grinMediumPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 2);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 2);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 2);
        $gradC = $want ? $f->new('double[8]') : null;
        $out = $f->new('rm_paraxial_measured_out_ray_matrix');
        $code = $f->rm_paraxial_grin_medium_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 4, 2);
        }
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_real_transfer_u. */
    public static function realTransferU(Measured $distance, MeasuredRay $ray): MeasuredOutRay
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $distanceC = $distance->toC($f, false);
        $rayC = $ray->toC($f, false);
        $out = $f->new('rm_paraxial_measured_out_ray');
        $code = $f->rm_paraxial_real_transfer_u($distanceC, \FFI::addr($rayC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutRay::fromC($out);
    }

    /** Call the C function rm_paraxial_real_transfer_propagate. */
    public static function realTransferPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRay
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 3);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 3);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 3);
        $gradC = $want ? $f->new('double[6]') : null;
        $out = $f->new('rm_paraxial_measured_out_ray');
        $code = $f->rm_paraxial_real_transfer_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 2, 3);
        }
        return MeasuredOutRay::fromC($out);
    }

    /** Call the C function rm_paraxial_real_refract_u. */
    public static function realRefractU(Measured $curvature, Measured $indexBefore, Measured $indexAfter, MeasuredRay $ray): MeasuredOutRay
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $curvatureC = $curvature->toC($f, false);
        $indexBeforeC = $indexBefore->toC($f, false);
        $indexAfterC = $indexAfter->toC($f, false);
        $rayC = $ray->toC($f, false);
        $out = $f->new('rm_paraxial_measured_out_ray');
        $code = $f->rm_paraxial_real_refract_u($curvatureC, $indexBeforeC, $indexAfterC, \FFI::addr($rayC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutRay::fromC($out);
    }

    /** Call the C function rm_paraxial_real_refract_propagate. */
    public static function realRefractPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRay
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 5);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 5);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 5);
        $gradC = $want ? $f->new('double[10]') : null;
        $out = $f->new('rm_paraxial_measured_out_ray');
        $code = $f->rm_paraxial_real_refract_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 2, 5);
        }
        return MeasuredOutRay::fromC($out);
    }

    /** Call the C function rm_paraxial_rayleigh_range_u. */
    public static function rayleighRangeU(Measured $waistRadius, Measured $wavelength, Measured $index): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $waistRadiusC = $waistRadius->toC($f, false);
        $wavelengthC = $wavelength->toC($f, false);
        $indexC = $index->toC($f, false);
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_rayleigh_range_u($waistRadiusC, $wavelengthC, $indexC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_rayleigh_range_propagate. */
    public static function rayleighRangePropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 3);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 3);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 3);
        $gradC = $want ? $f->new('double[3]') : null;
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_rayleigh_range_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 3);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_beam_radius_u. */
    public static function beamRadiusU(Measured $waistRadius, Measured $rayleighRange, Measured $z): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $waistRadiusC = $waistRadius->toC($f, false);
        $rayleighRangeC = $rayleighRange->toC($f, false);
        $zC = $z->toC($f, false);
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_beam_radius_u($waistRadiusC, $rayleighRangeC, $zC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_beam_radius_propagate. */
    public static function beamRadiusPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 3);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 3);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 3);
        $gradC = $want ? $f->new('double[3]') : null;
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_beam_radius_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 3);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_wavefront_curvature_u. */
    public static function wavefrontCurvatureU(Measured $rayleighRange, Measured $z): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $rayleighRangeC = $rayleighRange->toC($f, false);
        $zC = $z->toC($f, false);
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_wavefront_curvature_u($rayleighRangeC, $zC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_wavefront_curvature_propagate. */
    public static function wavefrontCurvaturePropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 2);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 2);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 2);
        $gradC = $want ? $f->new('double[2]') : null;
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_wavefront_curvature_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 2);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_gouy_phase_u. */
    public static function gouyPhaseU(Measured $rayleighRange, Measured $z): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $rayleighRangeC = $rayleighRange->toC($f, false);
        $zC = $z->toC($f, false);
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_gouy_phase_u($rayleighRangeC, $zC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_gouy_phase_propagate. */
    public static function gouyPhasePropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 2);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 2);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 2);
        $gradC = $want ? $f->new('double[2]') : null;
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_gouy_phase_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 2);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_divergence_half_angle_u. */
    public static function divergenceHalfAngleU(Measured $waistRadius, Measured $wavelength, Measured $index): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $waistRadiusC = $waistRadius->toC($f, false);
        $wavelengthC = $wavelength->toC($f, false);
        $indexC = $index->toC($f, false);
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_divergence_half_angle_u($waistRadiusC, $wavelengthC, $indexC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_divergence_half_angle_propagate. */
    public static function divergenceHalfAnglePropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 3);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 3);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 3);
        $gradC = $want ? $f->new('double[3]') : null;
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_divergence_half_angle_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 3);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_waist_from_beam_u. */
    public static function waistFromBeamU(Measured $beamRadius, Measured $curvature, Measured $wavelength, Measured $index): MeasuredOutWaist
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $beamRadiusC = $beamRadius->toC($f, false);
        $curvatureC = $curvature->toC($f, false);
        $wavelengthC = $wavelength->toC($f, false);
        $indexC = $index->toC($f, false);
        $out = $f->new('rm_paraxial_measured_out_waist');
        $code = $f->rm_paraxial_waist_from_beam_u($beamRadiusC, $curvatureC, $wavelengthC, $indexC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutWaist::fromC($out);
    }

    /** Call the C function rm_paraxial_waist_from_beam_propagate. */
    public static function waistFromBeamPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutWaist
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 4);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 4);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 4);
        $gradC = $want ? $f->new('double[8]') : null;
        $out = $f->new('rm_paraxial_measured_out_waist');
        $code = $f->rm_paraxial_waist_from_beam_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 2, 4);
        }
        return MeasuredOutWaist::fromC($out);
    }

    /** Call the C function rm_paraxial_rayleigh_range_m2_u. */
    public static function rayleighRangeM2U(Measured $waistRadius, Measured $wavelength, Measured $index, Measured $m2): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $waistRadiusC = $waistRadius->toC($f, false);
        $wavelengthC = $wavelength->toC($f, false);
        $indexC = $index->toC($f, false);
        $m2C = $m2->toC($f, false);
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_rayleigh_range_m2_u($waistRadiusC, $wavelengthC, $indexC, $m2C, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_rayleigh_range_m2_propagate. */
    public static function rayleighRangeM2Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 4);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 4);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 4);
        $gradC = $want ? $f->new('double[4]') : null;
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_rayleigh_range_m2_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 4);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_divergence_half_angle_m2_u. */
    public static function divergenceHalfAngleM2U(Measured $waistRadius, Measured $wavelength, Measured $index, Measured $m2): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $waistRadiusC = $waistRadius->toC($f, false);
        $wavelengthC = $wavelength->toC($f, false);
        $indexC = $index->toC($f, false);
        $m2C = $m2->toC($f, false);
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_divergence_half_angle_m2_u($waistRadiusC, $wavelengthC, $indexC, $m2C, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_divergence_half_angle_m2_propagate. */
    public static function divergenceHalfAngleM2Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 4);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 4);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 4);
        $gradC = $want ? $f->new('double[4]') : null;
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_divergence_half_angle_m2_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 4);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_gouy_phase_hermite_gauss_u. */
    public static function gouyPhaseHermiteGaussU(Measured $rayleighRange, Measured $z, int $m, int $n): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $rayleighRangeC = $rayleighRange->toC($f, false);
        $zC = $z->toC($f, false);
        $m = Native::int('uint32_t', $m, 'm');
        $n = Native::int('uint32_t', $n, 'n');
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_gouy_phase_hermite_gauss_u($rayleighRangeC, $zC, $m, $n, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_gouy_phase_hermite_gauss_propagate. */
    public static function gouyPhaseHermiteGaussPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null, int $m, int $n): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 2);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 2);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 2);
        $gradC = $want ? $f->new('double[2]') : null;
        $m = Native::int('uint32_t', $m, 'm');
        $n = Native::int('uint32_t', $n, 'n');
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_gouy_phase_hermite_gauss_propagate($valuesC, $stdDevC, $corrC, $m, $n, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 2);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_gouy_phase_laguerre_gauss_u. */
    public static function gouyPhaseLaguerreGaussU(Measured $rayleighRange, Measured $z, int $p, int $l): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $rayleighRangeC = $rayleighRange->toC($f, false);
        $zC = $z->toC($f, false);
        $p = Native::int('uint32_t', $p, 'p');
        $l = Native::int('int32_t', $l, 'l');
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_gouy_phase_laguerre_gauss_u($rayleighRangeC, $zC, $p, $l, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_gouy_phase_laguerre_gauss_propagate. */
    public static function gouyPhaseLaguerreGaussPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null, int $p, int $l): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 2);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 2);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 2);
        $gradC = $want ? $f->new('double[2]') : null;
        $p = Native::int('uint32_t', $p, 'p');
        $l = Native::int('int32_t', $l, 'l');
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_gouy_phase_laguerre_gauss_propagate($valuesC, $stdDevC, $corrC, $p, $l, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 2);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_waist_after_system_u. */
    public static function waistAfterSystemU(MeasuredRayMatrix $m, MeasuredWaist $waist, Measured $wavelength, Measured $indexIn, Measured $indexOut): MeasuredOutWaist
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, false);
        $waistC = $waist->toC($f, false);
        $wavelengthC = $wavelength->toC($f, false);
        $indexInC = $indexIn->toC($f, false);
        $indexOutC = $indexOut->toC($f, false);
        $out = $f->new('rm_paraxial_measured_out_waist');
        $code = $f->rm_paraxial_waist_after_system_u(\FFI::addr($mC), \FFI::addr($waistC), $wavelengthC, $indexInC, $indexOutC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutWaist::fromC($out);
    }

    /** Call the C function rm_paraxial_waist_after_system_propagate. */
    public static function waistAfterSystemPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutWaist
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 9);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 9);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 9);
        $gradC = $want ? $f->new('double[18]') : null;
        $out = $f->new('rm_paraxial_measured_out_waist');
        $code = $f->rm_paraxial_waist_after_system_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 2, 9);
        }
        return MeasuredOutWaist::fromC($out);
    }

    /** Call the C function rm_paraxial_mode_matching_distances_u. */
    public static function modeMatchingDistancesU(Measured $waistIn, Measured $waistOut, Measured $focalLength, Measured $wavelength, Measured $index): ModeMatchingDistancesUResult
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $waistInC = $waistIn->toC($f, false);
        $waistOutC = $waistOut->toC($f, false);
        $focalLengthC = $focalLength->toC($f, false);
        $wavelengthC = $wavelength->toC($f, false);
        $indexC = $index->toC($f, false);
        $outDistanceIn = $f->new('rm_measured_out');
        $outDistanceOut = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_mode_matching_distances_u($waistInC, $waistOutC, $focalLengthC, $wavelengthC, $indexC, \FFI::addr($outDistanceIn), \FFI::addr($outDistanceOut), \FFI::addr($d));
        Native::check($f, $code, $d);
        return new ModeMatchingDistancesUResult(distanceIn: MeasuredOut::fromC($outDistanceIn), distanceOut: MeasuredOut::fromC($outDistanceOut));
    }

    /** Call the C function rm_paraxial_mode_matching_distances_propagate. */
    public static function modeMatchingDistancesPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): ModeMatchingDistancesPropagateResult
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 5);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 5);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 5);
        $gradC = $want ? $f->new('double[10]') : null;
        $outDistanceIn = $f->new('rm_measured_out');
        $outDistanceOut = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_mode_matching_distances_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($outDistanceIn), \FFI::addr($outDistanceOut), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 2, 5);
        }
        return new ModeMatchingDistancesPropagateResult(distanceIn: MeasuredOut::fromC($outDistanceIn), distanceOut: MeasuredOut::fromC($outDistanceOut));
    }

    /** Call the C function rm_paraxial_system_image_u. */
    public static function systemImageU(MeasuredRayMatrix $m, Measured $objectDistance): MeasuredOutImage
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, false);
        $objectDistanceC = $objectDistance->toC($f, false);
        $out = $f->new('rm_paraxial_measured_out_image');
        $code = $f->rm_paraxial_system_image_u(\FFI::addr($mC), $objectDistanceC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutImage::fromC($out);
    }

    /** Call the C function rm_paraxial_system_image_propagate. */
    public static function systemImagePropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutImage
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 5);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 5);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 5);
        $gradC = $want ? $f->new('double[10]') : null;
        $out = $f->new('rm_paraxial_measured_out_image');
        $code = $f->rm_paraxial_system_image_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 2, 5);
        }
        return MeasuredOutImage::fromC($out);
    }

    /** Call the C function rm_paraxial_cardinal_points_u. */
    public static function cardinalPointsU(MeasuredRayMatrix $m, Measured $indexIn, Measured $indexOut): MeasuredOutCardinalPoints
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, false);
        $indexInC = $indexIn->toC($f, false);
        $indexOutC = $indexOut->toC($f, false);
        $out = $f->new('rm_paraxial_measured_out_cardinal_points');
        $code = $f->rm_paraxial_cardinal_points_u(\FFI::addr($mC), $indexInC, $indexOutC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutCardinalPoints::fromC($out);
    }

    /** Call the C function rm_paraxial_cardinal_points_propagate. */
    public static function cardinalPointsPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutCardinalPoints
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 6);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 6);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 6);
        $gradC = $want ? $f->new('double[42]') : null;
        $out = $f->new('rm_paraxial_measured_out_cardinal_points');
        $code = $f->rm_paraxial_cardinal_points_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 7, 6);
        }
        return MeasuredOutCardinalPoints::fromC($out);
    }

    /** Call the C function rm_paraxial_matrix_from_cardinal_u. */
    public static function matrixFromCardinalU(Measured $power, Measured $frontPrincipalPoint, Measured $backPrincipalPoint, Measured $indexIn, Measured $indexOut): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $powerC = $power->toC($f, false);
        $frontPrincipalPointC = $frontPrincipalPoint->toC($f, false);
        $backPrincipalPointC = $backPrincipalPoint->toC($f, false);
        $indexInC = $indexIn->toC($f, false);
        $indexOutC = $indexOut->toC($f, false);
        $out = $f->new('rm_paraxial_measured_out_ray_matrix');
        $code = $f->rm_paraxial_matrix_from_cardinal_u($powerC, $frontPrincipalPointC, $backPrincipalPointC, $indexInC, $indexOutC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_matrix_from_cardinal_propagate. */
    public static function matrixFromCardinalPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 5);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 5);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 5);
        $gradC = $want ? $f->new('double[20]') : null;
        $out = $f->new('rm_paraxial_measured_out_ray_matrix');
        $code = $f->rm_paraxial_matrix_from_cardinal_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 4, 5);
        }
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_g_parameter_u. */
    public static function gParameterU(Measured $length, Measured $curvature): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $lengthC = $length->toC($f, false);
        $curvatureC = $curvature->toC($f, false);
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_g_parameter_u($lengthC, $curvatureC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_g_parameter_propagate. */
    public static function gParameterPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 2);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 2);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 2);
        $gradC = $want ? $f->new('double[2]') : null;
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_g_parameter_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 2);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_gouy_phase_one_pass_u. */
    public static function gouyPhaseOnePassU(Measured $length, Measured $curvature1, Measured $curvature2): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $lengthC = $length->toC($f, false);
        $curvature1C = $curvature1->toC($f, false);
        $curvature2C = $curvature2->toC($f, false);
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_gouy_phase_one_pass_u($lengthC, $curvature1C, $curvature2C, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_gouy_phase_one_pass_propagate. */
    public static function gouyPhaseOnePassPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 3);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 3);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 3);
        $gradC = $want ? $f->new('double[3]') : null;
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_gouy_phase_one_pass_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 3);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_cavity_waist_u. */
    public static function cavityWaistU(Measured $length, Measured $curvature1, Measured $curvature2, Measured $wavelength): MeasuredOutWaist
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $lengthC = $length->toC($f, false);
        $curvature1C = $curvature1->toC($f, false);
        $curvature2C = $curvature2->toC($f, false);
        $wavelengthC = $wavelength->toC($f, false);
        $out = $f->new('rm_paraxial_measured_out_waist');
        $code = $f->rm_paraxial_cavity_waist_u($lengthC, $curvature1C, $curvature2C, $wavelengthC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutWaist::fromC($out);
    }

    /** Call the C function rm_paraxial_cavity_waist_propagate. */
    public static function cavityWaistPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutWaist
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 4);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 4);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 4);
        $gradC = $want ? $f->new('double[8]') : null;
        $out = $f->new('rm_paraxial_measured_out_waist');
        $code = $f->rm_paraxial_cavity_waist_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 2, 4);
        }
        return MeasuredOutWaist::fromC($out);
    }

    /** Call the C function rm_paraxial_mirror_spot_radii_u. */
    public static function mirrorSpotRadiiU(Measured $length, Measured $curvature1, Measured $curvature2, Measured $wavelength): MirrorSpotRadiiUResult
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $lengthC = $length->toC($f, false);
        $curvature1C = $curvature1->toC($f, false);
        $curvature2C = $curvature2->toC($f, false);
        $wavelengthC = $wavelength->toC($f, false);
        $outMirror1 = $f->new('rm_measured_out');
        $outMirror2 = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_mirror_spot_radii_u($lengthC, $curvature1C, $curvature2C, $wavelengthC, \FFI::addr($outMirror1), \FFI::addr($outMirror2), \FFI::addr($d));
        Native::check($f, $code, $d);
        return new MirrorSpotRadiiUResult(mirror1: MeasuredOut::fromC($outMirror1), mirror2: MeasuredOut::fromC($outMirror2));
    }

    /** Call the C function rm_paraxial_mirror_spot_radii_propagate. */
    public static function mirrorSpotRadiiPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MirrorSpotRadiiPropagateResult
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 4);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 4);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 4);
        $gradC = $want ? $f->new('double[8]') : null;
        $outMirror1 = $f->new('rm_measured_out');
        $outMirror2 = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_mirror_spot_radii_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($outMirror1), \FFI::addr($outMirror2), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 2, 4);
        }
        return new MirrorSpotRadiiPropagateResult(mirror1: MeasuredOut::fromC($outMirror1), mirror2: MeasuredOut::fromC($outMirror2));
    }

    /** Call the C function rm_paraxial_thick_lens_matrix_u. */
    public static function thickLensMatrixU(Measured $curvature1, Measured $curvature2, Measured $thickness, Measured $lensIndex, Measured $mediumIndex): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $curvature1C = $curvature1->toC($f, false);
        $curvature2C = $curvature2->toC($f, false);
        $thicknessC = $thickness->toC($f, false);
        $lensIndexC = $lensIndex->toC($f, false);
        $mediumIndexC = $mediumIndex->toC($f, false);
        $out = $f->new('rm_paraxial_measured_out_ray_matrix');
        $code = $f->rm_paraxial_thick_lens_matrix_u($curvature1C, $curvature2C, $thicknessC, $lensIndexC, $mediumIndexC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_thick_lens_matrix_propagate. */
    public static function thickLensMatrixPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 5);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 5);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 5);
        $gradC = $want ? $f->new('double[20]') : null;
        $out = $f->new('rm_paraxial_measured_out_ray_matrix');
        $code = $f->rm_paraxial_thick_lens_matrix_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 4, 5);
        }
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_thick_lens_focal_length_u. */
    public static function thickLensFocalLengthU(Measured $curvature1, Measured $curvature2, Measured $thickness, Measured $lensIndex, Measured $mediumIndex): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $curvature1C = $curvature1->toC($f, false);
        $curvature2C = $curvature2->toC($f, false);
        $thicknessC = $thickness->toC($f, false);
        $lensIndexC = $lensIndex->toC($f, false);
        $mediumIndexC = $mediumIndex->toC($f, false);
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_thick_lens_focal_length_u($curvature1C, $curvature2C, $thicknessC, $lensIndexC, $mediumIndexC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_thick_lens_focal_length_propagate. */
    public static function thickLensFocalLengthPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 5);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 5);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 5);
        $gradC = $want ? $f->new('double[5]') : null;
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_thick_lens_focal_length_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 5);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_thin_lens_image_u. */
    public static function thinLensImageU(Measured $focalLength, Measured $objectDistance): MeasuredOutImage
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $focalLengthC = $focalLength->toC($f, false);
        $objectDistanceC = $objectDistance->toC($f, false);
        $out = $f->new('rm_paraxial_measured_out_image');
        $code = $f->rm_paraxial_thin_lens_image_u($focalLengthC, $objectDistanceC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutImage::fromC($out);
    }

    /** Call the C function rm_paraxial_thin_lens_image_propagate. */
    public static function thinLensImagePropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutImage
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 2);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 2);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 2);
        $gradC = $want ? $f->new('double[4]') : null;
        $out = $f->new('rm_paraxial_measured_out_image');
        $code = $f->rm_paraxial_thin_lens_image_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 2, 2);
        }
        return MeasuredOutImage::fromC($out);
    }

    /** Call the C function rm_paraxial_abbe_number_u. */
    public static function abbeNumberU(Measured $indexD, Measured $indexF, Measured $indexC): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $indexDC = $indexD->toC($f, false);
        $indexFC = $indexF->toC($f, false);
        $indexCC = $indexC->toC($f, false);
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_abbe_number_u($indexDC, $indexFC, $indexCC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_abbe_number_propagate. */
    public static function abbeNumberPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 3);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 3);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 3);
        $gradC = $want ? $f->new('double[3]') : null;
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_abbe_number_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 3);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_partial_dispersion_u. */
    public static function partialDispersionU(Measured $indexShort, Measured $indexLong, Measured $indexF, Measured $indexC): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $indexShortC = $indexShort->toC($f, false);
        $indexLongC = $indexLong->toC($f, false);
        $indexFC = $indexF->toC($f, false);
        $indexCC = $indexC->toC($f, false);
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_partial_dispersion_u($indexShortC, $indexLongC, $indexFC, $indexCC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_partial_dispersion_propagate. */
    public static function partialDispersionPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 4);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 4);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 4);
        $gradC = $want ? $f->new('double[4]') : null;
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_partial_dispersion_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 4);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_axial_colour_u. */
    public static function axialColourU(Measured $focalLength, Measured $abbe): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $focalLengthC = $focalLength->toC($f, false);
        $abbeC = $abbe->toC($f, false);
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_axial_colour_u($focalLengthC, $abbeC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_axial_colour_propagate. */
    public static function axialColourPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 2);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 2);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 2);
        $gradC = $want ? $f->new('double[2]') : null;
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_axial_colour_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 2);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_achromat_powers_u. */
    public static function achromatPowersU(Measured $power, Measured $abbe1, Measured $abbe2): AchromatPowersUResult
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $powerC = $power->toC($f, false);
        $abbe1C = $abbe1->toC($f, false);
        $abbe2C = $abbe2->toC($f, false);
        $outPower1 = $f->new('rm_measured_out');
        $outPower2 = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_achromat_powers_u($powerC, $abbe1C, $abbe2C, \FFI::addr($outPower1), \FFI::addr($outPower2), \FFI::addr($d));
        Native::check($f, $code, $d);
        return new AchromatPowersUResult(power1: MeasuredOut::fromC($outPower1), power2: MeasuredOut::fromC($outPower2));
    }

    /** Call the C function rm_paraxial_achromat_powers_propagate. */
    public static function achromatPowersPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): AchromatPowersPropagateResult
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 3);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 3);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 3);
        $gradC = $want ? $f->new('double[6]') : null;
        $outPower1 = $f->new('rm_measured_out');
        $outPower2 = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_achromat_powers_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($outPower1), \FFI::addr($outPower2), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 2, 3);
        }
        return new AchromatPowersPropagateResult(power1: MeasuredOut::fromC($outPower1), power2: MeasuredOut::fromC($outPower2));
    }

    /** Call the C function rm_paraxial_secondary_spectrum_u. */
    public static function secondarySpectrumU(Measured $focalLength, Measured $partial1, Measured $abbe1, Measured $partial2, Measured $abbe2): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $focalLengthC = $focalLength->toC($f, false);
        $partial1C = $partial1->toC($f, false);
        $abbe1C = $abbe1->toC($f, false);
        $partial2C = $partial2->toC($f, false);
        $abbe2C = $abbe2->toC($f, false);
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_secondary_spectrum_u($focalLengthC, $partial1C, $abbe1C, $partial2C, $abbe2C, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_secondary_spectrum_propagate. */
    public static function secondarySpectrumPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 5);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 5);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 5);
        $gradC = $want ? $f->new('double[5]') : null;
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_secondary_spectrum_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 5);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_surface_seidel_u. */
    public static function surfaceSeidelU(Measured $curvature, Measured $indexBefore, Measured $indexAfter, MeasuredRay $marginal, MeasuredRay $chief): MeasuredOutSeidelSums
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $curvatureC = $curvature->toC($f, false);
        $indexBeforeC = $indexBefore->toC($f, false);
        $indexAfterC = $indexAfter->toC($f, false);
        $marginalC = $marginal->toC($f, false);
        $chiefC = $chief->toC($f, false);
        $out = $f->new('rm_paraxial_measured_out_seidel_sums');
        $code = $f->rm_paraxial_surface_seidel_u($curvatureC, $indexBeforeC, $indexAfterC, \FFI::addr($marginalC), \FFI::addr($chiefC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutSeidelSums::fromC($out);
    }

    /** Call the C function rm_paraxial_surface_seidel_propagate. */
    public static function surfaceSeidelPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutSeidelSums
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 7);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 7);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 7);
        $gradC = $want ? $f->new('double[35]') : null;
        $out = $f->new('rm_paraxial_measured_out_seidel_sums');
        $code = $f->rm_paraxial_surface_seidel_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 5, 7);
        }
        return MeasuredOutSeidelSums::fromC($out);
    }

    /** Call the C function rm_paraxial_stop_shift_seidel_u. */
    public static function stopShiftSeidelU(MeasuredSeidelSums $sums, Measured $e): MeasuredOutSeidelSums
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $sumsC = $sums->toC($f, false);
        $eC = $e->toC($f, false);
        $out = $f->new('rm_paraxial_measured_out_seidel_sums');
        $code = $f->rm_paraxial_stop_shift_seidel_u(\FFI::addr($sumsC), $eC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutSeidelSums::fromC($out);
    }

    /** Call the C function rm_paraxial_stop_shift_seidel_propagate. */
    public static function stopShiftSeidelPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutSeidelSums
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 6);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 6);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 6);
        $gradC = $want ? $f->new('double[30]') : null;
        $out = $f->new('rm_paraxial_measured_out_seidel_sums');
        $code = $f->rm_paraxial_stop_shift_seidel_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 5, 6);
        }
        return MeasuredOutSeidelSums::fromC($out);
    }

    /** Call the C function rm_paraxial_thin_lens_seidel_u. */
    public static function thinLensSeidelU(Measured $power, Measured $lensIndex, Measured $shape, Measured $position, Measured $height, Measured $lagrange): MeasuredOutSeidelSums
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $powerC = $power->toC($f, false);
        $lensIndexC = $lensIndex->toC($f, false);
        $shapeC = $shape->toC($f, false);
        $positionC = $position->toC($f, false);
        $heightC = $height->toC($f, false);
        $lagrangeC = $lagrange->toC($f, false);
        $out = $f->new('rm_paraxial_measured_out_seidel_sums');
        $code = $f->rm_paraxial_thin_lens_seidel_u($powerC, $lensIndexC, $shapeC, $positionC, $heightC, $lagrangeC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutSeidelSums::fromC($out);
    }

    /** Call the C function rm_paraxial_thin_lens_seidel_propagate. */
    public static function thinLensSeidelPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutSeidelSums
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 6);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 6);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 6);
        $gradC = $want ? $f->new('double[30]') : null;
        $out = $f->new('rm_paraxial_measured_out_seidel_sums');
        $code = $f->rm_paraxial_thin_lens_seidel_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 5, 6);
        }
        return MeasuredOutSeidelSums::fromC($out);
    }

    /** Call the C function rm_paraxial_best_form_shape_u. */
    public static function bestFormShapeU(Measured $lensIndex, Measured $position): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $lensIndexC = $lensIndex->toC($f, false);
        $positionC = $position->toC($f, false);
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_best_form_shape_u($lensIndexC, $positionC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_best_form_shape_propagate. */
    public static function bestFormShapePropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 2);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 2);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 2);
        $gradC = $want ? $f->new('double[2]') : null;
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_best_form_shape_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 2);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_note_text. */
    public static function noteText(int $note): string
    {
        $f = Native::ffi();
        return \FFI::string($f->rm_paraxial_note_text($note));
    }

    /** Call the C function rm_paraxial_compose_u. */
    public static function composeU(MeasuredRayMatrix $second, MeasuredRayMatrix $first): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $secondC = $second->toC($f, false);
        $firstC = $first->toC($f, false);
        $out = $f->new('rm_paraxial_measured_out_ray_matrix');
        $code = $f->rm_paraxial_compose_u(\FFI::addr($secondC), \FFI::addr($firstC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_compose_propagate. */
    public static function composePropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 8);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 8);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 8);
        $gradC = $want ? $f->new('double[32]') : null;
        $out = $f->new('rm_paraxial_measured_out_ray_matrix');
        $code = $f->rm_paraxial_compose_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 4, 8);
        }
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_trace_ray_u. */
    public static function traceRayU(MeasuredRayMatrix $m, MeasuredRay $ray): MeasuredOutRay
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, false);
        $rayC = $ray->toC($f, false);
        $out = $f->new('rm_paraxial_measured_out_ray');
        $code = $f->rm_paraxial_trace_ray_u(\FFI::addr($mC), \FFI::addr($rayC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutRay::fromC($out);
    }

    /** Call the C function rm_paraxial_trace_ray_propagate. */
    public static function traceRayPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRay
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 6);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 6);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 6);
        $gradC = $want ? $f->new('double[12]') : null;
        $out = $f->new('rm_paraxial_measured_out_ray');
        $code = $f->rm_paraxial_trace_ray_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 2, 6);
        }
        return MeasuredOutRay::fromC($out);
    }

    /** Call the C function rm_paraxial_determinant_u. */
    public static function determinantU(MeasuredRayMatrix $m): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, false);
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_determinant_u(\FFI::addr($mC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_determinant_propagate. */
    public static function determinantPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 4);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 4);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 4);
        $gradC = $want ? $f->new('double[4]') : null;
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_determinant_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 4);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_matrix_power_u. */
    public static function matrixPowerU(MeasuredRayMatrix $m, int $n): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, false);
        $n = Native::int('uint32_t', $n, 'n');
        $out = $f->new('rm_paraxial_measured_out_ray_matrix');
        $code = $f->rm_paraxial_matrix_power_u(\FFI::addr($mC), $n, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_matrix_power_propagate. */
    public static function matrixPowerPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null, int $n): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 4);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 4);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 4);
        $gradC = $want ? $f->new('double[16]') : null;
        $n = Native::int('uint32_t', $n, 'n');
        $out = $f->new('rm_paraxial_measured_out_ray_matrix');
        $code = $f->rm_paraxial_matrix_power_propagate($valuesC, $stdDevC, $corrC, $n, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 4, 4);
        }
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_transform_q_u. */
    public static function transformQU(MeasuredRayMatrix $m, MeasuredComplex $q): MeasuredOutComplex
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, false);
        $qC = $q->toC($f, false);
        $out = $f->new('rm_paraxial_measured_out_complex');
        $code = $f->rm_paraxial_transform_q_u(\FFI::addr($mC), \FFI::addr($qC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutComplex::fromC($out);
    }

    /** Call the C function rm_paraxial_transform_q_propagate. */
    public static function transformQPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutComplex
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 6);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 6);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 6);
        $gradC = $want ? $f->new('double[12]') : null;
        $out = $f->new('rm_paraxial_measured_out_complex');
        $code = $f->rm_paraxial_transform_q_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 2, 6);
        }
        return MeasuredOutComplex::fromC($out);
    }

    /** Call the C function rm_paraxial_mode_overlap_u. */
    public static function modeOverlapU(MeasuredComplex $q1, MeasuredComplex $q2): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $q1C = $q1->toC($f, false);
        $q2C = $q2->toC($f, false);
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_mode_overlap_u(\FFI::addr($q1C), \FFI::addr($q2C), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_mode_overlap_propagate. */
    public static function modeOverlapPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 4);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 4);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 4);
        $gradC = $want ? $f->new('double[4]') : null;
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_mode_overlap_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 4);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_round_trip_q_u. */
    public static function roundTripQU(MeasuredRayMatrix $m): MeasuredOutComplex
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, false);
        $out = $f->new('rm_paraxial_measured_out_complex');
        $code = $f->rm_paraxial_round_trip_q_u(\FFI::addr($mC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutComplex::fromC($out);
    }

    /** Call the C function rm_paraxial_round_trip_q_propagate. */
    public static function roundTripQPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutComplex
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 4);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 4);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 4);
        $gradC = $want ? $f->new('double[8]') : null;
        $out = $f->new('rm_paraxial_measured_out_complex');
        $code = $f->rm_paraxial_round_trip_q_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 2, 4);
        }
        return MeasuredOutComplex::fromC($out);
    }

    /** Call the C function rm_paraxial_round_trip_gouy_u. */
    public static function roundTripGouyU(MeasuredRayMatrix $m): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, false);
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_round_trip_gouy_u(\FFI::addr($mC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_round_trip_gouy_propagate. */
    public static function roundTripGouyPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 4);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 4);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 4);
        $gradC = $want ? $f->new('double[4]') : null;
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_round_trip_gouy_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 4);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_round_trip_stability_u. */
    public static function roundTripStabilityU(MeasuredRayMatrix $m): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, false);
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_round_trip_stability_u(\FFI::addr($mC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_round_trip_stability_propagate. */
    public static function roundTripStabilityPropagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'double', $values, 'values', 4);
        $stdDevC = Native::floats($f, 'double', $stdDev, 'stdDev', 4);
        $corrC = $corr === null ? null : Native::matrix($f, 'double', $corr, 4);
        $gradC = $want ? $f->new('double[4]') : null;
        $out = $f->new('rm_measured_out');
        $code = $f->rm_paraxial_round_trip_stability_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 4);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_propagation_f32_u. */
    public static function propagationF32U(Measured $distance): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $distanceC = $distance->toC($f, true);
        $out = $f->new('rm_paraxial_measured_out_ray_matrix_f32');
        $code = $f->rm_paraxial_propagation_f32_u($distanceC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_propagation_f32_propagate. */
    public static function propagationF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 1);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 1);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 1);
        $gradC = $want ? $f->new('float[4]') : null;
        $out = $f->new('rm_paraxial_measured_out_ray_matrix_f32');
        $code = $f->rm_paraxial_propagation_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 4, 1);
        }
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_thin_lens_f32_u. */
    public static function thinLensF32U(Measured $focalLength): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $focalLengthC = $focalLength->toC($f, true);
        $out = $f->new('rm_paraxial_measured_out_ray_matrix_f32');
        $code = $f->rm_paraxial_thin_lens_f32_u($focalLengthC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_thin_lens_f32_propagate. */
    public static function thinLensF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 1);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 1);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 1);
        $gradC = $want ? $f->new('float[4]') : null;
        $out = $f->new('rm_paraxial_measured_out_ray_matrix_f32');
        $code = $f->rm_paraxial_thin_lens_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 4, 1);
        }
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_curved_mirror_f32_u. */
    public static function curvedMirrorF32U(Measured $curvature): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $curvatureC = $curvature->toC($f, true);
        $out = $f->new('rm_paraxial_measured_out_ray_matrix_f32');
        $code = $f->rm_paraxial_curved_mirror_f32_u($curvatureC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_curved_mirror_f32_propagate. */
    public static function curvedMirrorF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 1);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 1);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 1);
        $gradC = $want ? $f->new('float[4]') : null;
        $out = $f->new('rm_paraxial_measured_out_ray_matrix_f32');
        $code = $f->rm_paraxial_curved_mirror_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 4, 1);
        }
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_curved_interface_f32_u. */
    public static function curvedInterfaceF32U(Measured $curvature, Measured $indexBefore, Measured $indexAfter): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $curvatureC = $curvature->toC($f, true);
        $indexBeforeC = $indexBefore->toC($f, true);
        $indexAfterC = $indexAfter->toC($f, true);
        $out = $f->new('rm_paraxial_measured_out_ray_matrix_f32');
        $code = $f->rm_paraxial_curved_interface_f32_u($curvatureC, $indexBeforeC, $indexAfterC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_curved_interface_f32_propagate. */
    public static function curvedInterfaceF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 3);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 3);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 3);
        $gradC = $want ? $f->new('float[12]') : null;
        $out = $f->new('rm_paraxial_measured_out_ray_matrix_f32');
        $code = $f->rm_paraxial_curved_interface_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 4, 3);
        }
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_grin_medium_f32_u. */
    public static function grinMediumF32U(Measured $length, Measured $gradient): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $lengthC = $length->toC($f, true);
        $gradientC = $gradient->toC($f, true);
        $out = $f->new('rm_paraxial_measured_out_ray_matrix_f32');
        $code = $f->rm_paraxial_grin_medium_f32_u($lengthC, $gradientC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_grin_medium_f32_propagate. */
    public static function grinMediumF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 2);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 2);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 2);
        $gradC = $want ? $f->new('float[8]') : null;
        $out = $f->new('rm_paraxial_measured_out_ray_matrix_f32');
        $code = $f->rm_paraxial_grin_medium_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 4, 2);
        }
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_real_transfer_f32_u. */
    public static function realTransferF32U(Measured $distance, MeasuredRay $ray): MeasuredOutRay
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $distanceC = $distance->toC($f, true);
        $rayC = $ray->toC($f, true);
        $out = $f->new('rm_paraxial_measured_out_ray_f32');
        $code = $f->rm_paraxial_real_transfer_f32_u($distanceC, \FFI::addr($rayC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutRay::fromC($out);
    }

    /** Call the C function rm_paraxial_real_transfer_f32_propagate. */
    public static function realTransferF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRay
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 3);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 3);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 3);
        $gradC = $want ? $f->new('float[6]') : null;
        $out = $f->new('rm_paraxial_measured_out_ray_f32');
        $code = $f->rm_paraxial_real_transfer_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 2, 3);
        }
        return MeasuredOutRay::fromC($out);
    }

    /** Call the C function rm_paraxial_real_refract_f32_u. */
    public static function realRefractF32U(Measured $curvature, Measured $indexBefore, Measured $indexAfter, MeasuredRay $ray): MeasuredOutRay
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $curvatureC = $curvature->toC($f, true);
        $indexBeforeC = $indexBefore->toC($f, true);
        $indexAfterC = $indexAfter->toC($f, true);
        $rayC = $ray->toC($f, true);
        $out = $f->new('rm_paraxial_measured_out_ray_f32');
        $code = $f->rm_paraxial_real_refract_f32_u($curvatureC, $indexBeforeC, $indexAfterC, \FFI::addr($rayC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutRay::fromC($out);
    }

    /** Call the C function rm_paraxial_real_refract_f32_propagate. */
    public static function realRefractF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRay
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 5);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 5);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 5);
        $gradC = $want ? $f->new('float[10]') : null;
        $out = $f->new('rm_paraxial_measured_out_ray_f32');
        $code = $f->rm_paraxial_real_refract_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 2, 5);
        }
        return MeasuredOutRay::fromC($out);
    }

    /** Call the C function rm_paraxial_rayleigh_range_f32_u. */
    public static function rayleighRangeF32U(Measured $waistRadius, Measured $wavelength, Measured $index): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $waistRadiusC = $waistRadius->toC($f, true);
        $wavelengthC = $wavelength->toC($f, true);
        $indexC = $index->toC($f, true);
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_rayleigh_range_f32_u($waistRadiusC, $wavelengthC, $indexC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_rayleigh_range_f32_propagate. */
    public static function rayleighRangeF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 3);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 3);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 3);
        $gradC = $want ? $f->new('float[3]') : null;
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_rayleigh_range_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 3);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_beam_radius_f32_u. */
    public static function beamRadiusF32U(Measured $waistRadius, Measured $rayleighRange, Measured $z): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $waistRadiusC = $waistRadius->toC($f, true);
        $rayleighRangeC = $rayleighRange->toC($f, true);
        $zC = $z->toC($f, true);
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_beam_radius_f32_u($waistRadiusC, $rayleighRangeC, $zC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_beam_radius_f32_propagate. */
    public static function beamRadiusF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 3);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 3);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 3);
        $gradC = $want ? $f->new('float[3]') : null;
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_beam_radius_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 3);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_wavefront_curvature_f32_u. */
    public static function wavefrontCurvatureF32U(Measured $rayleighRange, Measured $z): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $rayleighRangeC = $rayleighRange->toC($f, true);
        $zC = $z->toC($f, true);
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_wavefront_curvature_f32_u($rayleighRangeC, $zC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_wavefront_curvature_f32_propagate. */
    public static function wavefrontCurvatureF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 2);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 2);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 2);
        $gradC = $want ? $f->new('float[2]') : null;
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_wavefront_curvature_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 2);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_gouy_phase_f32_u. */
    public static function gouyPhaseF32U(Measured $rayleighRange, Measured $z): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $rayleighRangeC = $rayleighRange->toC($f, true);
        $zC = $z->toC($f, true);
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_gouy_phase_f32_u($rayleighRangeC, $zC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_gouy_phase_f32_propagate. */
    public static function gouyPhaseF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 2);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 2);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 2);
        $gradC = $want ? $f->new('float[2]') : null;
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_gouy_phase_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 2);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_divergence_half_angle_f32_u. */
    public static function divergenceHalfAngleF32U(Measured $waistRadius, Measured $wavelength, Measured $index): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $waistRadiusC = $waistRadius->toC($f, true);
        $wavelengthC = $wavelength->toC($f, true);
        $indexC = $index->toC($f, true);
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_divergence_half_angle_f32_u($waistRadiusC, $wavelengthC, $indexC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_divergence_half_angle_f32_propagate. */
    public static function divergenceHalfAngleF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 3);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 3);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 3);
        $gradC = $want ? $f->new('float[3]') : null;
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_divergence_half_angle_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 3);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_waist_from_beam_f32_u. */
    public static function waistFromBeamF32U(Measured $beamRadius, Measured $curvature, Measured $wavelength, Measured $index): MeasuredOutWaist
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $beamRadiusC = $beamRadius->toC($f, true);
        $curvatureC = $curvature->toC($f, true);
        $wavelengthC = $wavelength->toC($f, true);
        $indexC = $index->toC($f, true);
        $out = $f->new('rm_paraxial_measured_out_waist_f32');
        $code = $f->rm_paraxial_waist_from_beam_f32_u($beamRadiusC, $curvatureC, $wavelengthC, $indexC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutWaist::fromC($out);
    }

    /** Call the C function rm_paraxial_waist_from_beam_f32_propagate. */
    public static function waistFromBeamF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutWaist
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 4);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 4);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 4);
        $gradC = $want ? $f->new('float[8]') : null;
        $out = $f->new('rm_paraxial_measured_out_waist_f32');
        $code = $f->rm_paraxial_waist_from_beam_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 2, 4);
        }
        return MeasuredOutWaist::fromC($out);
    }

    /** Call the C function rm_paraxial_rayleigh_range_m2_f32_u. */
    public static function rayleighRangeM2F32U(Measured $waistRadius, Measured $wavelength, Measured $index, Measured $m2): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $waistRadiusC = $waistRadius->toC($f, true);
        $wavelengthC = $wavelength->toC($f, true);
        $indexC = $index->toC($f, true);
        $m2C = $m2->toC($f, true);
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_rayleigh_range_m2_f32_u($waistRadiusC, $wavelengthC, $indexC, $m2C, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_rayleigh_range_m2_f32_propagate. */
    public static function rayleighRangeM2F32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 4);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 4);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 4);
        $gradC = $want ? $f->new('float[4]') : null;
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_rayleigh_range_m2_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 4);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_divergence_half_angle_m2_f32_u. */
    public static function divergenceHalfAngleM2F32U(Measured $waistRadius, Measured $wavelength, Measured $index, Measured $m2): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $waistRadiusC = $waistRadius->toC($f, true);
        $wavelengthC = $wavelength->toC($f, true);
        $indexC = $index->toC($f, true);
        $m2C = $m2->toC($f, true);
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_divergence_half_angle_m2_f32_u($waistRadiusC, $wavelengthC, $indexC, $m2C, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_divergence_half_angle_m2_f32_propagate. */
    public static function divergenceHalfAngleM2F32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 4);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 4);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 4);
        $gradC = $want ? $f->new('float[4]') : null;
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_divergence_half_angle_m2_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 4);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_gouy_phase_hermite_gauss_f32_u. */
    public static function gouyPhaseHermiteGaussF32U(Measured $rayleighRange, Measured $z, int $m, int $n): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $rayleighRangeC = $rayleighRange->toC($f, true);
        $zC = $z->toC($f, true);
        $m = Native::int('uint32_t', $m, 'm');
        $n = Native::int('uint32_t', $n, 'n');
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_gouy_phase_hermite_gauss_f32_u($rayleighRangeC, $zC, $m, $n, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_gouy_phase_hermite_gauss_f32_propagate. */
    public static function gouyPhaseHermiteGaussF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null, int $m, int $n): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 2);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 2);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 2);
        $gradC = $want ? $f->new('float[2]') : null;
        $m = Native::int('uint32_t', $m, 'm');
        $n = Native::int('uint32_t', $n, 'n');
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_gouy_phase_hermite_gauss_f32_propagate($valuesC, $stdDevC, $corrC, $m, $n, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 2);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_gouy_phase_laguerre_gauss_f32_u. */
    public static function gouyPhaseLaguerreGaussF32U(Measured $rayleighRange, Measured $z, int $p, int $l): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $rayleighRangeC = $rayleighRange->toC($f, true);
        $zC = $z->toC($f, true);
        $p = Native::int('uint32_t', $p, 'p');
        $l = Native::int('int32_t', $l, 'l');
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_gouy_phase_laguerre_gauss_f32_u($rayleighRangeC, $zC, $p, $l, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_gouy_phase_laguerre_gauss_f32_propagate. */
    public static function gouyPhaseLaguerreGaussF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null, int $p, int $l): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 2);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 2);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 2);
        $gradC = $want ? $f->new('float[2]') : null;
        $p = Native::int('uint32_t', $p, 'p');
        $l = Native::int('int32_t', $l, 'l');
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_gouy_phase_laguerre_gauss_f32_propagate($valuesC, $stdDevC, $corrC, $p, $l, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 2);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_waist_after_system_f32_u. */
    public static function waistAfterSystemF32U(MeasuredRayMatrix $m, MeasuredWaist $waist, Measured $wavelength, Measured $indexIn, Measured $indexOut): MeasuredOutWaist
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, true);
        $waistC = $waist->toC($f, true);
        $wavelengthC = $wavelength->toC($f, true);
        $indexInC = $indexIn->toC($f, true);
        $indexOutC = $indexOut->toC($f, true);
        $out = $f->new('rm_paraxial_measured_out_waist_f32');
        $code = $f->rm_paraxial_waist_after_system_f32_u(\FFI::addr($mC), \FFI::addr($waistC), $wavelengthC, $indexInC, $indexOutC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutWaist::fromC($out);
    }

    /** Call the C function rm_paraxial_waist_after_system_f32_propagate. */
    public static function waistAfterSystemF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutWaist
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 9);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 9);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 9);
        $gradC = $want ? $f->new('float[18]') : null;
        $out = $f->new('rm_paraxial_measured_out_waist_f32');
        $code = $f->rm_paraxial_waist_after_system_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 2, 9);
        }
        return MeasuredOutWaist::fromC($out);
    }

    /** Call the C function rm_paraxial_mode_matching_distances_f32_u. */
    public static function modeMatchingDistancesF32U(Measured $waistIn, Measured $waistOut, Measured $focalLength, Measured $wavelength, Measured $index): ModeMatchingDistancesUResult
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $waistInC = $waistIn->toC($f, true);
        $waistOutC = $waistOut->toC($f, true);
        $focalLengthC = $focalLength->toC($f, true);
        $wavelengthC = $wavelength->toC($f, true);
        $indexC = $index->toC($f, true);
        $outDistanceIn = $f->new('rm_measured_out_f32');
        $outDistanceOut = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_mode_matching_distances_f32_u($waistInC, $waistOutC, $focalLengthC, $wavelengthC, $indexC, \FFI::addr($outDistanceIn), \FFI::addr($outDistanceOut), \FFI::addr($d));
        Native::check($f, $code, $d);
        return new ModeMatchingDistancesUResult(distanceIn: MeasuredOut::fromC($outDistanceIn), distanceOut: MeasuredOut::fromC($outDistanceOut));
    }

    /** Call the C function rm_paraxial_mode_matching_distances_f32_propagate. */
    public static function modeMatchingDistancesF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): ModeMatchingDistancesPropagateResult
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 5);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 5);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 5);
        $gradC = $want ? $f->new('float[10]') : null;
        $outDistanceIn = $f->new('rm_measured_out_f32');
        $outDistanceOut = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_mode_matching_distances_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($outDistanceIn), \FFI::addr($outDistanceOut), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 2, 5);
        }
        return new ModeMatchingDistancesPropagateResult(distanceIn: MeasuredOut::fromC($outDistanceIn), distanceOut: MeasuredOut::fromC($outDistanceOut));
    }

    /** Call the C function rm_paraxial_system_image_f32_u. */
    public static function systemImageF32U(MeasuredRayMatrix $m, Measured $objectDistance): MeasuredOutImage
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, true);
        $objectDistanceC = $objectDistance->toC($f, true);
        $out = $f->new('rm_paraxial_measured_out_image_f32');
        $code = $f->rm_paraxial_system_image_f32_u(\FFI::addr($mC), $objectDistanceC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutImage::fromC($out);
    }

    /** Call the C function rm_paraxial_system_image_f32_propagate. */
    public static function systemImageF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutImage
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 5);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 5);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 5);
        $gradC = $want ? $f->new('float[10]') : null;
        $out = $f->new('rm_paraxial_measured_out_image_f32');
        $code = $f->rm_paraxial_system_image_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 2, 5);
        }
        return MeasuredOutImage::fromC($out);
    }

    /** Call the C function rm_paraxial_cardinal_points_f32_u. */
    public static function cardinalPointsF32U(MeasuredRayMatrix $m, Measured $indexIn, Measured $indexOut): MeasuredOutCardinalPoints
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, true);
        $indexInC = $indexIn->toC($f, true);
        $indexOutC = $indexOut->toC($f, true);
        $out = $f->new('rm_paraxial_measured_out_cardinal_points_f32');
        $code = $f->rm_paraxial_cardinal_points_f32_u(\FFI::addr($mC), $indexInC, $indexOutC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutCardinalPoints::fromC($out);
    }

    /** Call the C function rm_paraxial_cardinal_points_f32_propagate. */
    public static function cardinalPointsF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutCardinalPoints
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 6);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 6);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 6);
        $gradC = $want ? $f->new('float[42]') : null;
        $out = $f->new('rm_paraxial_measured_out_cardinal_points_f32');
        $code = $f->rm_paraxial_cardinal_points_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 7, 6);
        }
        return MeasuredOutCardinalPoints::fromC($out);
    }

    /** Call the C function rm_paraxial_matrix_from_cardinal_f32_u. */
    public static function matrixFromCardinalF32U(Measured $power, Measured $frontPrincipalPoint, Measured $backPrincipalPoint, Measured $indexIn, Measured $indexOut): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $powerC = $power->toC($f, true);
        $frontPrincipalPointC = $frontPrincipalPoint->toC($f, true);
        $backPrincipalPointC = $backPrincipalPoint->toC($f, true);
        $indexInC = $indexIn->toC($f, true);
        $indexOutC = $indexOut->toC($f, true);
        $out = $f->new('rm_paraxial_measured_out_ray_matrix_f32');
        $code = $f->rm_paraxial_matrix_from_cardinal_f32_u($powerC, $frontPrincipalPointC, $backPrincipalPointC, $indexInC, $indexOutC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_matrix_from_cardinal_f32_propagate. */
    public static function matrixFromCardinalF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 5);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 5);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 5);
        $gradC = $want ? $f->new('float[20]') : null;
        $out = $f->new('rm_paraxial_measured_out_ray_matrix_f32');
        $code = $f->rm_paraxial_matrix_from_cardinal_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 4, 5);
        }
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_g_parameter_f32_u. */
    public static function gParameterF32U(Measured $length, Measured $curvature): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $lengthC = $length->toC($f, true);
        $curvatureC = $curvature->toC($f, true);
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_g_parameter_f32_u($lengthC, $curvatureC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_g_parameter_f32_propagate. */
    public static function gParameterF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 2);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 2);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 2);
        $gradC = $want ? $f->new('float[2]') : null;
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_g_parameter_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 2);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_gouy_phase_one_pass_f32_u. */
    public static function gouyPhaseOnePassF32U(Measured $length, Measured $curvature1, Measured $curvature2): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $lengthC = $length->toC($f, true);
        $curvature1C = $curvature1->toC($f, true);
        $curvature2C = $curvature2->toC($f, true);
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_gouy_phase_one_pass_f32_u($lengthC, $curvature1C, $curvature2C, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_gouy_phase_one_pass_f32_propagate. */
    public static function gouyPhaseOnePassF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 3);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 3);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 3);
        $gradC = $want ? $f->new('float[3]') : null;
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_gouy_phase_one_pass_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 3);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_cavity_waist_f32_u. */
    public static function cavityWaistF32U(Measured $length, Measured $curvature1, Measured $curvature2, Measured $wavelength): MeasuredOutWaist
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $lengthC = $length->toC($f, true);
        $curvature1C = $curvature1->toC($f, true);
        $curvature2C = $curvature2->toC($f, true);
        $wavelengthC = $wavelength->toC($f, true);
        $out = $f->new('rm_paraxial_measured_out_waist_f32');
        $code = $f->rm_paraxial_cavity_waist_f32_u($lengthC, $curvature1C, $curvature2C, $wavelengthC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutWaist::fromC($out);
    }

    /** Call the C function rm_paraxial_cavity_waist_f32_propagate. */
    public static function cavityWaistF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutWaist
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 4);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 4);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 4);
        $gradC = $want ? $f->new('float[8]') : null;
        $out = $f->new('rm_paraxial_measured_out_waist_f32');
        $code = $f->rm_paraxial_cavity_waist_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 2, 4);
        }
        return MeasuredOutWaist::fromC($out);
    }

    /** Call the C function rm_paraxial_mirror_spot_radii_f32_u. */
    public static function mirrorSpotRadiiF32U(Measured $length, Measured $curvature1, Measured $curvature2, Measured $wavelength): MirrorSpotRadiiUResult
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $lengthC = $length->toC($f, true);
        $curvature1C = $curvature1->toC($f, true);
        $curvature2C = $curvature2->toC($f, true);
        $wavelengthC = $wavelength->toC($f, true);
        $outMirror1 = $f->new('rm_measured_out_f32');
        $outMirror2 = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_mirror_spot_radii_f32_u($lengthC, $curvature1C, $curvature2C, $wavelengthC, \FFI::addr($outMirror1), \FFI::addr($outMirror2), \FFI::addr($d));
        Native::check($f, $code, $d);
        return new MirrorSpotRadiiUResult(mirror1: MeasuredOut::fromC($outMirror1), mirror2: MeasuredOut::fromC($outMirror2));
    }

    /** Call the C function rm_paraxial_mirror_spot_radii_f32_propagate. */
    public static function mirrorSpotRadiiF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MirrorSpotRadiiPropagateResult
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 4);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 4);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 4);
        $gradC = $want ? $f->new('float[8]') : null;
        $outMirror1 = $f->new('rm_measured_out_f32');
        $outMirror2 = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_mirror_spot_radii_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($outMirror1), \FFI::addr($outMirror2), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 2, 4);
        }
        return new MirrorSpotRadiiPropagateResult(mirror1: MeasuredOut::fromC($outMirror1), mirror2: MeasuredOut::fromC($outMirror2));
    }

    /** Call the C function rm_paraxial_thick_lens_matrix_f32_u. */
    public static function thickLensMatrixF32U(Measured $curvature1, Measured $curvature2, Measured $thickness, Measured $lensIndex, Measured $mediumIndex): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $curvature1C = $curvature1->toC($f, true);
        $curvature2C = $curvature2->toC($f, true);
        $thicknessC = $thickness->toC($f, true);
        $lensIndexC = $lensIndex->toC($f, true);
        $mediumIndexC = $mediumIndex->toC($f, true);
        $out = $f->new('rm_paraxial_measured_out_ray_matrix_f32');
        $code = $f->rm_paraxial_thick_lens_matrix_f32_u($curvature1C, $curvature2C, $thicknessC, $lensIndexC, $mediumIndexC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_thick_lens_matrix_f32_propagate. */
    public static function thickLensMatrixF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 5);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 5);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 5);
        $gradC = $want ? $f->new('float[20]') : null;
        $out = $f->new('rm_paraxial_measured_out_ray_matrix_f32');
        $code = $f->rm_paraxial_thick_lens_matrix_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 4, 5);
        }
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_thick_lens_focal_length_f32_u. */
    public static function thickLensFocalLengthF32U(Measured $curvature1, Measured $curvature2, Measured $thickness, Measured $lensIndex, Measured $mediumIndex): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $curvature1C = $curvature1->toC($f, true);
        $curvature2C = $curvature2->toC($f, true);
        $thicknessC = $thickness->toC($f, true);
        $lensIndexC = $lensIndex->toC($f, true);
        $mediumIndexC = $mediumIndex->toC($f, true);
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_thick_lens_focal_length_f32_u($curvature1C, $curvature2C, $thicknessC, $lensIndexC, $mediumIndexC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_thick_lens_focal_length_f32_propagate. */
    public static function thickLensFocalLengthF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 5);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 5);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 5);
        $gradC = $want ? $f->new('float[5]') : null;
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_thick_lens_focal_length_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 5);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_thin_lens_image_f32_u. */
    public static function thinLensImageF32U(Measured $focalLength, Measured $objectDistance): MeasuredOutImage
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $focalLengthC = $focalLength->toC($f, true);
        $objectDistanceC = $objectDistance->toC($f, true);
        $out = $f->new('rm_paraxial_measured_out_image_f32');
        $code = $f->rm_paraxial_thin_lens_image_f32_u($focalLengthC, $objectDistanceC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutImage::fromC($out);
    }

    /** Call the C function rm_paraxial_thin_lens_image_f32_propagate. */
    public static function thinLensImageF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutImage
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 2);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 2);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 2);
        $gradC = $want ? $f->new('float[4]') : null;
        $out = $f->new('rm_paraxial_measured_out_image_f32');
        $code = $f->rm_paraxial_thin_lens_image_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 2, 2);
        }
        return MeasuredOutImage::fromC($out);
    }

    /** Call the C function rm_paraxial_abbe_number_f32_u. */
    public static function abbeNumberF32U(Measured $indexD, Measured $indexF, Measured $indexC): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $indexDC = $indexD->toC($f, true);
        $indexFC = $indexF->toC($f, true);
        $indexCC = $indexC->toC($f, true);
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_abbe_number_f32_u($indexDC, $indexFC, $indexCC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_abbe_number_f32_propagate. */
    public static function abbeNumberF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 3);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 3);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 3);
        $gradC = $want ? $f->new('float[3]') : null;
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_abbe_number_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 3);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_partial_dispersion_f32_u. */
    public static function partialDispersionF32U(Measured $indexShort, Measured $indexLong, Measured $indexF, Measured $indexC): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $indexShortC = $indexShort->toC($f, true);
        $indexLongC = $indexLong->toC($f, true);
        $indexFC = $indexF->toC($f, true);
        $indexCC = $indexC->toC($f, true);
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_partial_dispersion_f32_u($indexShortC, $indexLongC, $indexFC, $indexCC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_partial_dispersion_f32_propagate. */
    public static function partialDispersionF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 4);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 4);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 4);
        $gradC = $want ? $f->new('float[4]') : null;
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_partial_dispersion_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 4);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_axial_colour_f32_u. */
    public static function axialColourF32U(Measured $focalLength, Measured $abbe): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $focalLengthC = $focalLength->toC($f, true);
        $abbeC = $abbe->toC($f, true);
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_axial_colour_f32_u($focalLengthC, $abbeC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_axial_colour_f32_propagate. */
    public static function axialColourF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 2);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 2);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 2);
        $gradC = $want ? $f->new('float[2]') : null;
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_axial_colour_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 2);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_achromat_powers_f32_u. */
    public static function achromatPowersF32U(Measured $power, Measured $abbe1, Measured $abbe2): AchromatPowersUResult
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $powerC = $power->toC($f, true);
        $abbe1C = $abbe1->toC($f, true);
        $abbe2C = $abbe2->toC($f, true);
        $outPower1 = $f->new('rm_measured_out_f32');
        $outPower2 = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_achromat_powers_f32_u($powerC, $abbe1C, $abbe2C, \FFI::addr($outPower1), \FFI::addr($outPower2), \FFI::addr($d));
        Native::check($f, $code, $d);
        return new AchromatPowersUResult(power1: MeasuredOut::fromC($outPower1), power2: MeasuredOut::fromC($outPower2));
    }

    /** Call the C function rm_paraxial_achromat_powers_f32_propagate. */
    public static function achromatPowersF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): AchromatPowersPropagateResult
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 3);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 3);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 3);
        $gradC = $want ? $f->new('float[6]') : null;
        $outPower1 = $f->new('rm_measured_out_f32');
        $outPower2 = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_achromat_powers_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($outPower1), \FFI::addr($outPower2), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 2, 3);
        }
        return new AchromatPowersPropagateResult(power1: MeasuredOut::fromC($outPower1), power2: MeasuredOut::fromC($outPower2));
    }

    /** Call the C function rm_paraxial_secondary_spectrum_f32_u. */
    public static function secondarySpectrumF32U(Measured $focalLength, Measured $partial1, Measured $abbe1, Measured $partial2, Measured $abbe2): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $focalLengthC = $focalLength->toC($f, true);
        $partial1C = $partial1->toC($f, true);
        $abbe1C = $abbe1->toC($f, true);
        $partial2C = $partial2->toC($f, true);
        $abbe2C = $abbe2->toC($f, true);
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_secondary_spectrum_f32_u($focalLengthC, $partial1C, $abbe1C, $partial2C, $abbe2C, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_secondary_spectrum_f32_propagate. */
    public static function secondarySpectrumF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 5);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 5);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 5);
        $gradC = $want ? $f->new('float[5]') : null;
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_secondary_spectrum_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 5);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_surface_seidel_f32_u. */
    public static function surfaceSeidelF32U(Measured $curvature, Measured $indexBefore, Measured $indexAfter, MeasuredRay $marginal, MeasuredRay $chief): MeasuredOutSeidelSums
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $curvatureC = $curvature->toC($f, true);
        $indexBeforeC = $indexBefore->toC($f, true);
        $indexAfterC = $indexAfter->toC($f, true);
        $marginalC = $marginal->toC($f, true);
        $chiefC = $chief->toC($f, true);
        $out = $f->new('rm_paraxial_measured_out_seidel_sums_f32');
        $code = $f->rm_paraxial_surface_seidel_f32_u($curvatureC, $indexBeforeC, $indexAfterC, \FFI::addr($marginalC), \FFI::addr($chiefC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutSeidelSums::fromC($out);
    }

    /** Call the C function rm_paraxial_surface_seidel_f32_propagate. */
    public static function surfaceSeidelF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutSeidelSums
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 7);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 7);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 7);
        $gradC = $want ? $f->new('float[35]') : null;
        $out = $f->new('rm_paraxial_measured_out_seidel_sums_f32');
        $code = $f->rm_paraxial_surface_seidel_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 5, 7);
        }
        return MeasuredOutSeidelSums::fromC($out);
    }

    /** Call the C function rm_paraxial_stop_shift_seidel_f32_u. */
    public static function stopShiftSeidelF32U(MeasuredSeidelSums $sums, Measured $e): MeasuredOutSeidelSums
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $sumsC = $sums->toC($f, true);
        $eC = $e->toC($f, true);
        $out = $f->new('rm_paraxial_measured_out_seidel_sums_f32');
        $code = $f->rm_paraxial_stop_shift_seidel_f32_u(\FFI::addr($sumsC), $eC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutSeidelSums::fromC($out);
    }

    /** Call the C function rm_paraxial_stop_shift_seidel_f32_propagate. */
    public static function stopShiftSeidelF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutSeidelSums
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 6);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 6);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 6);
        $gradC = $want ? $f->new('float[30]') : null;
        $out = $f->new('rm_paraxial_measured_out_seidel_sums_f32');
        $code = $f->rm_paraxial_stop_shift_seidel_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 5, 6);
        }
        return MeasuredOutSeidelSums::fromC($out);
    }

    /** Call the C function rm_paraxial_thin_lens_seidel_f32_u. */
    public static function thinLensSeidelF32U(Measured $power, Measured $lensIndex, Measured $shape, Measured $position, Measured $height, Measured $lagrange): MeasuredOutSeidelSums
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $powerC = $power->toC($f, true);
        $lensIndexC = $lensIndex->toC($f, true);
        $shapeC = $shape->toC($f, true);
        $positionC = $position->toC($f, true);
        $heightC = $height->toC($f, true);
        $lagrangeC = $lagrange->toC($f, true);
        $out = $f->new('rm_paraxial_measured_out_seidel_sums_f32');
        $code = $f->rm_paraxial_thin_lens_seidel_f32_u($powerC, $lensIndexC, $shapeC, $positionC, $heightC, $lagrangeC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutSeidelSums::fromC($out);
    }

    /** Call the C function rm_paraxial_thin_lens_seidel_f32_propagate. */
    public static function thinLensSeidelF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutSeidelSums
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 6);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 6);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 6);
        $gradC = $want ? $f->new('float[30]') : null;
        $out = $f->new('rm_paraxial_measured_out_seidel_sums_f32');
        $code = $f->rm_paraxial_thin_lens_seidel_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 5, 6);
        }
        return MeasuredOutSeidelSums::fromC($out);
    }

    /** Call the C function rm_paraxial_best_form_shape_f32_u. */
    public static function bestFormShapeF32U(Measured $lensIndex, Measured $position): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $lensIndexC = $lensIndex->toC($f, true);
        $positionC = $position->toC($f, true);
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_best_form_shape_f32_u($lensIndexC, $positionC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_best_form_shape_f32_propagate. */
    public static function bestFormShapeF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 2);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 2);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 2);
        $gradC = $want ? $f->new('float[2]') : null;
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_best_form_shape_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 2);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_compose_f32_u. */
    public static function composeF32U(MeasuredRayMatrix $second, MeasuredRayMatrix $first): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $secondC = $second->toC($f, true);
        $firstC = $first->toC($f, true);
        $out = $f->new('rm_paraxial_measured_out_ray_matrix_f32');
        $code = $f->rm_paraxial_compose_f32_u(\FFI::addr($secondC), \FFI::addr($firstC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_compose_f32_propagate. */
    public static function composeF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 8);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 8);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 8);
        $gradC = $want ? $f->new('float[32]') : null;
        $out = $f->new('rm_paraxial_measured_out_ray_matrix_f32');
        $code = $f->rm_paraxial_compose_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 4, 8);
        }
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_trace_ray_f32_u. */
    public static function traceRayF32U(MeasuredRayMatrix $m, MeasuredRay $ray): MeasuredOutRay
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, true);
        $rayC = $ray->toC($f, true);
        $out = $f->new('rm_paraxial_measured_out_ray_f32');
        $code = $f->rm_paraxial_trace_ray_f32_u(\FFI::addr($mC), \FFI::addr($rayC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutRay::fromC($out);
    }

    /** Call the C function rm_paraxial_trace_ray_f32_propagate. */
    public static function traceRayF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutRay
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 6);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 6);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 6);
        $gradC = $want ? $f->new('float[12]') : null;
        $out = $f->new('rm_paraxial_measured_out_ray_f32');
        $code = $f->rm_paraxial_trace_ray_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 2, 6);
        }
        return MeasuredOutRay::fromC($out);
    }

    /** Call the C function rm_paraxial_determinant_f32_u. */
    public static function determinantF32U(MeasuredRayMatrix $m): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, true);
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_determinant_f32_u(\FFI::addr($mC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_determinant_f32_propagate. */
    public static function determinantF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 4);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 4);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 4);
        $gradC = $want ? $f->new('float[4]') : null;
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_determinant_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 4);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_matrix_power_f32_u. */
    public static function matrixPowerF32U(MeasuredRayMatrix $m, int $n): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, true);
        $n = Native::int('uint32_t', $n, 'n');
        $out = $f->new('rm_paraxial_measured_out_ray_matrix_f32');
        $code = $f->rm_paraxial_matrix_power_f32_u(\FFI::addr($mC), $n, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_matrix_power_f32_propagate. */
    public static function matrixPowerF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null, int $n): MeasuredOutRayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 4);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 4);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 4);
        $gradC = $want ? $f->new('float[16]') : null;
        $n = Native::int('uint32_t', $n, 'n');
        $out = $f->new('rm_paraxial_measured_out_ray_matrix_f32');
        $code = $f->rm_paraxial_matrix_power_f32_propagate($valuesC, $stdDevC, $corrC, $n, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 4, 4);
        }
        return MeasuredOutRayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_transform_q_f32_u. */
    public static function transformQF32U(MeasuredRayMatrix $m, MeasuredComplex $q): MeasuredOutComplex
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, true);
        $qC = $q->toC($f, true);
        $out = $f->new('rm_paraxial_measured_out_complex_f32');
        $code = $f->rm_paraxial_transform_q_f32_u(\FFI::addr($mC), \FFI::addr($qC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutComplex::fromC($out);
    }

    /** Call the C function rm_paraxial_transform_q_f32_propagate. */
    public static function transformQF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutComplex
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 6);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 6);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 6);
        $gradC = $want ? $f->new('float[12]') : null;
        $out = $f->new('rm_paraxial_measured_out_complex_f32');
        $code = $f->rm_paraxial_transform_q_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 2, 6);
        }
        return MeasuredOutComplex::fromC($out);
    }

    /** Call the C function rm_paraxial_mode_overlap_f32_u. */
    public static function modeOverlapF32U(MeasuredComplex $q1, MeasuredComplex $q2): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $q1C = $q1->toC($f, true);
        $q2C = $q2->toC($f, true);
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_mode_overlap_f32_u(\FFI::addr($q1C), \FFI::addr($q2C), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_mode_overlap_f32_propagate. */
    public static function modeOverlapF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 4);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 4);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 4);
        $gradC = $want ? $f->new('float[4]') : null;
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_mode_overlap_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 4);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_round_trip_q_f32_u. */
    public static function roundTripQF32U(MeasuredRayMatrix $m): MeasuredOutComplex
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, true);
        $out = $f->new('rm_paraxial_measured_out_complex_f32');
        $code = $f->rm_paraxial_round_trip_q_f32_u(\FFI::addr($mC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOutComplex::fromC($out);
    }

    /** Call the C function rm_paraxial_round_trip_q_f32_propagate. */
    public static function roundTripQF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOutComplex
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 4);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 4);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 4);
        $gradC = $want ? $f->new('float[8]') : null;
        $out = $f->new('rm_paraxial_measured_out_complex_f32');
        $code = $f->rm_paraxial_round_trip_q_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 2, 4);
        }
        return MeasuredOutComplex::fromC($out);
    }

    /** Call the C function rm_paraxial_round_trip_gouy_f32_u. */
    public static function roundTripGouyF32U(MeasuredRayMatrix $m): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, true);
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_round_trip_gouy_f32_u(\FFI::addr($mC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_round_trip_gouy_f32_propagate. */
    public static function roundTripGouyF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 4);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 4);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 4);
        $gradC = $want ? $f->new('float[4]') : null;
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_round_trip_gouy_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 4);
        }
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_round_trip_stability_f32_u. */
    public static function roundTripStabilityF32U(MeasuredRayMatrix $m): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, true);
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_round_trip_stability_f32_u(\FFI::addr($mC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return MeasuredOut::fromC($out);
    }

    /** Call the C function rm_paraxial_round_trip_stability_f32_propagate. */
    public static function roundTripStabilityF32Propagate(array $values, array $stdDev, ?array $corr = null, ?array &$gradient = null): MeasuredOut
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $want = func_num_args() > 3;
        $valuesC = Native::floats($f, 'float', $values, 'values', 4);
        $stdDevC = Native::floats($f, 'float', $stdDev, 'stdDev', 4);
        $corrC = $corr === null ? null : Native::matrix($f, 'float', $corr, 4);
        $gradC = $want ? $f->new('float[4]') : null;
        $out = $f->new('rm_measured_out_f32');
        $code = $f->rm_paraxial_round_trip_stability_f32_propagate($valuesC, $stdDevC, $corrC, \FFI::addr($out), $gradC, \FFI::addr($d));
        Native::check($f, $code, $d);
        if ($want) {
            $gradient = Native::rows($gradC, 1, 4);
        }
        return MeasuredOut::fromC($out);
    }
}
