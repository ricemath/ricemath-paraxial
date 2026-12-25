import { ParaxialError, STATUS } from "../../wasm/js/paraxial.js";
import { call, engine } from "./engine.ts";

/**
 * Transform the Gaussian beam parameter through a ray transfer matrix.
 * @customfunction TRANSFORM_Q
 * @param m Finite matrix [a,b,c,d]; a,d dimensionless, b length, c inverse length.
 * @param q Beam [re,im] in the same length unit; finite parts, im positive.
 * @returns Beam [re,im] as one row, in the input length unit.
 */
export function transform_q(m: number[][], q: number[][]): number[][] {
  return call((): number[][] => {
    const out = engine().f64.transformQ(m.flat(), q.flat());
    return [[out.re, out.im]];
  });
}

/**
 * Find the output waist relative to the output plane.
 * @customfunction WAIST_AFTER_SYSTEM
 * @param m Finite matrix [a,b,c,d]; a,d dimensionless, b length, c inverse length.
 * @param waist Input [radius,position], common length unit; radius positive, position finite.
 * @param wavelength Finite positive vacuum wavelength, same length unit.
 * @param index_in Finite positive input refractive index, dimensionless.
 * @param index_out Finite positive output refractive index, dimensionless.
 * @returns Waist [radius,position] as one row, in the input length unit.
 */
export function waist_after_system(
  m: number[][],
  waist: number[][],
  wavelength: number,
  index_in: number,
  index_out: number,
): number[][] {
  return call((): number[][] => {
    const out = engine().f64.waistAfterSystem(
      m.flat(),
      waist.flat(),
      wavelength,
      index_in,
      index_out,
    );
    return [[out.radius, out.position]];
  });
}

/**
 * Compute TEM00 power coupling of coaxial beams in one medium and wavelength.
 * @customfunction MODE_OVERLAP
 * @param q1 First [re,im], common length unit; finite parts, im positive.
 * @param q2 Second [re,im], common length unit; finite parts, im positive.
 * @returns Dimensionless power coupling.
 */
export function mode_overlap(q1: number[][], q2: number[][]): number {
  return call((): number => engine().f64.modeOverlap(q1.flat(), q2.flat()));
}

/**
 * Find thin-lens distances between specified Gaussian waists.
 * @customfunction MODE_MATCHING_DISTANCES
 * @param waist_in Finite positive input waist radius, common length unit.
 * @param waist_out Finite positive output waist radius, common length unit.
 * @param focal_length Finite positive focal length, same length unit; at least pi*n*w1*w2/wavelength.
 * @param wavelength Finite positive vacuum wavelength, same length unit.
 * @param index Finite positive refractive index, dimensionless.
 * @returns Column of waist-to-lens and lens-to-waist distances, same length unit.
 */
export function mode_matching_distances(
  waist_in: number,
  waist_out: number,
  focal_length: number,
  wavelength: number,
  index: number,
): number[][] {
  return call((): number[][] =>
    engine()
      .f64.modeMatchingDistances(waist_in, waist_out, focal_length, wavelength, index)
      .map((value: number): number[] => [value]),
  );
}
function integer(value: number, min = 0, max = 4294967295): number {
  if (!Number.isInteger(value) || value < min || value > max)
    throw new ParaxialError(STATUS.BAD_CALL, "bad_call", "", "mode order out of range");
  return value;
}
const row = (value: object): number[][] => [Object.values(value) as number[]];
/** Find system power and cardinal coordinates. @customfunction CARDINAL_POINTS
 * @param m Finite [a,b,c,d]; a,d dimensionless, b length, c inverse length.
 * @param index_in Finite positive input index, dimensionless.
 * @param index_out Finite positive output index, dimensionless.
 * @returns One row [power,front_focal_point,back_focal_point,front_principal_point,back_principal_point,front_nodal_point,back_nodal_point]; power inverse length, points length. */
export function cardinal_points(m: number[][], index_in: number, index_out: number): number[][] {
  return call(() => row(engine().f64.cardinalPoints(m.flat(), index_in, index_out)));
}
/** Find system image distance and signed magnification. @customfunction SYSTEM_IMAGE
 * @param m Finite [a,b,c,d]; a,d dimensionless, b length, c inverse length.
 * @param object_distance Finite object distance, length; positive before the input plane.
 * @returns One row [distance,magnification]; distance length, positive after output; magnification dimensionless. */
export function system_image(m: number[][], object_distance: number): number[][] {
  return call(() => row(engine().f64.systemImage(m.flat(), object_distance)));
}
/** Build a matrix from power and principal coordinates. @customfunction MATRIX_FROM_CARDINAL
 * @param power Finite nonzero power, inverse length.
 * @param front_principal_point Finite front coordinate from input plane, length along light travel.
 * @param back_principal_point Finite back coordinate from output plane, same length unit.
 * @param index_in Finite positive input index, dimensionless.
 * @param index_out Finite positive output index, dimensionless.
 * @returns One row [a,b,c,d]; a,d dimensionless, b length, c inverse length. */
