<?php
// DO NOT EDIT: written by tools/gen_php.py from the C headers.
declare(strict_types=1);

namespace RiceMath\Paraxial;

/** Static methods that call the C library. */
final class Paraxial
{
    /** Call the C function rm_paraxial_propagation. */
    public static function propagation(float $distance): RayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('rm_paraxial_ray_matrix');
        $code = $f->rm_paraxial_propagation($distance, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return RayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_propagation_f32. */
    public static function propagationF32(float $distance): RayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('rm_paraxial_ray_matrix_f32');
        $code = $f->rm_paraxial_propagation_f32($distance, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return RayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_thin_lens. */
    public static function thinLens(float $focalLength): RayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('rm_paraxial_ray_matrix');
        $code = $f->rm_paraxial_thin_lens($focalLength, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return RayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_thin_lens_f32. */
    public static function thinLensF32(float $focalLength): RayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('rm_paraxial_ray_matrix_f32');
        $code = $f->rm_paraxial_thin_lens_f32($focalLength, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return RayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_curved_mirror. */
    public static function curvedMirror(float $curvature): RayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('rm_paraxial_ray_matrix');
        $code = $f->rm_paraxial_curved_mirror($curvature, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return RayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_curved_mirror_f32. */
    public static function curvedMirrorF32(float $curvature): RayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('rm_paraxial_ray_matrix_f32');
        $code = $f->rm_paraxial_curved_mirror_f32($curvature, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return RayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_curved_interface. */
    public static function curvedInterface(float $curvature, float $indexBefore, float $indexAfter): RayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('rm_paraxial_ray_matrix');
        $code = $f->rm_paraxial_curved_interface($curvature, $indexBefore, $indexAfter, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return RayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_curved_interface_f32. */
    public static function curvedInterfaceF32(float $curvature, float $indexBefore, float $indexAfter): RayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('rm_paraxial_ray_matrix_f32');
        $code = $f->rm_paraxial_curved_interface_f32($curvature, $indexBefore, $indexAfter, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return RayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_compose. */
    public static function compose(RayMatrix $second, RayMatrix $first): RayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $secondC = $second->toC($f, false);
        $firstC = $first->toC($f, false);
        $out = $f->new('rm_paraxial_ray_matrix');
        $code = $f->rm_paraxial_compose(\FFI::addr($secondC), \FFI::addr($firstC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return RayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_compose_f32. */
    public static function composeF32(RayMatrix $second, RayMatrix $first): RayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $secondC = $second->toC($f, true);
        $firstC = $first->toC($f, true);
        $out = $f->new('rm_paraxial_ray_matrix_f32');
        $code = $f->rm_paraxial_compose_f32(\FFI::addr($secondC), \FFI::addr($firstC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return RayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_trace_ray. */
    public static function traceRay(RayMatrix $m, Ray $ray): Ray
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, false);
        $rayC = $ray->toC($f, false);
        $out = $f->new('rm_paraxial_ray');
        $code = $f->rm_paraxial_trace_ray(\FFI::addr($mC), \FFI::addr($rayC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return Ray::fromC($out);
    }

    /** Call the C function rm_paraxial_trace_ray_f32. */
    public static function traceRayF32(RayMatrix $m, Ray $ray): Ray
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, true);
        $rayC = $ray->toC($f, true);
        $out = $f->new('rm_paraxial_ray_f32');
        $code = $f->rm_paraxial_trace_ray_f32(\FFI::addr($mC), \FFI::addr($rayC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return Ray::fromC($out);
    }

    /** Call the C function rm_paraxial_determinant. */
    public static function determinant(RayMatrix $m): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, false);
        $out = $f->new('double');
        $code = $f->rm_paraxial_determinant(\FFI::addr($mC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_determinant_f32. */
    public static function determinantF32(RayMatrix $m): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, true);
        $out = $f->new('float');
        $code = $f->rm_paraxial_determinant_f32(\FFI::addr($mC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_rayleigh_range. */
    public static function rayleighRange(float $waistRadius, float $wavelength, float $index): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('double');
        $code = $f->rm_paraxial_rayleigh_range($waistRadius, $wavelength, $index, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_rayleigh_range_f32. */
    public static function rayleighRangeF32(float $waistRadius, float $wavelength, float $index): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('float');
        $code = $f->rm_paraxial_rayleigh_range_f32($waistRadius, $wavelength, $index, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_beam_radius. */
    public static function beamRadius(float $waistRadius, float $rayleighRange, float $z): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('double');
        $code = $f->rm_paraxial_beam_radius($waistRadius, $rayleighRange, $z, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_beam_radius_f32. */
    public static function beamRadiusF32(float $waistRadius, float $rayleighRange, float $z): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('float');
        $code = $f->rm_paraxial_beam_radius_f32($waistRadius, $rayleighRange, $z, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_wavefront_curvature. */
    public static function wavefrontCurvature(float $rayleighRange, float $z): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('double');
        $code = $f->rm_paraxial_wavefront_curvature($rayleighRange, $z, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_wavefront_curvature_f32. */
    public static function wavefrontCurvatureF32(float $rayleighRange, float $z): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('float');
        $code = $f->rm_paraxial_wavefront_curvature_f32($rayleighRange, $z, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_gouy_phase. */
    public static function gouyPhase(float $rayleighRange, float $z): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('double');
        $code = $f->rm_paraxial_gouy_phase($rayleighRange, $z, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_gouy_phase_f32. */
    public static function gouyPhaseF32(float $rayleighRange, float $z): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('float');
        $code = $f->rm_paraxial_gouy_phase_f32($rayleighRange, $z, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_divergence_half_angle. */
    public static function divergenceHalfAngle(float $waistRadius, float $wavelength, float $index): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('double');
        $code = $f->rm_paraxial_divergence_half_angle($waistRadius, $wavelength, $index, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_divergence_half_angle_f32. */
    public static function divergenceHalfAngleF32(float $waistRadius, float $wavelength, float $index): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('float');
        $code = $f->rm_paraxial_divergence_half_angle_f32($waistRadius, $wavelength, $index, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_waist_from_beam. */
    public static function waistFromBeam(float $beamRadius, float $curvature, float $wavelength, float $index): Waist
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('rm_paraxial_waist');
        $code = $f->rm_paraxial_waist_from_beam($beamRadius, $curvature, $wavelength, $index, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return Waist::fromC($out);
    }

    /** Call the C function rm_paraxial_waist_from_beam_f32. */
    public static function waistFromBeamF32(float $beamRadius, float $curvature, float $wavelength, float $index): Waist
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('rm_paraxial_waist_f32');
        $code = $f->rm_paraxial_waist_from_beam_f32($beamRadius, $curvature, $wavelength, $index, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return Waist::fromC($out);
    }

    /** Call the C function rm_paraxial_transform_q. */
    public static function transformQ(RayMatrix $m, Complex $q): Complex
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, false);
        $qC = $q->toC($f, false);
        $out = $f->new('rm_paraxial_complex');
        $code = $f->rm_paraxial_transform_q(\FFI::addr($mC), \FFI::addr($qC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return Complex::fromC($out);
    }

    /** Call the C function rm_paraxial_transform_q_f32. */
    public static function transformQF32(RayMatrix $m, Complex $q): Complex
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, true);
        $qC = $q->toC($f, true);
        $out = $f->new('rm_paraxial_complex_f32');
        $code = $f->rm_paraxial_transform_q_f32(\FFI::addr($mC), \FFI::addr($qC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return Complex::fromC($out);
    }

    /** Call the C function rm_paraxial_waist_after_system. */
    public static function waistAfterSystem(RayMatrix $m, Waist $waist, float $wavelength, float $indexIn, float $indexOut): Waist
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, false);
        $waistC = $waist->toC($f, false);
        $out = $f->new('rm_paraxial_waist');
        $code = $f->rm_paraxial_waist_after_system(\FFI::addr($mC), \FFI::addr($waistC), $wavelength, $indexIn, $indexOut, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return Waist::fromC($out);
    }

    /** Call the C function rm_paraxial_waist_after_system_f32. */
    public static function waistAfterSystemF32(RayMatrix $m, Waist $waist, float $wavelength, float $indexIn, float $indexOut): Waist
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, true);
        $waistC = $waist->toC($f, true);
        $out = $f->new('rm_paraxial_waist_f32');
        $code = $f->rm_paraxial_waist_after_system_f32(\FFI::addr($mC), \FFI::addr($waistC), $wavelength, $indexIn, $indexOut, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return Waist::fromC($out);
    }

    /** Call the C function rm_paraxial_g_parameter. */
    public static function gParameter(float $length, float $curvature): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('double');
        $code = $f->rm_paraxial_g_parameter($length, $curvature, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_g_parameter_f32. */
    public static function gParameterF32(float $length, float $curvature): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('float');
        $code = $f->rm_paraxial_g_parameter_f32($length, $curvature, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_cavity_waist. */
    public static function cavityWaist(float $length, float $curvature1, float $curvature2, float $wavelength): Waist
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('rm_paraxial_waist');
        $code = $f->rm_paraxial_cavity_waist($length, $curvature1, $curvature2, $wavelength, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return Waist::fromC($out);
    }

    /** Call the C function rm_paraxial_cavity_waist_f32. */
    public static function cavityWaistF32(float $length, float $curvature1, float $curvature2, float $wavelength): Waist
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('rm_paraxial_waist_f32');
        $code = $f->rm_paraxial_cavity_waist_f32($length, $curvature1, $curvature2, $wavelength, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return Waist::fromC($out);
    }

    /** Call the C function rm_paraxial_gouy_phase_one_pass. */
    public static function gouyPhaseOnePass(float $length, float $curvature1, float $curvature2): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('double');
        $code = $f->rm_paraxial_gouy_phase_one_pass($length, $curvature1, $curvature2, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_gouy_phase_one_pass_f32. */
    public static function gouyPhaseOnePassF32(float $length, float $curvature1, float $curvature2): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('float');
        $code = $f->rm_paraxial_gouy_phase_one_pass_f32($length, $curvature1, $curvature2, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_thick_lens_matrix. */
    public static function thickLensMatrix(float $curvature1, float $curvature2, float $thickness, float $lensIndex, float $mediumIndex): RayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('rm_paraxial_ray_matrix');
        $code = $f->rm_paraxial_thick_lens_matrix($curvature1, $curvature2, $thickness, $lensIndex, $mediumIndex, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return RayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_thick_lens_matrix_f32. */
    public static function thickLensMatrixF32(float $curvature1, float $curvature2, float $thickness, float $lensIndex, float $mediumIndex): RayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('rm_paraxial_ray_matrix_f32');
        $code = $f->rm_paraxial_thick_lens_matrix_f32($curvature1, $curvature2, $thickness, $lensIndex, $mediumIndex, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return RayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_thick_lens_focal_length. */
    public static function thickLensFocalLength(float $curvature1, float $curvature2, float $thickness, float $lensIndex, float $mediumIndex): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('double');
        $code = $f->rm_paraxial_thick_lens_focal_length($curvature1, $curvature2, $thickness, $lensIndex, $mediumIndex, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_thick_lens_focal_length_f32. */
    public static function thickLensFocalLengthF32(float $curvature1, float $curvature2, float $thickness, float $lensIndex, float $mediumIndex): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('float');
        $code = $f->rm_paraxial_thick_lens_focal_length_f32($curvature1, $curvature2, $thickness, $lensIndex, $mediumIndex, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_thin_lens_image. */
    public static function thinLensImage(float $focalLength, float $objectDistance): Image
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('rm_paraxial_image');
        $code = $f->rm_paraxial_thin_lens_image($focalLength, $objectDistance, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return Image::fromC($out);
    }

    /** Call the C function rm_paraxial_thin_lens_image_f32. */
    public static function thinLensImageF32(float $focalLength, float $objectDistance): Image
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('rm_paraxial_image_f32');
        $code = $f->rm_paraxial_thin_lens_image_f32($focalLength, $objectDistance, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return Image::fromC($out);
    }

    /** Call the C function rm_paraxial_cardinal_points. */
    public static function cardinalPoints(RayMatrix $m, float $indexIn, float $indexOut): CardinalPointsResult
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, false);
        $out = $f->new('rm_paraxial_cardinal_points_result');
        $code = $f->rm_paraxial_cardinal_points(\FFI::addr($mC), $indexIn, $indexOut, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return CardinalPointsResult::fromC($out);
    }

    /** Call the C function rm_paraxial_cardinal_points_f32. */
    public static function cardinalPointsF32(RayMatrix $m, float $indexIn, float $indexOut): CardinalPointsResult
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, true);
        $out = $f->new('rm_paraxial_cardinal_points_result_f32');
        $code = $f->rm_paraxial_cardinal_points_f32(\FFI::addr($mC), $indexIn, $indexOut, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return CardinalPointsResult::fromC($out);
    }

    /** Call the C function rm_paraxial_surface_seidel. */
    public static function surfaceSeidel(float $curvature, float $indexBefore, float $indexAfter, Ray $marginal, Ray $chief): SeidelSums
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $marginalC = $marginal->toC($f, false);
        $chiefC = $chief->toC($f, false);
        $out = $f->new('rm_paraxial_seidel_sums');
        $code = $f->rm_paraxial_surface_seidel($curvature, $indexBefore, $indexAfter, \FFI::addr($marginalC), \FFI::addr($chiefC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return SeidelSums::fromC($out);
    }

    /** Call the C function rm_paraxial_surface_seidel_f32. */
    public static function surfaceSeidelF32(float $curvature, float $indexBefore, float $indexAfter, Ray $marginal, Ray $chief): SeidelSums
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $marginalC = $marginal->toC($f, true);
        $chiefC = $chief->toC($f, true);
        $out = $f->new('rm_paraxial_seidel_sums_f32');
        $code = $f->rm_paraxial_surface_seidel_f32($curvature, $indexBefore, $indexAfter, \FFI::addr($marginalC), \FFI::addr($chiefC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return SeidelSums::fromC($out);
    }

    /** Call the C function rm_paraxial_grin_medium. */
    public static function grinMedium(float $length, float $gradient): RayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('rm_paraxial_ray_matrix');
        $code = $f->rm_paraxial_grin_medium($length, $gradient, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return RayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_grin_medium_f32. */
    public static function grinMediumF32(float $length, float $gradient): RayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('rm_paraxial_ray_matrix_f32');
        $code = $f->rm_paraxial_grin_medium_f32($length, $gradient, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return RayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_real_refract. */
    public static function realRefract(float $curvature, float $indexBefore, float $indexAfter, Ray $ray): Ray
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $rayC = $ray->toC($f, false);
        $out = $f->new('rm_paraxial_ray');
        $code = $f->rm_paraxial_real_refract($curvature, $indexBefore, $indexAfter, \FFI::addr($rayC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return Ray::fromC($out);
    }

    /** Call the C function rm_paraxial_real_refract_f32. */
    public static function realRefractF32(float $curvature, float $indexBefore, float $indexAfter, Ray $ray): Ray
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $rayC = $ray->toC($f, true);
        $out = $f->new('rm_paraxial_ray_f32');
        $code = $f->rm_paraxial_real_refract_f32($curvature, $indexBefore, $indexAfter, \FFI::addr($rayC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return Ray::fromC($out);
    }

    /** Call the C function rm_paraxial_real_transfer. */
    public static function realTransfer(float $distance, Ray $ray): Ray
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $rayC = $ray->toC($f, false);
        $out = $f->new('rm_paraxial_ray');
        $code = $f->rm_paraxial_real_transfer($distance, \FFI::addr($rayC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return Ray::fromC($out);
    }

    /** Call the C function rm_paraxial_real_transfer_f32. */
    public static function realTransferF32(float $distance, Ray $ray): Ray
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $rayC = $ray->toC($f, true);
        $out = $f->new('rm_paraxial_ray_f32');
        $code = $f->rm_paraxial_real_transfer_f32($distance, \FFI::addr($rayC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return Ray::fromC($out);
    }

    /** Call the C function rm_paraxial_abbe_number. */
    public static function abbeNumber(float $indexD, float $indexF, float $indexC): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('double');
        $code = $f->rm_paraxial_abbe_number($indexD, $indexF, $indexC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_abbe_number_f32. */
    public static function abbeNumberF32(float $indexD, float $indexF, float $indexC): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('float');
        $code = $f->rm_paraxial_abbe_number_f32($indexD, $indexF, $indexC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_partial_dispersion. */
    public static function partialDispersion(float $indexShort, float $indexLong, float $indexF, float $indexC): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('double');
        $code = $f->rm_paraxial_partial_dispersion($indexShort, $indexLong, $indexF, $indexC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_partial_dispersion_f32. */
    public static function partialDispersionF32(float $indexShort, float $indexLong, float $indexF, float $indexC): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('float');
        $code = $f->rm_paraxial_partial_dispersion_f32($indexShort, $indexLong, $indexF, $indexC, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_axial_colour. */
    public static function axialColour(float $focalLength, float $abbe): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('double');
        $code = $f->rm_paraxial_axial_colour($focalLength, $abbe, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_axial_colour_f32. */
    public static function axialColourF32(float $focalLength, float $abbe): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('float');
        $code = $f->rm_paraxial_axial_colour_f32($focalLength, $abbe, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_secondary_spectrum. */
    public static function secondarySpectrum(float $focalLength, float $partial1, float $abbe1, float $partial2, float $abbe2): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('double');
        $code = $f->rm_paraxial_secondary_spectrum($focalLength, $partial1, $abbe1, $partial2, $abbe2, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_secondary_spectrum_f32. */
    public static function secondarySpectrumF32(float $focalLength, float $partial1, float $abbe1, float $partial2, float $abbe2): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('float');
        $code = $f->rm_paraxial_secondary_spectrum_f32($focalLength, $partial1, $abbe1, $partial2, $abbe2, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_stop_shift_seidel. */
    public static function stopShiftSeidel(SeidelSums $sums, float $e): SeidelSums
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $sumsC = $sums->toC($f, false);
        $out = $f->new('rm_paraxial_seidel_sums');
        $code = $f->rm_paraxial_stop_shift_seidel(\FFI::addr($sumsC), $e, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return SeidelSums::fromC($out);
    }

    /** Call the C function rm_paraxial_stop_shift_seidel_f32. */
    public static function stopShiftSeidelF32(SeidelSums $sums, float $e): SeidelSums
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $sumsC = $sums->toC($f, true);
        $out = $f->new('rm_paraxial_seidel_sums_f32');
        $code = $f->rm_paraxial_stop_shift_seidel_f32(\FFI::addr($sumsC), $e, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return SeidelSums::fromC($out);
    }

    /** Call the C function rm_paraxial_thin_lens_seidel. */
    public static function thinLensSeidel(float $power, float $lensIndex, float $shape, float $position, float $height, float $lagrange): SeidelSums
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('rm_paraxial_seidel_sums');
        $code = $f->rm_paraxial_thin_lens_seidel($power, $lensIndex, $shape, $position, $height, $lagrange, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return SeidelSums::fromC($out);
    }

    /** Call the C function rm_paraxial_thin_lens_seidel_f32. */
    public static function thinLensSeidelF32(float $power, float $lensIndex, float $shape, float $position, float $height, float $lagrange): SeidelSums
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('rm_paraxial_seidel_sums_f32');
        $code = $f->rm_paraxial_thin_lens_seidel_f32($power, $lensIndex, $shape, $position, $height, $lagrange, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return SeidelSums::fromC($out);
    }

    /** Call the C function rm_paraxial_best_form_shape. */
    public static function bestFormShape(float $lensIndex, float $position): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('double');
        $code = $f->rm_paraxial_best_form_shape($lensIndex, $position, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_best_form_shape_f32. */
    public static function bestFormShapeF32(float $lensIndex, float $position): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('float');
        $code = $f->rm_paraxial_best_form_shape_f32($lensIndex, $position, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_mode_overlap. */
    public static function modeOverlap(Complex $q1, Complex $q2): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $q1C = $q1->toC($f, false);
        $q2C = $q2->toC($f, false);
        $out = $f->new('double');
        $code = $f->rm_paraxial_mode_overlap(\FFI::addr($q1C), \FFI::addr($q2C), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_mode_overlap_f32. */
    public static function modeOverlapF32(Complex $q1, Complex $q2): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $q1C = $q1->toC($f, true);
        $q2C = $q2->toC($f, true);
        $out = $f->new('float');
        $code = $f->rm_paraxial_mode_overlap_f32(\FFI::addr($q1C), \FFI::addr($q2C), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_system_image. */
    public static function systemImage(RayMatrix $m, float $objectDistance): Image
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, false);
        $out = $f->new('rm_paraxial_image');
        $code = $f->rm_paraxial_system_image(\FFI::addr($mC), $objectDistance, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return Image::fromC($out);
    }

    /** Call the C function rm_paraxial_system_image_f32. */
    public static function systemImageF32(RayMatrix $m, float $objectDistance): Image
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, true);
        $out = $f->new('rm_paraxial_image_f32');
        $code = $f->rm_paraxial_system_image_f32(\FFI::addr($mC), $objectDistance, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return Image::fromC($out);
    }

    /** Call the C function rm_paraxial_matrix_from_cardinal. */
    public static function matrixFromCardinal(float $power, float $frontPrincipalPoint, float $backPrincipalPoint, float $indexIn, float $indexOut): RayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('rm_paraxial_ray_matrix');
        $code = $f->rm_paraxial_matrix_from_cardinal($power, $frontPrincipalPoint, $backPrincipalPoint, $indexIn, $indexOut, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return RayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_matrix_from_cardinal_f32. */
    public static function matrixFromCardinalF32(float $power, float $frontPrincipalPoint, float $backPrincipalPoint, float $indexIn, float $indexOut): RayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('rm_paraxial_ray_matrix_f32');
        $code = $f->rm_paraxial_matrix_from_cardinal_f32($power, $frontPrincipalPoint, $backPrincipalPoint, $indexIn, $indexOut, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return RayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_round_trip_stability. */
    public static function roundTripStability(RayMatrix $m): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, false);
        $out = $f->new('double');
        $code = $f->rm_paraxial_round_trip_stability(\FFI::addr($mC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_round_trip_stability_f32. */
    public static function roundTripStabilityF32(RayMatrix $m): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, true);
        $out = $f->new('float');
        $code = $f->rm_paraxial_round_trip_stability_f32(\FFI::addr($mC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_round_trip_q. */
    public static function roundTripQ(RayMatrix $m): Complex
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, false);
        $out = $f->new('rm_paraxial_complex');
        $code = $f->rm_paraxial_round_trip_q(\FFI::addr($mC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return Complex::fromC($out);
    }

    /** Call the C function rm_paraxial_round_trip_q_f32. */
    public static function roundTripQF32(RayMatrix $m): Complex
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, true);
        $out = $f->new('rm_paraxial_complex_f32');
        $code = $f->rm_paraxial_round_trip_q_f32(\FFI::addr($mC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return Complex::fromC($out);
    }

    /** Call the C function rm_paraxial_round_trip_gouy. */
    public static function roundTripGouy(RayMatrix $m): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, false);
        $out = $f->new('double');
        $code = $f->rm_paraxial_round_trip_gouy(\FFI::addr($mC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_round_trip_gouy_f32. */
    public static function roundTripGouyF32(RayMatrix $m): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, true);
        $out = $f->new('float');
        $code = $f->rm_paraxial_round_trip_gouy_f32(\FFI::addr($mC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_rayleigh_range_m2. */
    public static function rayleighRangeM2(float $waistRadius, float $wavelength, float $index, float $m2): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('double');
        $code = $f->rm_paraxial_rayleigh_range_m2($waistRadius, $wavelength, $index, $m2, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_rayleigh_range_m2_f32. */
    public static function rayleighRangeM2F32(float $waistRadius, float $wavelength, float $index, float $m2): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('float');
        $code = $f->rm_paraxial_rayleigh_range_m2_f32($waistRadius, $wavelength, $index, $m2, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_divergence_half_angle_m2. */
    public static function divergenceHalfAngleM2(float $waistRadius, float $wavelength, float $index, float $m2): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('double');
        $code = $f->rm_paraxial_divergence_half_angle_m2($waistRadius, $wavelength, $index, $m2, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_divergence_half_angle_m2_f32. */
    public static function divergenceHalfAngleM2F32(float $waistRadius, float $wavelength, float $index, float $m2): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('float');
        $code = $f->rm_paraxial_divergence_half_angle_m2_f32($waistRadius, $wavelength, $index, $m2, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_gouy_phase_hermite_gauss. */
    public static function gouyPhaseHermiteGauss(float $rayleighRange, float $z, int $m, int $n): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $m = Native::int('uint32_t', $m, 'm');
        $n = Native::int('uint32_t', $n, 'n');
        $out = $f->new('double');
        $code = $f->rm_paraxial_gouy_phase_hermite_gauss($rayleighRange, $z, $m, $n, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_gouy_phase_hermite_gauss_f32. */
    public static function gouyPhaseHermiteGaussF32(float $rayleighRange, float $z, int $m, int $n): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $m = Native::int('uint32_t', $m, 'm');
        $n = Native::int('uint32_t', $n, 'n');
        $out = $f->new('float');
        $code = $f->rm_paraxial_gouy_phase_hermite_gauss_f32($rayleighRange, $z, $m, $n, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_gouy_phase_laguerre_gauss. */
    public static function gouyPhaseLaguerreGauss(float $rayleighRange, float $z, int $p, int $l): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $p = Native::int('uint32_t', $p, 'p');
        $l = Native::int('int32_t', $l, 'l');
        $out = $f->new('double');
        $code = $f->rm_paraxial_gouy_phase_laguerre_gauss($rayleighRange, $z, $p, $l, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_gouy_phase_laguerre_gauss_f32. */
    public static function gouyPhaseLaguerreGaussF32(float $rayleighRange, float $z, int $p, int $l): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $p = Native::int('uint32_t', $p, 'p');
        $l = Native::int('int32_t', $l, 'l');
        $out = $f->new('float');
        $code = $f->rm_paraxial_gouy_phase_laguerre_gauss_f32($rayleighRange, $z, $p, $l, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_matrix_power. */
    public static function matrixPower(RayMatrix $m, int $n): RayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, false);
        $n = Native::int('uint32_t', $n, 'n');
        $out = $f->new('rm_paraxial_ray_matrix');
        $code = $f->rm_paraxial_matrix_power(\FFI::addr($mC), $n, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return RayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_matrix_power_f32. */
    public static function matrixPowerF32(RayMatrix $m, int $n): RayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $mC = $m->toC($f, true);
        $n = Native::int('uint32_t', $n, 'n');
        $out = $f->new('rm_paraxial_ray_matrix_f32');
        $code = $f->rm_paraxial_matrix_power_f32(\FFI::addr($mC), $n, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return RayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_hermite_gauss_amplitude. */
    public static function hermiteGaussAmplitude(int $l, int $m, float $x, float $y, float $z, float $waistRadius, float $wavelength, float $index): Complex
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $l = Native::int('uint32_t', $l, 'l');
        $m = Native::int('uint32_t', $m, 'm');
        $out = $f->new('rm_paraxial_complex');
        $code = $f->rm_paraxial_hermite_gauss_amplitude($l, $m, $x, $y, $z, $waistRadius, $wavelength, $index, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return Complex::fromC($out);
    }

    /** Call the C function rm_paraxial_hermite_gauss_amplitude_f32. */
    public static function hermiteGaussAmplitudeF32(int $l, int $m, float $x, float $y, float $z, float $waistRadius, float $wavelength, float $index): Complex
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $l = Native::int('uint32_t', $l, 'l');
        $m = Native::int('uint32_t', $m, 'm');
        $out = $f->new('rm_paraxial_complex_f32');
        $code = $f->rm_paraxial_hermite_gauss_amplitude_f32($l, $m, $x, $y, $z, $waistRadius, $wavelength, $index, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return Complex::fromC($out);
    }

    /** Call the C function rm_paraxial_hermite_gauss_intensity. */
    public static function hermiteGaussIntensity(int $l, int $m, float $x, float $y, float $z, float $waistRadius, float $wavelength, float $index): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $l = Native::int('uint32_t', $l, 'l');
        $m = Native::int('uint32_t', $m, 'm');
        $out = $f->new('double');
        $code = $f->rm_paraxial_hermite_gauss_intensity($l, $m, $x, $y, $z, $waistRadius, $wavelength, $index, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_hermite_gauss_intensity_f32. */
    public static function hermiteGaussIntensityF32(int $l, int $m, float $x, float $y, float $z, float $waistRadius, float $wavelength, float $index): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $l = Native::int('uint32_t', $l, 'l');
        $m = Native::int('uint32_t', $m, 'm');
        $out = $f->new('float');
        $code = $f->rm_paraxial_hermite_gauss_intensity_f32($l, $m, $x, $y, $z, $waistRadius, $wavelength, $index, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_laguerre_gauss_amplitude. */
    public static function laguerreGaussAmplitude(int $p, int $l, float $r, float $phi, float $z, float $waistRadius, float $wavelength, float $index): Complex
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $p = Native::int('uint32_t', $p, 'p');
        $l = Native::int('int32_t', $l, 'l');
        $out = $f->new('rm_paraxial_complex');
        $code = $f->rm_paraxial_laguerre_gauss_amplitude($p, $l, $r, $phi, $z, $waistRadius, $wavelength, $index, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return Complex::fromC($out);
    }

    /** Call the C function rm_paraxial_laguerre_gauss_amplitude_f32. */
    public static function laguerreGaussAmplitudeF32(int $p, int $l, float $r, float $phi, float $z, float $waistRadius, float $wavelength, float $index): Complex
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $p = Native::int('uint32_t', $p, 'p');
        $l = Native::int('int32_t', $l, 'l');
        $out = $f->new('rm_paraxial_complex_f32');
        $code = $f->rm_paraxial_laguerre_gauss_amplitude_f32($p, $l, $r, $phi, $z, $waistRadius, $wavelength, $index, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return Complex::fromC($out);
    }

    /** Call the C function rm_paraxial_laguerre_gauss_intensity. */
    public static function laguerreGaussIntensity(int $p, int $l, float $r, float $phi, float $z, float $waistRadius, float $wavelength, float $index): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $p = Native::int('uint32_t', $p, 'p');
        $l = Native::int('int32_t', $l, 'l');
        $out = $f->new('double');
        $code = $f->rm_paraxial_laguerre_gauss_intensity($p, $l, $r, $phi, $z, $waistRadius, $wavelength, $index, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_laguerre_gauss_intensity_f32. */
    public static function laguerreGaussIntensityF32(int $p, int $l, float $r, float $phi, float $z, float $waistRadius, float $wavelength, float $index): float
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $p = Native::int('uint32_t', $p, 'p');
        $l = Native::int('int32_t', $l, 'l');
        $out = $f->new('float');
        $code = $f->rm_paraxial_laguerre_gauss_intensity_f32($p, $l, $r, $phi, $z, $waistRadius, $wavelength, $index, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return $out->cdata;
    }

    /** Call the C function rm_paraxial_elliptical_gauss_amplitude. */
    public static function ellipticalGaussAmplitude(float $x, float $y, float $z, float $waistX, float $waistY, float $z0X, float $z0Y, float $wavelength, float $index): Complex
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('rm_paraxial_complex');
        $code = $f->rm_paraxial_elliptical_gauss_amplitude($x, $y, $z, $waistX, $waistY, $z0X, $z0Y, $wavelength, $index, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return Complex::fromC($out);
    }

    /** Call the C function rm_paraxial_elliptical_gauss_amplitude_f32. */
    public static function ellipticalGaussAmplitudeF32(float $x, float $y, float $z, float $waistX, float $waistY, float $z0X, float $z0Y, float $wavelength, float $index): Complex
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $out = $f->new('rm_paraxial_complex_f32');
        $code = $f->rm_paraxial_elliptical_gauss_amplitude_f32($x, $y, $z, $waistX, $waistY, $z0X, $z0Y, $wavelength, $index, \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return Complex::fromC($out);
    }

    /** Call the C function rm_paraxial_mirror_spot_radii. */
    public static function mirrorSpotRadii(float $length, float $curvature1, float $curvature2, float $wavelength): MirrorSpotRadiiResult
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $outMirror1 = $f->new('double');
        $outMirror2 = $f->new('double');
        $code = $f->rm_paraxial_mirror_spot_radii($length, $curvature1, $curvature2, $wavelength, \FFI::addr($outMirror1), \FFI::addr($outMirror2), \FFI::addr($d));
        Native::check($f, $code, $d);
        return new MirrorSpotRadiiResult(mirror1: $outMirror1->cdata, mirror2: $outMirror2->cdata);
    }

    /** Call the C function rm_paraxial_mirror_spot_radii_f32. */
    public static function mirrorSpotRadiiF32(float $length, float $curvature1, float $curvature2, float $wavelength): MirrorSpotRadiiResult
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $outMirror1 = $f->new('float');
        $outMirror2 = $f->new('float');
        $code = $f->rm_paraxial_mirror_spot_radii_f32($length, $curvature1, $curvature2, $wavelength, \FFI::addr($outMirror1), \FFI::addr($outMirror2), \FFI::addr($d));
        Native::check($f, $code, $d);
        return new MirrorSpotRadiiResult(mirror1: $outMirror1->cdata, mirror2: $outMirror2->cdata);
    }

    /** Call the C function rm_paraxial_mode_matching_distances. */
    public static function modeMatchingDistances(float $waistIn, float $waistOut, float $focalLength, float $wavelength, float $index): ModeMatchingDistancesResult
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $outDistanceIn = $f->new('double');
        $outDistanceOut = $f->new('double');
        $code = $f->rm_paraxial_mode_matching_distances($waistIn, $waistOut, $focalLength, $wavelength, $index, \FFI::addr($outDistanceIn), \FFI::addr($outDistanceOut), \FFI::addr($d));
        Native::check($f, $code, $d);
        return new ModeMatchingDistancesResult(distanceIn: $outDistanceIn->cdata, distanceOut: $outDistanceOut->cdata);
    }

    /** Call the C function rm_paraxial_mode_matching_distances_f32. */
    public static function modeMatchingDistancesF32(float $waistIn, float $waistOut, float $focalLength, float $wavelength, float $index): ModeMatchingDistancesResult
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $outDistanceIn = $f->new('float');
        $outDistanceOut = $f->new('float');
        $code = $f->rm_paraxial_mode_matching_distances_f32($waistIn, $waistOut, $focalLength, $wavelength, $index, \FFI::addr($outDistanceIn), \FFI::addr($outDistanceOut), \FFI::addr($d));
        Native::check($f, $code, $d);
        return new ModeMatchingDistancesResult(distanceIn: $outDistanceIn->cdata, distanceOut: $outDistanceOut->cdata);
    }

    /** Call the C function rm_paraxial_achromat_powers. */
    public static function achromatPowers(float $power, float $abbe1, float $abbe2): AchromatPowersResult
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $outPower1 = $f->new('double');
        $outPower2 = $f->new('double');
        $code = $f->rm_paraxial_achromat_powers($power, $abbe1, $abbe2, \FFI::addr($outPower1), \FFI::addr($outPower2), \FFI::addr($d));
        Native::check($f, $code, $d);
        return new AchromatPowersResult(power1: $outPower1->cdata, power2: $outPower2->cdata);
    }

    /** Call the C function rm_paraxial_achromat_powers_f32. */
    public static function achromatPowersF32(float $power, float $abbe1, float $abbe2): AchromatPowersResult
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $outPower1 = $f->new('float');
        $outPower2 = $f->new('float');
        $code = $f->rm_paraxial_achromat_powers_f32($power, $abbe1, $abbe2, \FFI::addr($outPower1), \FFI::addr($outPower2), \FFI::addr($d));
        Native::check($f, $code, $d);
        return new AchromatPowersResult(power1: $outPower1->cdata, power2: $outPower2->cdata);
    }

    /** Call the C function rm_paraxial_system_seidel. */
    public static function systemSeidel(array $curvatures, array $indices, array $gaps, Ray $marginal, Ray $chief): SeidelSums
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $curvaturesC = Native::floats($f, 'double', $curvatures, 'curvatures');
        $indicesC = Native::floats($f, 'double', $indices, 'indices');
        $gapsC = Native::floats($f, 'double', $gaps, 'gaps');
        $marginalC = $marginal->toC($f, false);
        $chiefC = $chief->toC($f, false);
        $out = $f->new('rm_paraxial_seidel_sums');
        $code = $f->rm_paraxial_system_seidel($curvaturesC, count($curvatures), $indicesC, count($indices), $gapsC, count($gaps), \FFI::addr($marginalC), \FFI::addr($chiefC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return SeidelSums::fromC($out);
    }

    /** Call the C function rm_paraxial_system_seidel_f32. */
    public static function systemSeidelF32(array $curvatures, array $indices, array $gaps, Ray $marginal, Ray $chief): SeidelSums
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $curvaturesC = Native::floats($f, 'float', $curvatures, 'curvatures');
        $indicesC = Native::floats($f, 'float', $indices, 'indices');
        $gapsC = Native::floats($f, 'float', $gaps, 'gaps');
        $marginalC = $marginal->toC($f, true);
        $chiefC = $chief->toC($f, true);
        $out = $f->new('rm_paraxial_seidel_sums_f32');
        $code = $f->rm_paraxial_system_seidel_f32($curvaturesC, count($curvatures), $indicesC, count($indices), $gapsC, count($gaps), \FFI::addr($marginalC), \FFI::addr($chiefC), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return SeidelSums::fromC($out);
    }

    /** Call the C function rm_paraxial_system_matrix. */
    public static function systemMatrix(array $elements): RayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $elementsC = Native::structs($f, 'rm_paraxial_ray_matrix', $elements);
        $out = $f->new('rm_paraxial_ray_matrix');
        $code = $f->rm_paraxial_system_matrix($elementsC, count($elements), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return RayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_system_matrix_f32. */
    public static function systemMatrixF32(array $elements): RayMatrix
    {
        $f = Native::ffi();
        $d = $f->new('rm_paraxial_error_detail');
        $elementsC = Native::structs($f, 'rm_paraxial_ray_matrix_f32', $elements);
        $out = $f->new('rm_paraxial_ray_matrix_f32');
        $code = $f->rm_paraxial_system_matrix_f32($elementsC, count($elements), \FFI::addr($out), \FFI::addr($d));
        Native::check($f, $code, $d);
        return RayMatrix::fromC($out);
    }

    /** Call the C function rm_paraxial_error_kind. */
    public static function errorKind(int $code): int
    {
        $f = Native::ffi();
        return $f->rm_paraxial_error_kind($code);
    }

    /** Call the C function rm_paraxial_error_kind_name. */
    public static function errorKindName(int $code): string
    {
        $f = Native::ffi();
        return \FFI::string($f->rm_paraxial_error_kind_name($code));
    }

    /** Call the C function rm_paraxial_version. */
    public static function version(): string
    {
        $f = Native::ffi();
        return \FFI::string($f->rm_paraxial_version());
    }
}
