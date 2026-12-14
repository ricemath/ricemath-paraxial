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

/** Find system power and cardinal coordinates.
 * @customfunction CARDINAL_POINTS
 * @param m Finite [a,b,c,d]; a,d dimensionless, b length, c inverse length.
 * @param index_in Finite positive input index, dimensionless.
 * @param index_out Finite positive output index, dimensionless.
 * @returns One row [power,front_focal_point,back_focal_point,front_principal_point,back_principal_point,front_nodal_point,back_nodal_point]; power inverse length, points length. */
export function cardinal_points(m: number[][], index_in: number, index_out: number): number[][] {
  return call((): number[][] => {
    const out = engine().f64.cardinalPoints(m.flat(), index_in, index_out);
    return [
      [
        out.power,
        out.front_focal_point,
        out.back_focal_point,
        out.front_principal_point,
        out.back_principal_point,
        out.front_nodal_point,
        out.back_nodal_point,
      ],
    ];
  });
}

/** Find system image distance and signed magnification.
 * @customfunction SYSTEM_IMAGE
 * @param m Finite [a,b,c,d]; a,d dimensionless, b length, c inverse length.
 * @param object_distance Finite object distance, length; positive before the input plane.
 * @returns One row [distance,magnification]; distance length, positive after output; magnification dimensionless. */
export function system_image(m: number[][], object_distance: number): number[][] {
  return call((): number[][] => {
    const out = engine().f64.systemImage(m.flat(), object_distance);
    return [[out.distance, out.magnification]];
  });
}

/** Build a matrix from power and principal coordinates.
 * @customfunction MATRIX_FROM_CARDINAL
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
  return call((): number[][] => {
    const out = engine().f64.matrixFromCardinal(
      power,
      front_principal_point,
      back_principal_point,
      index_in,
      index_out,
    );
    return [[out.a, out.b, out.c, out.d]];
  });
}

/** Compute the cavity g parameter; concave curvature is positive.
 * @customfunction G_PARAMETER
 * @param length Finite positive mirror separation, common length unit.
 * @param curvature Finite inverse length; zero is flat.
 * @returns Dimensionless g parameter. */
export function g_parameter(length: number, curvature: number): number {
  return call((): number => engine().f64.gParameter(length, curvature));
}

/** Find the stable two-mirror cavity waist; concave curvatures are positive.
 * @customfunction CAVITY_WAIST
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
  return call((): number[][] => {
    const out = engine().f64.cavityWaist(length, curvature_1, curvature_2, wavelength);
    return [[out.radius, out.position]];
  });
}

/** Find stable cavity mirror spots; concave curvatures are positive.
 * @customfunction MIRROR_SPOT_RADII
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
  return call((): number[][] =>
    engine()
      .f64.mirrorSpotRadii(length, curvature_1, curvature_2, wavelength)
      .map((value: number): number[] => [value]),
  );
}

/** Find stable cavity phase; concave curvatures are positive.
 * @customfunction GOUY_PHASE_ONE_PASS
 * @param length Finite positive mirror separation, common length unit.
 * @param curvature_1 Finite first curvature, inverse length; zero is flat.
 * @param curvature_2 Finite second curvature, inverse length; zero is flat.
 * @returns One-pass Gouy phase, radians in [0,pi]. */
export function gouy_phase_one_pass(
  length: number,
  curvature_1: number,
  curvature_2: number,
): number {
  return call((): number => engine().f64.gouyPhaseOnePass(length, curvature_1, curvature_2));
}

/** Find half the trace of a stable round-trip matrix.
 * @customfunction ROUND_TRIP_STABILITY
 * @param m Finite [a,b,c,d]; a,d dimensionless, b length, c inverse length.
 * @returns Dimensionless half-trace in (-1,1). */
export function round_trip_stability(m: number[][]): number {
  return call((): number => engine().f64.roundTripStability(m.flat()));
}

/** Find the stable round-trip eigenmode.
 * @customfunction ROUND_TRIP_Q
 * @param m Finite [a,b,c,d]; a,d dimensionless, b length, c inverse length.
 * @returns One row [re,im], lengths; im positive. */
export function round_trip_q(m: number[][]): number[][] {
  return call((): number[][] => {
    const out = engine().f64.roundTripQ(m.flat());
    return [[out.re, out.im]];
  });
}

/** Find the stable round-trip Gouy phase.
 * @customfunction ROUND_TRIP_GOUY
 * @param m Finite [a,b,c,d]; a,d dimensionless, b length, c inverse length.
 * @returns Round-trip phase, radians in (0,2*pi). */
export function round_trip_gouy(m: number[][]): number {
  return call((): number => engine().f64.roundTripGouy(m.flat()));
}

/** Compute a Gaussian beam Rayleigh range.
 * @customfunction RAYLEIGH_RANGE
 * @param waist_radius Finite positive 1/e^2 intensity waist radius, common length unit.
 * @param wavelength Finite positive vacuum wavelength, common length unit.
 * @param index Finite positive refractive index, dimensionless.
 * @returns Rayleigh range, length. */