export function matrix_from_cardinal(
  power: number,
  front_principal_point: number,
  back_principal_point: number,
  index_in: number,
  index_out: number,
): number[][] {
  const args = [power, front_principal_point, back_principal_point, index_in, index_out];
  return call(() => row(engine().f64.matrixFromCardinal(args)));
}
/** Compute the cavity g parameter; concave curvature is positive. @customfunction G_PARAMETER
 * @param length Finite positive mirror separation, common length unit.
 * @param curvature Finite inverse length; zero is flat.
 * @returns Dimensionless g parameter. */
export function g_parameter(length: number, curvature: number): number {
  return call(() => engine().f64.gParameter(length, curvature));
}
/** Find the stable two-mirror cavity waist; concave curvatures are positive. @customfunction CAVITY_WAIST
 * @param length Finite positive mirror separation, common length unit.
 * @param curvature_1 Finite first curvature, inverse length; zero is flat.
 * @param curvature_2 Finite second curvature, inverse length; zero is flat.
 * @param wavelength Finite positive vacuum wavelength, common length unit.
 * @returns One row [radius,position], lengths; position measured from mirror 1 toward mirror 2. */
export function cavity_waist(
  length: number,
  curvature_1: number,
  curvature_2: number,
  wavelength: number,
): number[][] {
  return call(() => row(engine().f64.cavityWaist(length, curvature_1, curvature_2, wavelength)));
}
/** Find stable cavity mirror spots; concave curvatures are positive. @customfunction MIRROR_SPOT_RADII
 * @param length Finite positive mirror separation, common length unit.
 * @param curvature_1 Finite first curvature, inverse length; zero is flat.
 * @param curvature_2 Finite second curvature, inverse length; zero is flat.
 * @param wavelength Finite positive vacuum wavelength, common length unit.
 * @returns Column of radii at mirror 1 then mirror 2, lengths. */
export function mirror_spot_radii(
  length: number,
  curvature_1: number,
  curvature_2: number,
  wavelength: number,
): number[][] {
  return call(() =>
    engine()
      .f64.mirrorSpotRadii(length, curvature_1, curvature_2, wavelength)
      .map((value: number): number[] => [value]),
  );
}
/** Find stable cavity phase; concave curvatures are positive. @customfunction GOUY_PHASE_ONE_PASS
 * @param length Finite positive mirror separation, common length unit.
 * @param curvature_1 Finite first curvature, inverse length; zero is flat.
 * @param curvature_2 Finite second curvature, inverse length; zero is flat.
 * @returns One-pass Gouy phase, radians in [0,pi]. */
export function gouy_phase_one_pass(
  length: number,
  curvature_1: number,
  curvature_2: number,
): number {
  return call(() => engine().f64.gouyPhaseOnePass(length, curvature_1, curvature_2));
}
/** Find half the trace of a stable round-trip matrix. @customfunction ROUND_TRIP_STABILITY
 * @param m Finite [a,b,c,d], determinant one, b nonzero; a,d dimensionless, b length, c inverse length.
 * @returns Dimensionless half-trace in (-1,1). */
export function round_trip_stability(m: number[][]): number {
  return call(() => engine().f64.roundTripStability(m.flat()));
}
/** Find the stable round-trip eigenmode. @customfunction ROUND_TRIP_Q
 * @param m Finite [a,b,c,d], determinant one, b nonzero; a,d dimensionless, b length, c inverse length.
 * @returns One row [re,im], lengths; im positive. */
export function round_trip_q(m: number[][]): number[][] {
  return call(() => row(engine().f64.roundTripQ(m.flat())));
}
/** Find the stable round-trip Gouy phase. @customfunction ROUND_TRIP_GOUY
 * @param m Finite [a,b,c,d], determinant one, b nonzero; a,d dimensionless, b length, c inverse length.
 * @returns Round-trip phase, radians in [0,2*pi). */
export function round_trip_gouy(m: number[][]): number {
  return call(() => engine().f64.roundTripGouy(m.flat()));
}
/** Compute a Gaussian beam Rayleigh range. @customfunction RAYLEIGH_RANGE
 * @param waist_radius Finite positive 1/e^2 intensity waist radius, common length unit.
 * @param wavelength Finite positive vacuum wavelength, common length unit.
 * @param index Finite positive refractive index, dimensionless.
 * @returns Rayleigh range, length. */
export function rayleigh_range(waist_radius: number, wavelength: number, index: number): number {
  return call(() => engine().f64.rayleighRange(waist_radius, wavelength, index));
}
/** Compute the Gaussian intensity radius at a plane. @customfunction BEAM_RADIUS
 * @param waist_radius Finite positive 1/e^2 intensity waist radius, common length unit.
 * @param rayleigh_range Finite positive Rayleigh range, common length unit.
 * @param z Finite distance from waist along propagation, same length unit.
 * @returns 1/e^2 intensity radius, length. */
export function beam_radius(waist_radius: number, rayleigh_range: number, z: number): number {
  return call(() => engine().f64.beamRadius(waist_radius, rayleigh_range, z));
}
/** Compute wavefront curvature; zero at the waist. @customfunction WAVEFRONT_CURVATURE
 * @param rayleigh_range Finite positive Rayleigh range, common length unit.
 * @param z Finite distance from waist along propagation, same length unit.
 * @returns Curvature 1/R, inverse length. */
