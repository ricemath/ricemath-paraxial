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