export function rayleigh_range(waist_radius: number, wavelength: number, index: number): number {
  return call((): number => engine().f64.rayleighRange(waist_radius, wavelength, index));
}

/** Compute the Gaussian intensity radius at a plane.
 * @customfunction BEAM_RADIUS
 * @param waist_radius Finite positive 1/e^2 intensity waist radius, common length unit.
 * @param rayleigh_range Finite positive Rayleigh range, common length unit.
 * @param z Finite distance from waist along propagation, same length unit.
 * @returns 1/e^2 intensity radius, length. */
export function beam_radius(waist_radius: number, rayleigh_range: number, z: number): number {
  return call((): number => engine().f64.beamRadius(waist_radius, rayleigh_range, z));
}

/** Compute wavefront curvature; zero at the waist.
 * @customfunction WAVEFRONT_CURVATURE
 * @param rayleigh_range Finite positive Rayleigh range, common length unit.
 * @param z Finite distance from waist along propagation, same length unit.
 * @returns Curvature 1/R, inverse length. */
export function wavefront_curvature(rayleigh_range: number, z: number): number {
  return call((): number => engine().f64.wavefrontCurvature(rayleigh_range, z));
}

/** Compute Gouy phase relative to the waist.
 * @customfunction GOUY_PHASE
 * @param rayleigh_range Finite positive Rayleigh range, common length unit.
 * @param z Finite distance from waist along propagation, same length unit.
 * @returns Gouy phase, radians. */
export function gouy_phase(rayleigh_range: number, z: number): number {
  return call((): number => engine().f64.gouyPhase(rayleigh_range, z));
}

/** Compute the paraxial far-field half-angle.
 * @customfunction DIVERGENCE_HALF_ANGLE
 * @param waist_radius Finite positive 1/e^2 intensity waist radius, common length unit.
 * @param wavelength Finite positive vacuum wavelength, common length unit.
 * @param index Finite positive refractive index, dimensionless.
 * @returns Divergence half-angle, radians; valid for small angles. */
export function divergence_half_angle(
  waist_radius: number,
  wavelength: number,
  index: number,
): number {
  return call((): number => engine().f64.divergenceHalfAngle(waist_radius, wavelength, index));
}

/** Recover waist from radius and wavefront curvature.
 * @customfunction WAIST_FROM_BEAM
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
  return call((): number[][] => {
    const out = engine().f64.waistFromBeam(beam_radius, curvature, wavelength, index);
    return [[out.radius, out.position]];
  });
}

/** Compute the embedded Gaussian Rayleigh range.
 * @customfunction RAYLEIGH_RANGE_M2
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
  return call((): number => engine().f64.rayleighRangeM2(waist_radius, wavelength, index, m2));
}

/** Compute the M-squared paraxial half-angle.
 * @customfunction DIVERGENCE_HALF_ANGLE_M2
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
  return call((): number =>
    engine().f64.divergenceHalfAngleM2(waist_radius, wavelength, index, m2),
  );
}

/** Compute Hermite-Gauss mode Gouy phase.
 * @customfunction GOUY_PHASE_HERMITE_GAUSS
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
  return call((): number => engine().f64.gouyPhaseHermiteGauss(rayleigh_range, z, m, n));
}

/** Compute Laguerre-Gauss mode Gouy phase.
 * @customfunction GOUY_PHASE_LAGUERRE_GAUSS
 * @param rayleigh_range Finite positive Rayleigh range, common length unit.
 * @param z Finite distance from waist along propagation, same length unit.
 * @param p Whole radial order, dimensionless, 0 to 4294967295.
 * @param l Whole azimuthal order, dimensionless, -2147483648 to 2147483647.
 * @returns Mode Gouy phase, radians. */
export function gouy_phase_laguerre_gauss(
  rayleigh_range: number,
  z: number,
  p: number,
  l: number,
): number {
  return call((): number => engine().f64.gouyPhaseLaguerreGauss(rayleigh_range, z, p, l));
}

/** Build a thick-lens vertex matrix; curvature is positive for centres after surfaces.
 * @customfunction THICK_LENS_MATRIX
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
  return call((): number[][] => {
    const out = engine().f64.thickLensMatrix(
      curvature_1,
      curvature_2,
      thickness,
      lens_index,
      medium_index,
    );
    return [[out.a, out.b, out.c, out.d]];
  });
}

/** Find effective focal length; curvature is positive for centres after surfaces.
 * @customfunction THICK_LENS_FOCAL_LENGTH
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
  return call((): number =>
    engine().f64.thickLensFocalLength(
      curvature_1,
      curvature_2,
      thickness,
      lens_index,
      medium_index,
    ),
  );
}

/** Find the thin-lens image and signed magnification.
 * @customfunction THIN_LENS_IMAGE
 * @param focal_length Finite nonzero focal length, common length unit.
 * @param object_distance Finite object distance, length; positive before the input plane.
 * @returns One row [distance,magnification]; distance length, positive behind lens; magnification dimensionless. */
export function thin_lens_image(focal_length: number, object_distance: number): number[][] {
  return call((): number[][] => {
    const out = engine().f64.thinLensImage(focal_length, object_distance);
    return [[out.distance, out.magnification]];
  });
}