export function wavefront_curvature(rayleigh_range: number, z: number): number {
  return call(() => engine().f64.wavefrontCurvature(rayleigh_range, z));
}
/** Compute Gouy phase relative to the waist. @customfunction GOUY_PHASE
 * @param rayleigh_range Finite positive Rayleigh range, common length unit.
 * @param z Finite distance from waist along propagation, same length unit.
 * @returns Gouy phase, radians. */
export function gouy_phase(rayleigh_range: number, z: number): number {
  return call(() => engine().f64.gouyPhase(rayleigh_range, z));
}
/** Compute the paraxial far-field half-angle. @customfunction DIVERGENCE_HALF_ANGLE
 * @param waist_radius Finite positive 1/e^2 intensity waist radius, common length unit.
 * @param wavelength Finite positive vacuum wavelength, common length unit.
 * @param index Finite positive refractive index, dimensionless.
 * @returns Divergence half-angle, radians; valid for small angles. */
export function divergence_half_angle(
  waist_radius: number,
  wavelength: number,
  index: number,
): number {
  return call(() => engine().f64.divergenceHalfAngle(waist_radius, wavelength, index));
}
/** Recover waist from radius and wavefront curvature. @customfunction WAIST_FROM_BEAM
 * @param beam_radius Finite positive 1/e^2 intensity radius, common length unit.
 * @param curvature Finite inverse length; zero is flat.
 * @param wavelength Finite positive vacuum wavelength, common length unit.
 * @param index Finite positive refractive index, dimensionless.
 * @returns One row [radius,position], lengths; position is waist minus measurement plane. */
export function waist_from_beam(
  beam_radius: number,
  curvature: number,
  wavelength: number,
  index: number,
): number[][] {
  return call(() => row(engine().f64.waistFromBeam(beam_radius, curvature, wavelength, index)));
}
/** Compute the embedded Gaussian Rayleigh range. @customfunction RAYLEIGH_RANGE_M2
 * @param waist_radius Finite positive 1/e^2 intensity waist radius, common length unit.
 * @param wavelength Finite positive vacuum wavelength, common length unit.
 * @param index Finite positive refractive index, dimensionless.
 * @param m2 Finite beam quality factor at least one, dimensionless.
 * @returns Rayleigh range, length. */
export function rayleigh_range_m2(
  waist_radius: number,
  wavelength: number,
  index: number,
  m2: number,
): number {
  return call(() => engine().f64.rayleighRangeM2(waist_radius, wavelength, index, m2));
}
/** Compute the M-squared paraxial half-angle. @customfunction DIVERGENCE_HALF_ANGLE_M2
 * @param waist_radius Finite positive 1/e^2 intensity waist radius, common length unit.
 * @param wavelength Finite positive vacuum wavelength, common length unit.
 * @param index Finite positive refractive index, dimensionless.
 * @param m2 Finite beam quality factor at least one, dimensionless.
 * @returns Divergence half-angle, radians; valid for small angles. */
export function divergence_half_angle_m2(
  waist_radius: number,
  wavelength: number,
  index: number,
  m2: number,
): number {
  return call(() => engine().f64.divergenceHalfAngleM2(waist_radius, wavelength, index, m2));
}
/** Compute Hermite-Gauss mode Gouy phase. @customfunction GOUY_PHASE_HERMITE_GAUSS
 * @param rayleigh_range Finite positive Rayleigh range, common length unit.
 * @param z Finite distance from waist along propagation, same length unit.
 * @param m Whole mode order, dimensionless, 0 to 4294967295.
 * @param n Whole mode order, dimensionless, 0 to 4294967295.
 * @returns Mode Gouy phase, radians. */
export function gouy_phase_hermite_gauss(
  rayleigh_range: number,
  z: number,
  m: number,
  n: number,
): number {
  return call(() => engine().f64.gouyPhaseHermiteGauss(rayleigh_range, z, integer(m), integer(n)));
}
/** Compute Laguerre-Gauss mode Gouy phase. @customfunction GOUY_PHASE_LAGUERRE_GAUSS
 * @param rayleigh_range Finite positive Rayleigh range, common length unit.
 * @param z Finite distance from waist along propagation, same length unit.
 * @param p Whole radial order, dimensionless, 0 to 4294967295.
 * @param l Whole azimuthal order, dimensionless, 0 to 4294967295.
 * @returns Mode Gouy phase, radians. */
export function gouy_phase_laguerre_gauss(
  rayleigh_range: number,
  z: number,
  p: number,
  l: number,
): number {
  return call(() =>
    engine().f64.gouyPhaseLaguerreGauss(
      rayleigh_range,
      z,
      integer(p),
      integer(l, -2147483648, 2147483647),
    ),
  );
}
/** Compute the complex field of a Hermite-Gauss mode. @customfunction HERMITE_GAUSS_AMPLITUDE
 * @param l Whole order along x, dimensionless, 0 to 10000.
 * @param m Whole order along y, dimensionless, 0 to 10000.
 * @param x Finite x, common length unit.
 * @param y Finite y, same length unit.
 * @param z Finite distance from the waist, same length unit.
 * @param waist_radius Finite positive waist radius, common length unit.
 * @param wavelength Finite positive vacuum wavelength, same length unit.
 * @param index Finite positive refractive index, dimensionless.
 * @returns Field [re,im] as one row, 1/length, total power 1. */
