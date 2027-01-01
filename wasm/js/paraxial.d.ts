// @generated number-form regions by tools/gen_wasm_number_forms.py; base declarations maintained here.

export interface Ratio { readonly num: bigint; readonly den: bigint }
export type RatioArg = bigint | Ratio | number | readonly RatioArg[] | Readonly<Record<string, number>>;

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

/** A measured number: the nominal value and its standard deviation (independent of the other inputs). */
export interface Measured { readonly value: number; readonly stdDev: number }
/** A number, a measured record, a list of them, or an object of them; a plain number is exact. */
export type MeasuredArg = number | Measured | readonly (number | Measured)[] | Readonly<Record<string, number | Measured>>;

/** A note of a measured result: the input within two deviations of its limit, or near a seam. */
export interface Warning { readonly kind: 'near_limit'; readonly input: string; readonly output: string }

/** Value, stdDev or gradient of a measured result; an output that is unavailable is null. */
export type Nullable<T> = T extends number ? number | null : { readonly [K in keyof T]: number | null };
/** The gradient of each output, one number per real input in argument order; null when unavailable. */
export type Gradient<T> = T extends number ? readonly number[] : { readonly [K in keyof T]: readonly number[] | null };

/** The result of a call with at least one measured record. */
export interface MeasuredResult<T> {
  readonly value: Nullable<T>;
  readonly stdDev: Nullable<T>;
  readonly gradient: Gradient<T>;
  readonly warnings: readonly Warning[];
  /** Output name (or index of a pair) to the reason that the output is unavailable. */
  readonly unavailable: Readonly<Record<string, string>>;
}

/** The raw result of the shared calculation. */
export interface MeasuredCalculation {
  readonly outputs: readonly { readonly value: number; readonly stdDev: number; readonly note: string }[];
  readonly gradient: readonly (readonly number[])[];
}

