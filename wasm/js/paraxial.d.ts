// Hand-written declarations of paraxial.js.

/** A number, a list of numbers, or a result object; the wrapper flattens it into the argument list. */
export type Arg = number | readonly number[] | Readonly<Record<string, number>>;

export interface Matrix { readonly a: number; readonly b: number; readonly c: number; readonly d: number }
export interface Ray { readonly height: number; readonly slope: number }
export interface Waist { readonly radius: number; readonly position: number }
export interface Complex { readonly re: number; readonly im: number }
export interface Image { readonly distance: number; readonly magnification: number }
export interface CardinalPoints {
  readonly power: number;
  readonly front_focal_point: number;
  readonly back_focal_point: number;
  readonly front_principal_point: number;
  readonly back_principal_point: number;
  readonly front_nodal_point: number;
  readonly back_nodal_point: number;
}
export interface SeidelSums {
  readonly spherical: number;
  readonly coma: number;
  readonly astigmatism: number;
  readonly petzval: number;
  readonly distortion: number;
}
export type Pair = readonly [number, number];

export declare const STATUS: Readonly<{
  OK: 0;
  INVALID_INPUT: 1;
  NO_VALUE: 2;
  NULL_POINTER: 3;
  PANIC: 4;
  BAD_CALL: 100;
}>;

export declare class ParaxialError extends Error {
  constructor(status: number, code: string, input: string, reason: string);
  readonly status: number;
  readonly code: string;
  readonly input: string;
  readonly reason: string;
}

export interface Functions {
  call(name: string, args: readonly Arg[]): number[];
  propagation(...args: Arg[]): Matrix;
  thinLens(...args: Arg[]): Matrix;
  curvedMirror(...args: Arg[]): Matrix;
  curvedInterface(...args: Arg[]): Matrix;
  compose(...args: Arg[]): Matrix;
  traceRay(...args: Arg[]): Ray;
  determinant(...args: Arg[]): number;
  rayleighRange(...args: Arg[]): number;
  beamRadius(...args: Arg[]): number;
  wavefrontCurvature(...args: Arg[]): number;
  gouyPhase(...args: Arg[]): number;
  divergenceHalfAngle(...args: Arg[]): number;
  waistFromBeam(...args: Arg[]): Waist;
  transformQ(...args: Arg[]): Complex;
  waistAfterSystem(...args: Arg[]): Waist;
  gParameter(...args: Arg[]): number;
  cavityWaist(...args: Arg[]): Waist;
  gouyPhaseOnePass(...args: Arg[]): number;
  thickLensMatrix(...args: Arg[]): Matrix;
  thickLensFocalLength(...args: Arg[]): number;
  thinLensImage(...args: Arg[]): Image;
  cardinalPoints(...args: Arg[]): CardinalPoints;
  surfaceSeidel(...args: Arg[]): SeidelSums;
  mirrorSpotRadii(...args: Arg[]): Pair;
  systemMatrix(...args: Arg[]): Matrix;
  modeOverlap(...args: Arg[]): number;
  modeMatchingDistances(...args: Arg[]): Pair;
  systemImage(...args: Arg[]): Image;
  matrixFromCardinal(...args: Arg[]): Matrix;
  roundTripStability(...args: Arg[]): number;
  roundTripQ(...args: Arg[]): Complex;
  roundTripGouy(...args: Arg[]): number;
  rayleighRangeM2(...args: Arg[]): number;
  divergenceHalfAngleM2(...args: Arg[]): number;
  gouyPhaseHermiteGauss(...args: Arg[]): number;
  gouyPhaseLaguerreGauss(...args: Arg[]): number;
  abbeNumber(...args: Arg[]): number;
  partialDispersion(...args: Arg[]): number;
  axialColour(...args: Arg[]): number;
  achromatPowers(...args: Arg[]): Pair;
  secondarySpectrum(...args: Arg[]): number;
  grinMedium(...args: Arg[]): Matrix;
  matrixPower(...args: Arg[]): Matrix;
  realRefract(...args: Arg[]): Ray;
  realTransfer(...args: Arg[]): Ray;
  systemSeidel(...args: Arg[]): SeidelSums;
  stopShiftSeidel(...args: Arg[]): SeidelSums;
  thinLensSeidel(...args: Arg[]): SeidelSums;
  bestFormShape(...args: Arg[]): number;
}

/** One precision: the members of `Functions` and `call` by function name. */
export type Precision = Readonly<Functions>;

export interface Paraxial {
  readonly version: string;
  readonly exports: WebAssembly.Exports;
  readonly functionNames: readonly string[];
  readonly f64: Precision;
  readonly f32: Precision;
}

/** Load the module; with no argument, the .wasm file packaged next to paraxial.js. */
export declare function load(source?: ArrayBuffer | ArrayBufferView | WebAssembly.Module): Promise<Paraxial>;