export function hermite_gauss_amplitude(
  l: number,
  m: number,
  x: number,
  y: number,
  z: number,
  waist_radius: number,
  wavelength: number,
  index: number,
): number[][] {
  return call((): number[][] =>
    row(
      engine().f64.hermiteGaussAmplitude(
        integer(l),
        integer(m),
        x,
        y,
        z,
        waist_radius,
        wavelength,
        index,
      ),
    ),
  );
}
/** Compute the intensity of a Hermite-Gauss mode. @customfunction HERMITE_GAUSS_INTENSITY
 * @param l Whole order along x, dimensionless, 0 to 10000.
 * @param m Whole order along y, dimensionless, 0 to 10000.
 * @param x Finite x, common length unit.
 * @param y Finite y, same length unit.
 * @param z Finite distance from the waist, same length unit.
 * @param waist_radius Finite positive waist radius, common length unit.
 * @param wavelength Finite positive vacuum wavelength, same length unit.
 * @param index Finite positive refractive index, dimensionless.
 * @returns Intensity, 1/length squared, total power 1. */
export function hermite_gauss_intensity(
  l: number,
  m: number,
  x: number,
  y: number,
  z: number,
  waist_radius: number,
  wavelength: number,
  index: number,
): number {
  return call((): number =>
    engine().f64.hermiteGaussIntensity(
      integer(l),
      integer(m),
      x,
      y,
      z,
      waist_radius,
      wavelength,
      index,
    ),
  );
}
/** Compute the complex field of a Laguerre-Gauss mode. @customfunction LAGUERRE_GAUSS_AMPLITUDE
 * @param p Whole radial order, dimensionless, 0 to 10000.
 * @param l Whole azimuthal order, dimensionless, -10000 to 10000.
 * @param r Finite radius, at least 0, common length unit.
 * @param phi Finite angle, radians.
 * @param z Finite distance from the waist, same length unit.
 * @param waist_radius Finite positive waist radius, common length unit.
 * @param wavelength Finite positive vacuum wavelength, same length unit.
 * @param index Finite positive refractive index, dimensionless.
 * @returns Field [re,im] as one row, 1/length, total power 1. */
export function laguerre_gauss_amplitude(
  p: number,
  l: number,
  r: number,
  phi: number,
  z: number,
  waist_radius: number,
  wavelength: number,
  index: number,
): number[][] {
  return call((): number[][] =>
    row(
      engine().f64.laguerreGaussAmplitude(
        integer(p),
        integer(l, -2147483648, 2147483647),
        r,
        phi,
        z,
        waist_radius,
        wavelength,
        index,
      ),
    ),
  );
}
/** Compute the intensity of a Laguerre-Gauss mode. @customfunction LAGUERRE_GAUSS_INTENSITY
 * @param p Whole radial order, dimensionless, 0 to 10000.
 * @param l Whole azimuthal order, dimensionless, -10000 to 10000.
 * @param r Finite radius, at least 0, common length unit.
 * @param phi Finite angle, radians.
 * @param z Finite distance from the waist, same length unit.
 * @param waist_radius Finite positive waist radius, common length unit.
 * @param wavelength Finite positive vacuum wavelength, same length unit.
 * @param index Finite positive refractive index, dimensionless.
 * @returns Intensity, 1/length squared, total power 1. */
export function laguerre_gauss_intensity(
  p: number,
  l: number,
  r: number,
  phi: number,
  z: number,
  waist_radius: number,
  wavelength: number,
  index: number,
): number {
  return call((): number =>
    engine().f64.laguerreGaussIntensity(
      integer(p),
      integer(l, -2147483648, 2147483647),
      r,
      phi,
      z,
      waist_radius,
      wavelength,
      index,
    ),
  );
}
/** Compute the complex field of an elliptical Gaussian beam. @customfunction ELLIPTICAL_GAUSS_AMPLITUDE
 * @param x Finite x, common length unit.
 * @param y Finite y, same length unit.
 * @param z Finite z, same length unit.
 * @param waist_x Finite positive waist radius along x, same length unit.
 * @param waist_y Finite positive waist radius along y, same length unit.
 * @param z0_x Finite waist position along x, same length unit.
 * @param z0_y Finite waist position along y, same length unit.
 * @param wavelength Finite positive vacuum wavelength, same length unit.
 * @param index Finite positive refractive index, dimensionless.
 * @returns Field [re,im] as one row, 1/length, total power 1. */