export interface Functions {
  // BEGIN GENERATED NUMBER FORMS
  transformQF32(...args: Arg[]): Complex;
  waistAfterSystemF32(...args: Arg[]): Waist;
  waistAfterSystemI64(...args: RatioArg[]): Waist;
  waistAfterSystemRatio(...args: RatioArg[]): Waist;
  modeOverlapF32(...args: Arg[]): number;
  modeMatchingDistancesF32(...args: Arg[]): Pair;
  modeMatchingDistancesI64(...args: RatioArg[]): Pair;
  modeMatchingDistancesRatio(...args: RatioArg[]): Pair;
  cardinalPointsF32(...args: Arg[]): CardinalPoints;
  cardinalPointsI64(...args: RatioArg[]): CardinalPoints;
  cardinalPointsRatio(...args: RatioArg[]): CardinalPoints;
  systemImageF32(...args: Arg[]): Image;
  systemImageI64(...args: RatioArg[]): Image;
  systemImageRatio(...args: RatioArg[]): Image;
  matrixFromCardinalF32(...args: Arg[]): Matrix;
  matrixFromCardinalI64(...args: RatioArg[]): Matrix;
  matrixFromCardinalRatio(...args: RatioArg[]): Matrix;
  gParameterF32(...args: Arg[]): number;
  gParameterI64(...args: RatioArg[]): Ratio;
  gParameterRatio(...args: RatioArg[]): Ratio;
  cavityWaistF32(...args: Arg[]): Waist;
  cavityWaistI64(...args: RatioArg[]): Waist;
  cavityWaistRatio(...args: RatioArg[]): Waist;
  mirrorSpotRadiiF32(...args: Arg[]): Pair;
  mirrorSpotRadiiI64(...args: RatioArg[]): Pair;
  mirrorSpotRadiiRatio(...args: RatioArg[]): Pair;
  gouyPhaseOnePassF32(...args: Arg[]): number;
  gouyPhaseOnePassI64(...args: RatioArg[]): number;
  gouyPhaseOnePassRatio(...args: RatioArg[]): number;
  roundTripStabilityF32(...args: Arg[]): number;
  roundTripQF32(...args: Arg[]): Complex;
  roundTripGouyF32(...args: Arg[]): number;
  rayleighRangeF32(...args: Arg[]): number;
  rayleighRangeI64(...args: RatioArg[]): number;
  rayleighRangeRatio(...args: RatioArg[]): number;
  beamRadiusF32(...args: Arg[]): number;
  beamRadiusI64(...args: RatioArg[]): number;
  beamRadiusRatio(...args: RatioArg[]): number;
  wavefrontCurvatureF32(...args: Arg[]): number;
  wavefrontCurvatureI64(...args: RatioArg[]): Ratio;
  wavefrontCurvatureRatio(...args: RatioArg[]): Ratio;
  gouyPhaseF32(...args: Arg[]): number;
  gouyPhaseI64(...args: RatioArg[]): number;
  gouyPhaseRatio(...args: RatioArg[]): number;
  divergenceHalfAngleF32(...args: Arg[]): number;
  divergenceHalfAngleI64(...args: RatioArg[]): number;
  divergenceHalfAngleRatio(...args: RatioArg[]): number;
  waistFromBeamF32(...args: Arg[]): Waist;
  waistFromBeamI64(...args: RatioArg[]): Waist;
  waistFromBeamRatio(...args: RatioArg[]): Waist;
  rayleighRangeM2F32(...args: Arg[]): number;
  rayleighRangeM2I64(...args: RatioArg[]): number;
  rayleighRangeM2Ratio(...args: RatioArg[]): number;
  divergenceHalfAngleM2F32(...args: Arg[]): number;
  divergenceHalfAngleM2I64(...args: RatioArg[]): number;
  divergenceHalfAngleM2Ratio(...args: RatioArg[]): number;
  gouyPhaseHermiteGaussF32(...args: Arg[]): number;
  gouyPhaseHermiteGaussI64(...args: RatioArg[]): number;
  gouyPhaseHermiteGaussRatio(...args: RatioArg[]): number;
  gouyPhaseLaguerreGaussF32(...args: Arg[]): number;
  gouyPhaseLaguerreGaussI64(...args: RatioArg[]): number;
  gouyPhaseLaguerreGaussRatio(...args: RatioArg[]): number;
  thickLensMatrixF32(...args: Arg[]): Matrix;
  thickLensMatrixI64(...args: RatioArg[]): Matrix;
  thickLensMatrixRatio(...args: RatioArg[]): Matrix;
  thickLensFocalLengthF32(...args: Arg[]): number;
  thickLensFocalLengthI64(...args: RatioArg[]): Ratio;
  thickLensFocalLengthRatio(...args: RatioArg[]): Ratio;
  thinLensImageF32(...args: Arg[]): Image;
  thinLensImageI64(...args: RatioArg[]): Image;
  thinLensImageRatio(...args: RatioArg[]): Image;
  abbeNumberF32(...args: Arg[]): number;
  abbeNumberI64(...args: RatioArg[]): Ratio;
  abbeNumberRatio(...args: RatioArg[]): Ratio;
  partialDispersionF32(...args: Arg[]): number;
  partialDispersionI64(...args: RatioArg[]): Ratio;
  partialDispersionRatio(...args: RatioArg[]): Ratio;
  axialColourF32(...args: Arg[]): number;
  axialColourI64(...args: RatioArg[]): Ratio;
  axialColourRatio(...args: RatioArg[]): Ratio;
  achromatPowersF32(...args: Arg[]): Pair;
  achromatPowersI64(...args: RatioArg[]): Pair;
  achromatPowersRatio(...args: RatioArg[]): Pair;
  secondarySpectrumF32(...args: Arg[]): number;
  secondarySpectrumI64(...args: RatioArg[]): Ratio;
  secondarySpectrumRatio(...args: RatioArg[]): Ratio;
  propagationF32(...args: Arg[]): Matrix;
  propagationI64(...args: RatioArg[]): Matrix;
  propagationRatio(...args: RatioArg[]): Matrix;
  thinLensF32(...args: Arg[]): Matrix;
  thinLensI64(...args: RatioArg[]): Matrix;
  thinLensRatio(...args: RatioArg[]): Matrix;
  curvedMirrorF32(...args: Arg[]): Matrix;
  curvedMirrorI64(...args: RatioArg[]): Matrix;
  curvedMirrorRatio(...args: RatioArg[]): Matrix;
  curvedInterfaceF32(...args: Arg[]): Matrix;
  curvedInterfaceI64(...args: RatioArg[]): Matrix;
  curvedInterfaceRatio(...args: RatioArg[]): Matrix;
  composeF32(...args: Arg[]): Matrix;
  grinMediumF32(...args: Arg[]): Matrix;
  grinMediumI64(...args: RatioArg[]): Matrix;
  grinMediumRatio(...args: RatioArg[]): Matrix;
  matrixPowerF32(...args: Arg[]): Matrix;
  systemMatrixF32(...args: Arg[]): Matrix;
  traceRayF32(...args: Arg[]): Ray;
  realRefractF32(...args: Arg[]): Ray;
  realRefractI64(...args: RatioArg[]): Ray;
  realRefractRatio(...args: RatioArg[]): Ray;
  realTransferF32(...args: Arg[]): Ray;
  realTransferI64(...args: RatioArg[]): Ray;
  realTransferRatio(...args: RatioArg[]): Ray;
  determinantF32(...args: Arg[]): number;
  hermiteGaussAmplitudeF32(...args: Arg[]): Complex;
  hermiteGaussAmplitudeI64(...args: RatioArg[]): Complex;
  hermiteGaussAmplitudeRatio(...args: RatioArg[]): Complex;
  hermiteGaussIntensityF32(...args: Arg[]): number;
  hermiteGaussIntensityI64(...args: RatioArg[]): number;
  hermiteGaussIntensityRatio(...args: RatioArg[]): number;
  laguerreGaussAmplitudeF32(...args: Arg[]): Complex;
  laguerreGaussAmplitudeI64(...args: RatioArg[]): Complex;
  laguerreGaussAmplitudeRatio(...args: RatioArg[]): Complex;
  laguerreGaussIntensityF32(...args: Arg[]): number;
  laguerreGaussIntensityI64(...args: RatioArg[]): number;
  laguerreGaussIntensityRatio(...args: RatioArg[]): number;
  ellipticalGaussAmplitudeF32(...args: Arg[]): Complex;
  surfaceSeidelF32(...args: Arg[]): SeidelSums;
  surfaceSeidelI64(...args: RatioArg[]): SeidelSums;
  surfaceSeidelRatio(...args: RatioArg[]): SeidelSums;
  systemSeidelF32(...args: Arg[]): SeidelSums;
  stopShiftSeidelF32(...args: Arg[]): SeidelSums;
  stopShiftSeidelI64(...args: RatioArg[]): SeidelSums;
  stopShiftSeidelRatio(...args: RatioArg[]): SeidelSums;
  thinLensSeidelF32(...args: Arg[]): SeidelSums;
  thinLensSeidelI64(...args: RatioArg[]): SeidelSums;
  thinLensSeidelRatio(...args: RatioArg[]): SeidelSums;
  bestFormShapeF32(...args: Arg[]): number;
  bestFormShapeI64(...args: RatioArg[]): Ratio;
  bestFormShapeRatio(...args: RatioArg[]): Ratio;
  // END GENERATED NUMBER FORMS
  call(name: string, args: readonly Arg[]): number[];
  /** The shared calculation for independent inputs: nominal values and standard deviations in argument order. */
  callMeasured(name: string, values: readonly number[], stdDevs: readonly number[]): MeasuredCalculation;
  propagation(...args: Arg[]): Matrix;
  propagation(...args: MeasuredArg[]): MeasuredResult<Matrix>;
  thinLens(...args: Arg[]): Matrix;
  thinLens(...args: MeasuredArg[]): MeasuredResult<Matrix>;
  curvedMirror(...args: Arg[]): Matrix;
  curvedMirror(...args: MeasuredArg[]): MeasuredResult<Matrix>;
  curvedInterface(...args: Arg[]): Matrix;
  curvedInterface(...args: MeasuredArg[]): MeasuredResult<Matrix>;
  compose(...args: Arg[]): Matrix;
  compose(...args: MeasuredArg[]): MeasuredResult<Matrix>;
  traceRay(...args: Arg[]): Ray;
  traceRay(...args: MeasuredArg[]): MeasuredResult<Ray>;
  determinant(...args: Arg[]): number;
  determinant(...args: MeasuredArg[]): MeasuredResult<number>;
  rayleighRange(...args: Arg[]): number;
  rayleighRange(...args: MeasuredArg[]): MeasuredResult<number>;
  beamRadius(...args: Arg[]): number;
  beamRadius(...args: MeasuredArg[]): MeasuredResult<number>;
  wavefrontCurvature(...args: Arg[]): number;
  wavefrontCurvature(...args: MeasuredArg[]): MeasuredResult<number>;
  gouyPhase(...args: Arg[]): number;
  gouyPhase(...args: MeasuredArg[]): MeasuredResult<number>;
  divergenceHalfAngle(...args: Arg[]): number;
  divergenceHalfAngle(...args: MeasuredArg[]): MeasuredResult<number>;
  waistFromBeam(...args: Arg[]): Waist;
  waistFromBeam(...args: MeasuredArg[]): MeasuredResult<Waist>;
  transformQ(...args: Arg[]): Complex;
  transformQ(...args: MeasuredArg[]): MeasuredResult<Complex>;
  waistAfterSystem(...args: Arg[]): Waist;
  waistAfterSystem(...args: MeasuredArg[]): MeasuredResult<Waist>;
  gParameter(...args: Arg[]): number;
  gParameter(...args: MeasuredArg[]): MeasuredResult<number>;
  cavityWaist(...args: Arg[]): Waist;
  cavityWaist(...args: MeasuredArg[]): MeasuredResult<Waist>;
  gouyPhaseOnePass(...args: Arg[]): number;
  gouyPhaseOnePass(...args: MeasuredArg[]): MeasuredResult<number>;
  thickLensMatrix(...args: Arg[]): Matrix;
  thickLensMatrix(...args: MeasuredArg[]): MeasuredResult<Matrix>;
  thickLensFocalLength(...args: Arg[]): number;
  thickLensFocalLength(...args: MeasuredArg[]): MeasuredResult<number>;
  thinLensImage(...args: Arg[]): Image;
  thinLensImage(...args: MeasuredArg[]): MeasuredResult<Image>;
  cardinalPoints(...args: Arg[]): CardinalPoints;
  cardinalPoints(...args: MeasuredArg[]): MeasuredResult<CardinalPoints>;
  surfaceSeidel(...args: Arg[]): SeidelSums;
  surfaceSeidel(...args: MeasuredArg[]): MeasuredResult<SeidelSums>;
  mirrorSpotRadii(...args: Arg[]): Pair;
  mirrorSpotRadii(...args: MeasuredArg[]): MeasuredResult<Pair>;
  systemMatrix(...args: Arg[]): Matrix;
  modeOverlap(...args: Arg[]): number;
  modeOverlap(...args: MeasuredArg[]): MeasuredResult<number>;
  modeMatchingDistances(...args: Arg[]): Pair;
  modeMatchingDistances(...args: MeasuredArg[]): MeasuredResult<Pair>;
  systemImage(...args: Arg[]): Image;
  systemImage(...args: MeasuredArg[]): MeasuredResult<Image>;
  matrixFromCardinal(...args: Arg[]): Matrix;
  matrixFromCardinal(...args: MeasuredArg[]): MeasuredResult<Matrix>;
  roundTripStability(...args: Arg[]): number;
  roundTripStability(...args: MeasuredArg[]): MeasuredResult<number>;
  roundTripQ(...args: Arg[]): Complex;
  roundTripQ(...args: MeasuredArg[]): MeasuredResult<Complex>;
  roundTripGouy(...args: Arg[]): number;
  roundTripGouy(...args: MeasuredArg[]): MeasuredResult<number>;
  rayleighRangeM2(...args: Arg[]): number;
  rayleighRangeM2(...args: MeasuredArg[]): MeasuredResult<number>;
  divergenceHalfAngleM2(...args: Arg[]): number;
  divergenceHalfAngleM2(...args: MeasuredArg[]): MeasuredResult<number>;
  gouyPhaseHermiteGauss(...args: Arg[]): number;
  gouyPhaseHermiteGauss(...args: MeasuredArg[]): MeasuredResult<number>;
  gouyPhaseLaguerreGauss(...args: Arg[]): number;
  gouyPhaseLaguerreGauss(...args: MeasuredArg[]): MeasuredResult<number>;
  abbeNumber(...args: Arg[]): number;
  abbeNumber(...args: MeasuredArg[]): MeasuredResult<number>;
  partialDispersion(...args: Arg[]): number;
  partialDispersion(...args: MeasuredArg[]): MeasuredResult<number>;
  axialColour(...args: Arg[]): number;
  axialColour(...args: MeasuredArg[]): MeasuredResult<number>;
  achromatPowers(...args: Arg[]): Pair;
  achromatPowers(...args: MeasuredArg[]): MeasuredResult<Pair>;
  secondarySpectrum(...args: Arg[]): number;
  secondarySpectrum(...args: MeasuredArg[]): MeasuredResult<number>;
  grinMedium(...args: Arg[]): Matrix;
  grinMedium(...args: MeasuredArg[]): MeasuredResult<Matrix>;
  matrixPower(...args: Arg[]): Matrix;
  matrixPower(...args: MeasuredArg[]): MeasuredResult<Matrix>;
  realRefract(...args: Arg[]): Ray;
  realRefract(...args: MeasuredArg[]): MeasuredResult<Ray>;
  realTransfer(...args: Arg[]): Ray;
  realTransfer(...args: MeasuredArg[]): MeasuredResult<Ray>;
  systemSeidel(...args: Arg[]): SeidelSums;
  stopShiftSeidel(...args: Arg[]): SeidelSums;
  stopShiftSeidel(...args: MeasuredArg[]): MeasuredResult<SeidelSums>;
  thinLensSeidel(...args: Arg[]): SeidelSums;
  thinLensSeidel(...args: MeasuredArg[]): MeasuredResult<SeidelSums>;
  bestFormShape(...args: Arg[]): number;
  bestFormShape(...args: MeasuredArg[]): MeasuredResult<number>;
  hermiteGaussAmplitude(...args: Arg[]): Complex;
  hermiteGaussIntensity(...args: Arg[]): number;
  laguerreGaussAmplitude(...args: Arg[]): Complex;
  laguerreGaussIntensity(...args: Arg[]): number;
  ellipticalGaussAmplitude(...args: Arg[]): Complex;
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