export function elliptical_gauss_amplitude(
  x: number,
  y: number,
  z: number,
  waist_x: number,
  waist_y: number,
  z0_x: number,
  z0_y: number,
  wavelength: number,
  index: number,
): number[][] {
  return call((): number[][] =>
    row(
      engine().f64.ellipticalGaussAmplitude(
        x,
        y,
        z,
        waist_x,
        waist_y,
        z0_x,
        z0_y,
        wavelength,
        index,
      ),
    ),
  );
}
/** Build a thick-lens vertex matrix; curvature is positive for centres after surfaces. @customfunction THICK_LENS_MATRIX
 * @param curvature_1 Finite first curvature, inverse length; zero is flat.
 * @param curvature_2 Finite second curvature, inverse length; zero is flat.
 * @param thickness Finite nonnegative thickness, common length unit.
 * @param lens_index Finite positive lens index, dimensionless.
 * @param medium_index Finite positive surrounding index, dimensionless.
 * @returns One row [a,b,c,d]; a,d dimensionless, b length, c inverse length. */
export function thick_lens_matrix(
  curvature_1: number,
  curvature_2: number,
  thickness: number,
  lens_index: number,
  medium_index: number,
): number[][] {
  const args = [curvature_1, curvature_2, thickness, lens_index, medium_index];
  return call(() => row(engine().f64.thickLensMatrix(args)));
}
/** Find effective focal length; curvature is positive for centres after surfaces. @customfunction THICK_LENS_FOCAL_LENGTH
 * @param curvature_1 Finite first curvature, inverse length; zero is flat.
 * @param curvature_2 Finite second curvature, inverse length; zero is flat.
 * @param thickness Finite nonnegative thickness, common length unit.
 * @param lens_index Finite positive lens index, dimensionless.
 * @param medium_index Finite positive surrounding index, dimensionless.
 * @returns Effective focal length, length; negative for diverging lenses. */
export function thick_lens_focal_length(
  curvature_1: number,
  curvature_2: number,
  thickness: number,
  lens_index: number,
  medium_index: number,
): number {
  const args = [curvature_1, curvature_2, thickness, lens_index, medium_index];
  return call(() => engine().f64.thickLensFocalLength(args));
}
/** Find the thin-lens image and signed magnification. @customfunction THIN_LENS_IMAGE
 * @param focal_length Finite nonzero focal length, common length unit.
 * @param object_distance Finite object distance, length; positive before the input plane.
 * @returns One row [distance,magnification]; distance length, positive behind lens; magnification dimensionless. */
export function thin_lens_image(focal_length: number, object_distance: number): number[][] {
  return call(() => row(engine().f64.thinLensImage(focal_length, object_distance)));
}
/** Compute the Abbe number from supplied indices. @customfunction ABBE_NUMBER
 * @param index_d Finite positive refractive index, dimensionless.
 * @param index_f Finite positive refractive index, dimensionless.
 * @param index_c Finite positive refractive index, dimensionless. Must differ from index_f.
 * @returns Dimensionless Abbe number. */
export function abbe_number(index_d: number, index_f: number, index_c: number): number {
  return call(() => engine().f64.abbeNumber(index_d, index_f, index_c));
}
/** Compute relative partial dispersion. @customfunction PARTIAL_DISPERSION
 * @param index_short Finite positive refractive index, dimensionless.
 * @param index_long Finite positive refractive index, dimensionless.
 * @param index_f Finite positive refractive index, dimensionless.
 * @param index_c Finite positive refractive index, dimensionless. Must differ from index_f.
 * @returns Dimensionless partial dispersion. */
export function partial_dispersion(
  index_short: number,
  index_long: number,
  index_f: number,
  index_c: number,
): number {
  return call(() => engine().f64.partialDispersion(index_short, index_long, index_f, index_c));
}
/** Compute first-order signed axial colour. @customfunction AXIAL_COLOUR
 * @param focal_length Finite nonzero focal length, length.
 * @param abbe Finite nonzero Abbe number, dimensionless.
 * @returns Axial colour, same length unit. */
export function axial_colour(focal_length: number, abbe: number): number {
  return call(() => engine().f64.axialColour(focal_length, abbe));
}
/** Compute contact-doublet component powers. @customfunction ACHROMAT_POWERS
 * @param power Finite nonzero total power, inverse length.
 * @param abbe_1 Finite nonzero Abbe number, dimensionless.
 * @param abbe_2 Finite nonzero Abbe number, dimensionless; differs from abbe_1.
 * @returns Column of first and second powers, inverse length. */
export function achromat_powers(power: number, abbe_1: number, abbe_2: number): number[][] {
  return call(() =>
    engine()
      .f64.achromatPowers(power, abbe_1, abbe_2)
      .map((value: number): number[] => [value]),
  );
}
/** Compute the secondary spectrum of a contact achromat. @customfunction SECONDARY_SPECTRUM
 * @param focal_length Finite nonzero focal length, length.
 * @param partial_1 Finite partial dispersion, dimensionless.
 * @param abbe_1 Finite nonzero Abbe number, dimensionless.
 * @param partial_2 Finite partial dispersion, dimensionless.
 * @param abbe_2 Finite nonzero Abbe number, dimensionless; differs from abbe_1.
 * @returns Secondary spectrum, same length unit. */
export function secondary_spectrum(
  focal_length: number,
  partial_1: number,
  abbe_1: number,
  partial_2: number,
  abbe_2: number,
): number {
  return call(() =>
    engine().f64.secondarySpectrum(focal_length, partial_1, abbe_1, partial_2, abbe_2),
  );
}
/** Build the free propagation matrix. @customfunction PROPAGATION
 * @param distance Finite signed distance, length.
 * @returns One row [a,b,c,d]; a,d dimensionless, b length, c inverse length. */
export function propagation(distance: number): number[][] {
  return call(() => row(engine().f64.propagation(distance)));
}
/** Build the thin lens matrix. @customfunction THIN_LENS
 * @param focal_length Finite nonzero focal length, length; negative for diverging.
 * @returns One row [a,b,c,d]; a,d dimensionless, b length, c inverse length. */
export function thin_lens(focal_length: number): number[][] {
  return call(() => row(engine().f64.thinLens(focal_length)));
}
/** Build the unfolded mirror matrix. @customfunction CURVED_MIRROR
 * @param curvature Finite curvature, inverse length; zero is flat. Positive for concave.
 * @returns One row [a,b,c,d]; a,d dimensionless, b length, c inverse length. */
export function curved_mirror(curvature: number): number[][] {
  return call(() => row(engine().f64.curvedMirror(curvature)));
}
/** Build a refracting surface matrix. @customfunction CURVED_INTERFACE
 * @param curvature Finite curvature, inverse length; zero is flat. Positive for centre after surface.
 * @param index_before Finite positive refractive index, dimensionless.
 * @param index_after Finite positive refractive index, dimensionless.
 * @returns One row [a,b,c,d]; a,d dimensionless, b length, c inverse length. */
export function curved_interface(
  curvature: number,
  index_before: number,
  index_after: number,
): number[][] {
  return call(() => row(engine().f64.curvedInterface(curvature, index_before, index_after)));
}
/** Multiply second by first; the ray meets first first. @customfunction COMPOSE
 * @param second Finite [a,b,c,d]; a,d dimensionless, b length, c inverse length.
 * @param first Finite [a,b,c,d]; a,d dimensionless, b length, c inverse length.
 * @returns One row [a,b,c,d]; a,d dimensionless, b length, c inverse length. */
export function compose(second: number[][], first: number[][]): number[][] {
  return call(() => row(engine().f64.compose(second.flat(), first.flat())));
}
/** Build a quadratic gradient-index medium matrix. @customfunction GRIN_MEDIUM
 * @param length Finite signed medium length, length.
 * @param gradient Finite nonnegative gradient, inverse length.
 * @returns One row [a,b,c,d]; a,d dimensionless, b length, c inverse length. */
export function grin_medium(length: number, gradient: number): number[][] {
  return call(() => row(engine().f64.grinMedium(length, gradient)));
}
/** Compute repeated passes by binary exponentiation. @customfunction MATRIX_POWER
 * @param m Finite [a,b,c,d]; a,d dimensionless, b length, c inverse length.
 * @param n Integer pass count in [0,4294967295], dimensionless.
 * @returns One row [a,b,c,d]; a,d dimensionless, b length, c inverse length. */
export function matrix_power(m: number[][], n: number): number[][] {
  return call(() => row(engine().f64.matrixPower(m.flat(), integer(n))));
}
/** Multiply matrices in traversal order; empty gives identity. @customfunction SYSTEM_MATRIX
 * @param elements Finite matrices [a,b,c,d] in row order; a,d dimensionless, b length, c inverse length.
 * @returns One row [a,b,c,d]; a,d dimensionless, b length, c inverse length. */
export function system_matrix(elements: number[][]): number[][] {
  return call(() => row(engine().f64.systemMatrix(elements.flat())));
}
/** Trace a paraxial ray through a matrix. @customfunction TRACE_RAY
 * @param m Finite [a,b,c,d]; a,d dimensionless, b length, c inverse length.
 * @param ray Finite [height,slope]; height length, slope dimensionless.
 * @returns One row [height,slope]; height length, slope dimensionless. */
export function trace_ray(m: number[][], ray: number[][]): number[][] {
  return call(() => row(engine().f64.traceRay(m.flat(), ray.flat())));
}
/** Trace exact meridional refraction at a spherical surface. @customfunction REAL_REFRACT
 * @param curvature Finite curvature, inverse length; zero is flat. Positive for centre after surface.
 * @param index_before Finite positive refractive index, dimensionless.
 * @param index_after Finite positive refractive index, dimensionless.
 * @param ray Finite [height,slope]; height length, slope dimensionless. Slope is tan U, with |U| < pi/2.
 * @returns One row [height,slope]; height length, slope dimensionless. */
export function real_refract(
  curvature: number,
  index_before: number,
  index_after: number,
  ray: number[][],
): number[][] {
  return call(() =>
    row(engine().f64.realRefract(curvature, index_before, index_after, ray.flat())),
  );
}
/** Transfer an exact ray along the axis. @customfunction REAL_TRANSFER
 * @param distance Finite signed axial distance, length.
 * @param ray Finite [height,slope]; height length, slope dimensionless. Slope is tan U.
 * @returns One row [height,slope]; height length, slope dimensionless. */
export function real_transfer(distance: number, ray: number[][]): number[][] {
  return call(() => row(engine().f64.realTransfer(distance, ray.flat())));
}
/** Compute the matrix determinant. @customfunction DETERMINANT
 * @param m Finite [a,b,c,d]; a,d dimensionless, b length, c inverse length.
 * @returns Dimensionless determinant. */
export function determinant(m: number[][]): number {
  return call(() => engine().f64.determinant(m.flat()));
}
/** Compute the five spherical surface Seidel sums. @customfunction SURFACE_SEIDEL
 * @param curvature Finite curvature, inverse length; zero is flat.
 * @param index_before Finite positive refractive index, dimensionless.
 * @param index_after Finite positive refractive index, dimensionless.
 * @param marginal Finite [height,slope]; height length, slope dimensionless. Before refraction.
 * @param chief Finite [height,slope]; height length, slope dimensionless. Before refraction.
 * @returns One row [spherical,coma,astigmatism,petzval,distortion], all length. */
export function surface_seidel(
  curvature: number,
  index_before: number,
  index_after: number,
  marginal: number[][],
  chief: number[][],
): number[][] {
  return call(() =>
    row(
      engine().f64.surfaceSeidel(
        curvature,
        index_before,
        index_after,
        marginal.flat(),
        chief.flat(),
      ),
    ),
  );
}
/** Sum surface Seidel coefficients in traversal order. @customfunction SYSTEM_SEIDEL
 * @param curvatures Finite curvatures, inverse length; s surfaces.
 * @param indices Finite positive indices, dimensionless; s+1 values.
 * @param gaps Finite signed gaps, length; max(s-1,0) values.
 * @param marginal Finite [height,slope]; height length, slope dimensionless. Before surface 1.
 * @param chief Finite [height,slope]; height length, slope dimensionless. Before surface 1.
 * @returns One row [spherical,coma,astigmatism,petzval,distortion], all length. */
export function system_seidel(
  curvatures: number[][],
  indices: number[][],
  gaps: number[][],
  marginal: number[][],
  chief: number[][],
): number[][] {
  return call(() => {
    const c = curvatures.flat(),
      n = indices.flat(),
      g = gaps.flat();
    // Preserve core validation for independently sized slices through the extended ABI.
    if (n.length !== c.length + 1 || g.length !== Math.max(c.length - 1, 0)) {
      const args = [-1, c.length, n.length, g.length, c, n, g];
      return [engine().f64.call("system_seidel", [...args, marginal.flat(), chief.flat()])];
    }
    return row(engine().f64.systemSeidel(c, n, g, marginal.flat(), chief.flat()));
  });
}
/** Apply chief ray shift by e times the marginal ray. @customfunction STOP_SHIFT_SEIDEL
 * @param sums Finite [spherical,coma,astigmatism,petzval,distortion], all length.
 * @param e Finite stop shift factor, dimensionless.
 * @returns One row [spherical,coma,astigmatism,petzval,distortion], all length. */
export function stop_shift_seidel(sums: number[][], e: number): number[][] {
  return call(() => row(engine().f64.stopShiftSeidel(sums.flat(), e)));
}
/** Compute thin lens Seidel sums in air with stop at lens. @customfunction THIN_LENS_SEIDEL
 * @param power Finite nonzero power, inverse length.
 * @param lens_index Finite refractive index greater than one, dimensionless.
 * @param shape Finite (c1+c2)/(c1-c2), dimensionless.
 * @param position Finite (u+u')/(u-u'), dimensionless.
 * @param height Finite marginal height, length.
 * @param lagrange Finite invariant n*(h*ubar-hbar*u), length.
 * @returns One row [spherical,coma,astigmatism,petzval,distortion], all length. */
export function thin_lens_seidel(
  power: number,
  lens_index: number,
  shape: number,
  position: number,
  height: number,
  lagrange: number,
): number[][] {
  return call(() =>
    row(engine().f64.thinLensSeidel(power, lens_index, shape, position, height, lagrange)),
  );
}
/** Find the stationary spherical-aberration shape. @customfunction BEST_FORM_SHAPE
 * @param lens_index Finite refractive index greater than one, dimensionless.
 * @param position Finite (u+u')/(u-u'), dimensionless.
 * @returns Dimensionless stationary shape. */
export function best_form_shape(lens_index: number, position: number): number {
  return call(() => engine().f64.bestFormShape(lens_index, position));
}
/** Compute the Hermite-Gauss complex field amplitude. @customfunction HERMITE_GAUSS_AMPLITUDE
 * @param l Whole mode order in x, dimensionless, 0 to 4294967295.
 * @param m Whole mode order in y, dimensionless, 0 to 4294967295.
 * @param x Finite transverse x position, common length unit.
 * @param y Finite transverse y position, common length unit.
 * @param z Finite distance from waist along propagation, same length unit.
 * @param waist_radius Finite positive waist radius, same length unit.
 * @param wavelength Finite positive vacuum wavelength, same length unit.
 * @param index Finite refractive index, dimensionless.
 * @returns Amplitude [re,im] as one row. */
export function hermite_gauss_amplitude(
  l: number,
  m: number,
  x: number,
  y: number,
  z: number,
  waist_radius: number,
  wavelength: number,
  index: number,
): number[][] {
  return call((): number[][] => {
    const out = engine().f64.hermiteGaussAmplitude(
      integer(l),
      integer(m),
      x,
      y,
      z,
      waist_radius,
      wavelength,
      index,
    );
    return [[out.re, out.im]];
  });
}
/** Compute the Hermite-Gauss intensity. @customfunction HERMITE_GAUSS_INTENSITY
 * @param l Whole mode order in x, dimensionless, 0 to 4294967295.
 * @param m Whole mode order in y, dimensionless, 0 to 4294967295.
 * @param x Finite transverse x position, common length unit.
 * @param y Finite transverse y position, common length unit.
 * @param z Finite distance from waist along propagation, same length unit.
 * @param waist_radius Finite positive waist radius, same length unit.
 * @param wavelength Finite positive vacuum wavelength, same length unit.
 * @param index Finite refractive index, dimensionless.
 * @returns Intensity, dimensionless. */
export function hermite_gauss_intensity(
  l: number,
  m: number,
  x: number,
  y: number,
  z: number,
  waist_radius: number,
  wavelength: number,
  index: number,
): number {
  return call(() =>
    engine().f64.hermiteGaussIntensity(
      integer(l),
      integer(m),
      x,
      y,
      z,
      waist_radius,
      wavelength,
      index,
    ),
  );
}
/** Compute the Laguerre-Gauss complex field amplitude. @customfunction LAGUERRE_GAUSS_AMPLITUDE
 * @param p Whole radial order, dimensionless, 0 to 4294967295.
 * @param l Whole azimuthal order, dimensionless, -2147483648 to 2147483647.
 * @param r Finite non-negative radius, common length unit.
 * @param phi Finite azimuth angle, radians.
 * @param z Finite distance from waist along propagation, same length unit.
 * @param waist_radius Finite positive waist radius, same length unit.
 * @param wavelength Finite positive vacuum wavelength, same length unit.
 * @param index Finite refractive index, dimensionless.
 * @returns Amplitude [re,im] as one row. */
export function laguerre_gauss_amplitude(
  p: number,
  l: number,
  r: number,
  phi: number,
  z: number,
  waist_radius: number,
  wavelength: number,
  index: number,
): number[][] {
  return call((): number[][] => {
    const out = engine().f64.laguerreGaussAmplitude(
      integer(p),
      integer(l, -2147483648, 2147483647),
      r,
      phi,
      z,
      waist_radius,
      wavelength,
      index,
    );
    return [[out.re, out.im]];
  });
}
/** Compute the Laguerre-Gauss intensity. @customfunction LAGUERRE_GAUSS_INTENSITY
 * @param p Whole radial order, dimensionless, 0 to 4294967295.
 * @param l Whole azimuthal order, dimensionless, -2147483648 to 2147483647.
 * @param r Finite non-negative radius, common length unit.
 * @param phi Finite azimuth angle, radians.
 * @param z Finite distance from waist along propagation, same length unit.
 * @param waist_radius Finite positive waist radius, same length unit.
 * @param wavelength Finite positive vacuum wavelength, same length unit.
 * @param index Finite refractive index, dimensionless.
 * @returns Intensity, dimensionless. */
export function laguerre_gauss_intensity(
  p: number,
  l: number,
  r: number,
  phi: number,
  z: number,
  waist_radius: number,
  wavelength: number,
  index: number,
): number {
  return call(() =>
    engine().f64.laguerreGaussIntensity(
      integer(p),
      integer(l, -2147483648, 2147483647),
      r,
      phi,
      z,
      waist_radius,
      wavelength,
      index,
    ),
  );
}
/** Compute the elliptical Gaussian complex field amplitude. @customfunction ELLIPTICAL_GAUSS_AMPLITUDE
 * @param x Finite transverse x position, common length unit.
 * @param y Finite transverse y position, common length unit.
 * @param z Finite distance along propagation, same length unit.
 * @param waist_x Finite positive x waist radius, same length unit.
 * @param waist_y Finite positive y waist radius, same length unit.
 * @param z0_x Finite x waist position, same length unit.
 * @param z0_y Finite y waist position, same length unit.
 * @param wavelength Finite positive vacuum wavelength, same length unit.
 * @param index Finite refractive index, dimensionless.
 * @returns Amplitude [re,im] as one row. */
export function elliptical_gauss_amplitude(
  x: number,
  y: number,
  z: number,
  waist_x: number,
  waist_y: number,
  z0_x: number,
  z0_y: number,
  wavelength: number,
  index: number,
): number[][] {
  return call((): number[][] => {
    const out = engine().f64.ellipticalGaussAmplitude(
      x,
      y,
      z,
      waist_x,
      waist_y,
      z0_x,
      z0_y,
      wavelength,
      index,
    );
    return [[out.re, out.im]];
  });
}
