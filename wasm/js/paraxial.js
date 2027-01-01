// @generated number-form regions by tools/gen_wasm_number_forms.py; wrapper maintained here.
// JavaScript wrapper of the ricemath-paraxial WebAssembly module (Node 22 and browsers).
// The wrapper computes nothing: every number comes from the module.

/**
 * @typedef {{a: number, b: number, c: number, d: number}} Matrix
 * @typedef {{height: number, slope: number}} Ray
 * @typedef {{radius: number, position: number}} WaistResult
 * @typedef {{re: number, im: number}} ComplexResult
 * @typedef {{distance: number, magnification: number}} ImageResult
 * @typedef {keyof SHAPES | 'S' | 'P'} ShapeKind
 * @typedef {WebAssembly.Exports & {
 *   memory: WebAssembly.Memory,
 *   rm_paraxial_wasm_status_name: (status: number) => number,
 *   rm_paraxial_wasm_args: (length: number) => number,
 *   rm_paraxial_wasm_call: (number: number) => number,
 *   rm_paraxial_wasm_ratios: (length: number) => number,
 *   rm_paraxial_wasm_call_ratio: (number: number) => number,
 *   rm_paraxial_wasm_call_f32: (number: number) => number,
 *   rm_paraxial_wasm_call_u: (number: number) => number,
 *   rm_paraxial_wasm_call_u_f32: (number: number) => number,
 *   rm_paraxial_wasm_stds: (length: number) => number,
 *   rm_paraxial_wasm_notes_ptr: () => number,
 *   rm_paraxial_wasm_notes_len: () => number,
 *   rm_paraxial_wasm_error_ptr: () => number,
 *   rm_paraxial_wasm_result_len: () => number,
 *   rm_paraxial_wasm_result_ptr: () => number,
 *   rm_paraxial_wasm_function_count: () => number,
 *   rm_paraxial_wasm_function_name: (number: number) => number,
 *   rm_paraxial_wasm_version: () => number
 * }} WasmExports
 */

/** Status codes: the kinds of the C library and the status of a refused call. */
export const STATUS = Object.freeze({
  OK: 0,
  INVALID_INPUT: 1,
  NO_VALUE: 2,
  NULL_POINTER: 3,
  PANIC: 4,
  BAD_CALL: 100,
});

/** Error of a call: `status`, `code` (name), `input` (detail field), `reason`. */
export class ParaxialError extends Error {
  /**
   * @param {number} status
   * @param {string} code
   * @param {string} input
   * @param {string} reason
   */
  constructor(status, code, input, reason) {
    super(`${code} (${status})${input ? ` in ${input}` : ''}${reason ? `: ${reason}` : ''}`);
    this.name = 'ParaxialError';
    this.status = status;
    this.code = code;
    this.input = input;
    this.reason = reason;
  }
}

// Result shapes: field names of the Rust structs; a scalar is a number, a pair is a frozen array.
const SHAPES = {
  M: ['a', 'b', 'c', 'd'],
  R: ['height', 'slope'],
  W: ['radius', 'position'],
  Q: ['re', 'im'],
  I: ['distance', 'magnification'],
  C: ['power', 'front_focal_point', 'back_focal_point', 'front_principal_point', 'back_principal_point', 'front_nodal_point', 'back_nodal_point'],
  X: ['spherical', 'coma', 'astigmatism', 'petzval', 'distortion'],
};

const MX = 'm_a,m_b,m_c,m_d';
const SAME3 = 'curvature_1,curvature_2,thickness,lens_index,medium_index';
const GAUSS = 'waist_radius,wavelength,index';
const SUMS = 'spherical,coma,astigmatism,petzval,distortion';

// The one table: member, function name, argument names, result shape (S scalar, P pair).
/** @type {Array<[string, string, string, ShapeKind]>} */
// BEGIN GENERATED NUMBER FORMS
/** @type {Array<[string, string, boolean, string, string]>} */
const NUMBER_FORMS = [
  [
    "transformQ",
    "transform_q",
    true,
    "-",
    "ssssss"
  ],
  [
    "waistAfterSystem",
    "waist_after_system",
    true,
    "rounded",
    "ssssssrrr"
  ],
  [
    "modeOverlap",
    "mode_overlap",
    true,
    "-",
    "ssss"
  ],
  [
    "modeMatchingDistances",
    "mode_matching_distances",
    true,
    "rounded",
    "rrrrr"
  ],
  [
    "cardinalPoints",
    "cardinal_points",
    true,
    "rounded",
    "ssssrr"
  ],
  [
    "systemImage",
    "system_image",
    true,
    "rounded",
    "ssssr"
  ],
  [
    "matrixFromCardinal",
    "matrix_from_cardinal",
    true,
    "rounded",
    "rrrrr"
  ],
  [
    "gParameter",
    "g_parameter",
    true,
    "exact",
    "rr"
  ],
  [
    "cavityWaist",
    "cavity_waist",
    true,
    "rounded",
    "rrrr"
  ],
  [
    "mirrorSpotRadii",
    "mirror_spot_radii",
    true,
    "rounded",
    "rrrr"
  ],
  [
    "gouyPhaseOnePass",
    "gouy_phase_one_pass",
    true,
    "rounded",
    "rrr"
  ],
  [
    "roundTripStability",
    "round_trip_stability",
    true,
    "-",
    "ssss"
  ],
  [
    "roundTripQ",
    "round_trip_q",
    true,
    "-",
    "ssss"
  ],
  [
    "roundTripGouy",
    "round_trip_gouy",
    true,
    "-",
    "ssss"
  ],
  [
    "rayleighRange",
    "rayleigh_range",
    true,
    "rounded",
    "rrr"
  ],
  [
    "beamRadius",
    "beam_radius",
    true,
    "rounded",
    "rrr"
  ],
  [
    "wavefrontCurvature",
    "wavefront_curvature",
    true,
    "exact",
    "rr"
  ],
  [
    "gouyPhase",
    "gouy_phase",
    true,
    "rounded",
    "rr"
  ],
  [
    "divergenceHalfAngle",
    "divergence_half_angle",
    true,
    "rounded",
    "rrr"
  ],
  [
    "waistFromBeam",
    "waist_from_beam",
    true,
    "rounded",
    "rrrr"
  ],
  [
    "rayleighRangeM2",
    "rayleigh_range_m2",
    true,
    "rounded",
    "rrrr"
  ],
  [
    "divergenceHalfAngleM2",
    "divergence_half_angle_m2",
    true,
    "rounded",
    "rrrr"
  ],
  [
    "gouyPhaseHermiteGauss",
    "gouy_phase_hermite_gauss",
    true,
    "rounded",
    "rrww"
  ],
  [
    "gouyPhaseLaguerreGauss",
    "gouy_phase_laguerre_gauss",
    true,
    "rounded",
    "rrww"
  ],
  [
    "thickLensMatrix",
    "thick_lens_matrix",
    true,
    "rounded",
    "rrrrr"
  ],
  [
    "thickLensFocalLength",
    "thick_lens_focal_length",
    true,
    "exact",
    "rrrrr"
  ],
  [
    "thinLensImage",
    "thin_lens_image",
    true,
    "rounded",
    "rr"
  ],
  [
    "abbeNumber",
    "abbe_number",
    true,
    "exact",
    "rrr"
  ],
  [
    "partialDispersion",
    "partial_dispersion",
    true,
    "exact",
    "rrrr"
  ],
  [
    "axialColour",
    "axial_colour",
    true,
    "exact",
    "rr"
  ],
  [
    "achromatPowers",
    "achromat_powers",
    true,
    "rounded",
    "rrr"
  ],
  [
    "secondarySpectrum",
    "secondary_spectrum",
    true,
    "exact",
    "rrrrr"
  ],
  [
    "propagation",
    "propagation",
    true,
    "rounded",
    "r"
  ],
  [
    "thinLens",
    "thin_lens",
    true,
    "rounded",
    "r"
  ],
  [
    "curvedMirror",
    "curved_mirror",
    true,
    "rounded",
    "r"
  ],
  [
    "curvedInterface",
    "curved_interface",
    true,
    "rounded",
    "rrr"
  ],
  [
    "compose",
    "compose",
    true,
    "-",
    "ssssssss"
  ],
  [
    "grinMedium",
    "grin_medium",
    true,
    "rounded",
    "rr"
  ],
  [
    "matrixPower",
    "matrix_power",
    true,
    "-",
    "ssssw"
  ],
  [
    "systemMatrix",
    "system_matrix",
    true,
    "-",
    "s"
  ],
  [
    "traceRay",
    "trace_ray",
    true,
    "-",
    "ssssss"
  ],
  [
    "realRefract",
    "real_refract",
    true,
    "rounded",
    "rrrss"
  ],
  [
    "realTransfer",
    "real_transfer",
    true,
    "rounded",
    "rss"
  ],
  [
    "determinant",
    "determinant",
    true,
    "-",
    "ssss"
  ],
  [
    "hermiteGaussAmplitude",
    "hermite_gauss_amplitude",
    true,
    "rounded",
    "wwrrrrrr"
  ],
  [
    "hermiteGaussIntensity",
    "hermite_gauss_intensity",
    true,
    "rounded",
    "wwrrrrrr"
  ],
  [
    "laguerreGaussAmplitude",
    "laguerre_gauss_amplitude",
    true,
    "rounded",
    "wwrrrrrr"
  ],
  [
    "laguerreGaussIntensity",
    "laguerre_gauss_intensity",
    true,
    "rounded",
    "wwrrrrrr"
  ],
  [
    "ellipticalGaussAmplitude",
    "elliptical_gauss_amplitude",
    true,
    "-",
    "rrrrrrrrr"
  ],
  [
    "surfaceSeidel",
    "surface_seidel",
    true,
    "rounded",
    "rrrssss"
  ],
  [
    "systemSeidel",
    "system_seidel",
    true,
    "-",
    "sssssss"
  ],
  [
    "stopShiftSeidel",
    "stop_shift_seidel",
    true,
    "rounded",
    "sssssr"
  ],
  [
    "thinLensSeidel",
    "thin_lens_seidel",
    true,
    "rounded",
    "rrrrrr"
  ],
  [
    "bestFormShape",
    "best_form_shape",
    true,
    "exact",
    "rr"
  ]
];
// END GENERATED NUMBER FORMS

const TABLE = [
  ['propagation', 'propagation', 'distance', 'M'],
  ['thinLens', 'thin_lens', 'focal_length', 'M'],
  ['curvedMirror', 'curved_mirror', 'curvature', 'M'],
  ['curvedInterface', 'curved_interface', 'curvature,index_before,index_after', 'M'],
  ['compose', 'compose', 'second_a,second_b,second_c,second_d,first_a,first_b,first_c,first_d', 'M'],
  ['traceRay', 'trace_ray', `${MX},height,slope`, 'R'],
  ['determinant', 'determinant', MX, 'S'],
  ['rayleighRange', 'rayleigh_range', GAUSS, 'S'],
  ['beamRadius', 'beam_radius', 'waist_radius,rayleigh_range,z', 'S'],
  ['wavefrontCurvature', 'wavefront_curvature', 'rayleigh_range,z', 'S'],
  ['gouyPhase', 'gouy_phase', 'rayleigh_range,z', 'S'],
  ['divergenceHalfAngle', 'divergence_half_angle', GAUSS, 'S'],
  ['waistFromBeam', 'waist_from_beam', 'beam_radius,curvature,wavelength,index', 'W'],
  ['transformQ', 'transform_q', `${MX},q_re,q_im`, 'Q'],
  ['waistAfterSystem', 'waist_after_system', `${MX},waist_radius,waist_position,wavelength,index_in,index_out`, 'W'],
  ['gParameter', 'g_parameter', 'length,curvature', 'S'],
  ['cavityWaist', 'cavity_waist', 'length,curvature_1,curvature_2,wavelength', 'W'],
  ['gouyPhaseOnePass', 'gouy_phase_one_pass', 'length,curvature_1,curvature_2', 'S'],
  ['thickLensMatrix', 'thick_lens_matrix', SAME3, 'M'],
  ['thickLensFocalLength', 'thick_lens_focal_length', SAME3, 'S'],
  ['thinLensImage', 'thin_lens_image', 'focal_length,object_distance', 'I'],
  ['cardinalPoints', 'cardinal_points', `${MX},index_in,index_out`, 'C'],
  ['surfaceSeidel', 'surface_seidel', 'curvature,index_before,index_after,marginal_height,marginal_slope,chief_height,chief_slope', 'X'],
  ['mirrorSpotRadii', 'mirror_spot_radii', 'length,curvature_1,curvature_2,wavelength', 'P'],
  ['systemMatrix', 'system_matrix', 'elements', 'M'],
  ['modeOverlap', 'mode_overlap', 'q1_re,q1_im,q2_re,q2_im', 'S'],
  ['modeMatchingDistances', 'mode_matching_distances', 'waist_in,waist_out,focal_length,wavelength,index', 'P'],
  ['systemImage', 'system_image', `${MX},object_distance`, 'I'],
  ['matrixFromCardinal', 'matrix_from_cardinal', 'power,front_principal_point,back_principal_point,index_in,index_out', 'M'],
  ['roundTripStability', 'round_trip_stability', MX, 'S'],
  ['roundTripQ', 'round_trip_q', MX, 'Q'],
  ['roundTripGouy', 'round_trip_gouy', MX, 'S'],
  ['rayleighRangeM2', 'rayleigh_range_m2', `${GAUSS},m2`, 'S'],
  ['divergenceHalfAngleM2', 'divergence_half_angle_m2', `${GAUSS},m2`, 'S'],
  ['gouyPhaseHermiteGauss', 'gouy_phase_hermite_gauss', 'rayleigh_range,z,m,n', 'S'],
  ['gouyPhaseLaguerreGauss', 'gouy_phase_laguerre_gauss', 'rayleigh_range,z,p,l', 'S'],
  ['abbeNumber', 'abbe_number', 'index_d,index_f,index_c', 'S'],
  ['partialDispersion', 'partial_dispersion', 'index_short,index_long,index_f,index_c', 'S'],
  ['axialColour', 'axial_colour', 'focal_length,abbe', 'S'],
  ['achromatPowers', 'achromat_powers', 'power,abbe_1,abbe_2', 'P'],
  ['secondarySpectrum', 'secondary_spectrum', 'focal_length,partial_1,abbe_1,partial_2,abbe_2', 'S'],
  ['grinMedium', 'grin_medium', 'length,gradient', 'M'],
  ['matrixPower', 'matrix_power', `${MX},n`, 'M'],
  ['realRefract', 'real_refract', 'curvature,index_before,index_after,height,slope', 'R'],
  ['realTransfer', 'real_transfer', 'distance,height,slope', 'R'],
  ['systemSeidel', 'system_seidel', 'curvatures,indices,gaps,marginal_height,marginal_slope,chief_height,chief_slope', 'X'],
  ['stopShiftSeidel', 'stop_shift_seidel', `${SUMS},e`, 'X'],
  ['thinLensSeidel', 'thin_lens_seidel', 'power,lens_index,shape,position,height,lagrange', 'X'],
  ['bestFormShape', 'best_form_shape', 'lens_index,position', 'S'],
  ['hermiteGaussAmplitude', 'hermite_gauss_amplitude', `l,m,x,y,z,${GAUSS}`, 'Q'],
  ['hermiteGaussIntensity', 'hermite_gauss_intensity', `l,m,x,y,z,${GAUSS}`, 'S'],
  ['laguerreGaussAmplitude', 'laguerre_gauss_amplitude', `p,l,r,phi,z,${GAUSS}`, 'Q'],
  ['laguerreGaussIntensity', 'laguerre_gauss_intensity', `p,l,r,phi,z,${GAUSS}`, 'S'],
  ['ellipticalGaussAmplitude', 'elliptical_gauss_amplitude', 'x,y,z,waist_x,waist_y,z0_x,z0_y,wavelength,index', 'Q'],
];

/**
 * Flat list of numbers from numbers, arrays and result objects.
 * @param {readonly unknown[]} values
 * @returns {number[]}
 */
function flatten(values) {
  const out = [];
  for (const v of values) {
    if (typeof v === 'number') out.push(v);
    else if (Array.isArray(v)) out.push(...flatten(v));
    else if (v !== null && typeof v === 'object') out.push(...flatten(Object.values(v)));
    else out.push(Number(v));
  }
  return out;
}

// Integer arguments (exact, last in the list) of the functions that have them.
/** @type {Record<string, number>} */
const INTEGERS = { matrix_power: 1, gouy_phase_hermite_gauss: 2, gouy_phase_laguerre_gauss: 2 };
// Functions that take a list: no measured inputs.
const NO_MEASURED = new Set(['system_matrix', 'system_seidel', 'hermite_gauss_amplitude', 'hermite_gauss_intensity', 'laguerre_gauss_amplitude', 'laguerre_gauss_intensity', 'elliptical_gauss_amplitude']);
const UNCERTAIN_TEXT = 'a RiceMath Uncertain object loses the correlation between inputs; pass { value, stdDev } records, or use the gradient of the result to propagate correlated inputs';

/**
 * A measured input record: an object with `value` and `stdDev`.
 * @param {unknown} v
 */
function isRecord(v) {
  return v !== null && typeof v === 'object' && !Array.isArray(v) && 'value' in v && 'stdDev' in v;
}

/**
 * An object of the RiceMath Uncertain kind (it holds its own deviation under another name).
 * @param {unknown} v
 */
function isUncertainObject(v) {
  if (v === null || typeof v !== 'object' || Array.isArray(v) || isRecord(v)) return false;
  const o = /** @type {Record<string, unknown>} */ (v);
  return o.constructor?.name === 'Uncertain' || typeof o.nominal === 'number' || typeof o.sigma === 'number' || typeof o.uncertainty === 'number';
}

/**
 * Whether the arguments hold a measured record. Throws for a RiceMath Uncertain object.
 * @param {readonly unknown[]} values
 * @returns {boolean}
 */
function hasRecord(values) {
  let found = false;
  for (const v of values) {
    if (typeof v === 'number') continue;
    if (isRecord(v)) found = true;
    else if (isUncertainObject(v)) throw new ParaxialError(STATUS.INVALID_INPUT, 'invalid_input', '', UNCERTAIN_TEXT);
    else if (Array.isArray(v)) found = hasRecord(v) || found;
    else if (v !== null && typeof v === 'object') found = hasRecord(Object.values(v)) || found;
  }
  return found;
}

/**
 * Values and deviations in argument order; plain numbers are exact.
 * @param {readonly unknown[]} values
 * @param {string[]} order argument names, for errors
 * @param {number[]} nominal
 * @param {number[]} deviations
 */
function flattenMeasured(values, order, nominal, deviations) {
  for (const v of values) {
    if (typeof v === 'number') { nominal.push(v); deviations.push(0); }
    else if (isRecord(v)) {
      const { value, stdDev } = /** @type {{value: unknown, stdDev: unknown}} */ (v);
      if (typeof stdDev !== 'number' || !Number.isFinite(stdDev) || stdDev < 0) {
        const name = order[nominal.length] ?? String(nominal.length);
        throw new ParaxialError(STATUS.INVALID_INPUT, 'invalid_input', `${name}.stdDev`, 'stdDev must be finite and not negative');
      }
      nominal.push(Number(value)); deviations.push(stdDev);
    } else if (Array.isArray(v)) flattenMeasured(v, order, nominal, deviations);
    else if (v !== null && typeof v === 'object') flattenMeasured(Object.values(v), order, nominal, deviations);
    else { nominal.push(Number(v)); deviations.push(0); }
  }
}

/**
 * @param {WebAssembly.Memory} memory
 * @param {number} address
 */
function readText(memory, address) {
  const bytes = new Uint8Array(memory.buffer);
  let end = address;
  while (bytes[end] !== 0) end += 1;
  return new TextDecoder().decode(bytes.subarray(address, end));
}

/**
 * @param {ShapeKind} kind
 * @param {ReadonlyArray<number | readonly number[] | null>} values
 */
function shape(kind, values) {
  if (kind === 'S') return values[0];
  if (kind === 'P') return Object.freeze(values.slice());
  const names = SHAPES[kind];
  return Object.freeze(Object.fromEntries(names.map((name, k) => [name, values[k]])));
}

/**
 * @param {WasmExports} exports
 * @param {Map<string, number>} numbers
 * @param {'rm_paraxial_wasm_call' | 'rm_paraxial_wasm_call_f32'} callName
   * @param {'rm_paraxial_wasm_call_u' | 'rm_paraxial_wasm_call_u_f32'} measuredName
 */
function makeApi(exports, numbers, callName, measuredName) {
  const memory = exports.memory;
  /** @param {number} status */
  const statusName = (status) => readText(memory, exports.rm_paraxial_wasm_status_name(status));
  /**
   * @param {number} status
   * @param {string} input
   * @param {string} reason
   */
  const fail = (status, input, reason) => new ParaxialError(status, statusName(status), input, reason);

  /** The error of a failed call, from the detail struct of the module.
   * @param {number} status
   */
  function errorOf(status) {
    const view = new DataView(memory.buffer);
    const base = exports.rm_paraxial_wasm_error_ptr();
    // Layout of RmParaxialErrorDetail: code i32 at 0, field at 48 (32 bytes), reason at 80 (128 bytes).
    const input = readText(memory, base + 48);
    const reason = readText(memory, base + 80);
    return fail(view.getInt32(base, true), input, reason || (status === STATUS.BAD_CALL ? 'bad call' : ''));
  }

  /**
   * @param {string} name
   * @param {readonly unknown[]} args
   */
  function call(name, args) {
    const number = numbers.get(name);
    if (number === undefined) throw fail(STATUS.BAD_CALL, '', `unknown function ${String(name)}`);
    const list = flatten(args);
    // Views are made after each export call: the memory can grow.
    const address = exports.rm_paraxial_wasm_args(list.length);
    if (address === 0 && list.length > 0) throw fail(STATUS.BAD_CALL, '', 'too many values');
    if (list.length > 0) new Float64Array(memory.buffer, address, list.length).set(list);
    const status = exports[callName](number);
    if (status !== 0) throw errorOf(status);
    const length = exports.rm_paraxial_wasm_result_len();
    const pointer = exports.rm_paraxial_wasm_result_ptr();
    return length === 0 ? [] : Array.from(new Float64Array(memory.buffer, pointer, length));
  }

  /**
   * The shared calculation for measured inputs: nominal values and standard deviations in plain
   * argument order (independent inputs). Gives `{ outputs, gradient }`; each output is
   * `{ value, stdDev, note }` with `note` empty, `near_limit:<input>` or `unavailable:<reason>`,
   * and `gradient[i][j]` is the derivative of output i by input j.
   * @param {string} name
   * @param {readonly number[]} values
   * @param {readonly number[]} stdDevs
   */
  function callMeasured(name, values, stdDevs) {
    const number = numbers.get(name);
    if (number === undefined) throw fail(STATUS.BAD_CALL, '', `unknown function ${String(name)}`);
    if (values.length !== stdDevs.length) throw fail(STATUS.BAD_CALL, '', 'values and stdDevs differ in length');
    const count = values.length;
    // Views are made after the last export call: the memory can grow.
    const at = exports.rm_paraxial_wasm_args(count);
    const dt = exports.rm_paraxial_wasm_stds(count);
    if ((at === 0 || dt === 0) && count > 0) throw fail(STATUS.BAD_CALL, '', 'too many values');
    if (count > 0) {
      new Float64Array(memory.buffer, at, count).set(values);
      new Float64Array(memory.buffer, dt, count).set(stdDevs);
    }
    const status = exports[measuredName](number);
    if (status !== 0) throw errorOf(status);
    const length = exports.rm_paraxial_wasm_result_len();
    const data = Array.from(new Float64Array(memory.buffer, exports.rm_paraxial_wasm_result_ptr(), length));
    const notesLength = exports.rm_paraxial_wasm_notes_len();
    const text = notesLength === 0 ? '' : new TextDecoder().decode(new Uint8Array(memory.buffer, exports.rm_paraxial_wasm_notes_ptr(), notesLength));
    const notes = text.split('\n');
    const inputs = values.length - (INTEGERS[name] ?? 0);
    const outputsCount = length / (2 + inputs);
    const outputs = [];
    const gradient = [];
    for (let i = 0; i < outputsCount; i += 1) {
      outputs.push({ value: data[2 * i], stdDev: data[2 * i + 1], note: notes[i] ?? '' });
      gradient.push(data.slice(2 * outputsCount + i * inputs, 2 * outputsCount + (i + 1) * inputs));
    }
    return { outputs, gradient };
  }

  /**
   * A call with at least one measured record: a plain number is exact.
   * @param {string} member
   * @param {string} name
   * @param {string[]} order
   * @param {ShapeKind} kind
   * @param {readonly unknown[]} list
   */
  function measured(member, name, order, kind, list) {
    if (NO_MEASURED.has(name)) throw fail(STATUS.BAD_CALL, '', `${name} takes lists: measured inputs are not supported`);
    /** @type {number[]} */ const values = [];
    /** @type {number[]} */ const stdDevs = [];
    flattenMeasured(list, order, values, stdDevs);
    const integers = INTEGERS[name] ?? 0;
    for (let k = values.length - integers; k < values.length; k += 1) {
      if (stdDevs[k] !== 0) throw new ParaxialError(STATUS.INVALID_INPUT, 'invalid_input', `${order[k] ?? k}.stdDev`, 'an integer argument is exact');
    }
    const { outputs, gradient } = callMeasured(name, values, stdDevs);
    const fields = kind === 'S' || kind === 'P' ? outputs.map((_, i) => (kind === 'S' ? member : String(i))) : SHAPES[kind];
    /** @type {Array<{kind: string, input: string, output: string}>} */
    const warnings = [];
    /** @type {Record<string, string>} */
    const unavailable = {};
    const ok = outputs.map((o, i) => {
      const [tag, ...rest] = o.note.split(':');
      const detail = rest.join(':');
      if (tag === 'near_limit') warnings.push({ kind: 'near_limit', input: detail, output: fields[i] });
      if (tag === 'unavailable') unavailable[fields[i]] = detail;
      return tag !== 'unavailable';
    });
    for (const input of new Set(warnings.map((w) => w.input))) {
      console.warn(`${member}: near_limit: input ${input} is within two standard deviations of its limit`);
    }
    return Object.freeze({
      value: shape(kind, outputs.map((o, i) => (ok[i] ? o.value : null))),
      stdDev: shape(kind, outputs.map((o, i) => (ok[i] ? o.stdDev : null))),
      gradient: shape(kind, gradient.map((g, i) => (ok[i] ? Object.freeze(g) : null))),
      warnings: Object.freeze(warnings),
      unavailable: Object.freeze(unavailable),
    });
  }

  /** @param {string} name @param {readonly unknown[]} args */
  function callSingle(name, args) {
    const values = flatten(args).map(Math.fround);
    if (name === 'system_seidel') values.unshift(/** @type {unknown[]} */ (args[0]).length);
    const id = numbers.get(name);
    const at = exports.rm_paraxial_wasm_args(values.length);
    new Float64Array(memory.buffer, at, values.length).set(values);
    const status = exports.rm_paraxial_wasm_call_f32(id);
    if (status !== 0) throw errorOf(status);
    return Array.from(new Float64Array(memory.buffer, exports.rm_paraxial_wasm_result_ptr(), exports.rm_paraxial_wasm_result_len()), Math.fround);
  }

  /** @param {string} name @param {string} kind @param {string} layout @param {readonly unknown[]} args */
  function callRatio(name, kind, layout, args) {
    /** @type {unknown[]} */ const values = [];
    /** @param {unknown} value */
    const visit = (value) => {
      if (typeof value === 'bigint' || typeof value === 'number' || (value !== null && typeof value === 'object' && 'num' in value)) values.push(value);
      else if (value !== null && typeof value === 'object') Object.values(value).forEach(visit);
      else throw fail(STATUS.INVALID_INPUT, '', 'expected bigint or ratio');
    };
    args.forEach(visit);
    if (values.length !== layout.length) throw fail(STATUS.BAD_CALL, '', 'wrong argument count');
    const nominal = new Float64Array(values.length);
    const ratios = new BigInt64Array(values.length * 2);
    for (let i = 0; i < values.length; i += 1) {
      const value = values[i];
      if (layout[i] !== 'r') {
        if (typeof value !== 'number' || !Number.isFinite(value)) throw fail(STATUS.INVALID_INPUT, '', 'structure fields and order arguments must be finite numbers');
        nominal[i] = value;
        continue;
      }
      const pair = typeof value === 'bigint' ? { num: value, den: 1n } : /** @type {{num: bigint, den: bigint}} */ (value);
      if (!pair || typeof pair.num !== 'bigint' || typeof pair.den !== 'bigint' || pair.den === 0n || [pair.num, pair.den].some((n) => n < -(1n << 63n) || n >= (1n << 63n))) throw fail(STATUS.INVALID_INPUT, '', 'ratio parts must be signed 64-bit integers and denominator nonzero');
      if (kind !== 'exact' && pair.num % pair.den === 0n && BigInt(Number(pair.num / pair.den)) !== pair.num / pair.den) throw fail(STATUS.INVALID_INPUT, '', 'integer cannot be represented exactly as f64');
      ratios.set([pair.num, pair.den], 2 * i);
    }
    const at = exports.rm_paraxial_wasm_args(values.length);
    const rt = exports.rm_paraxial_wasm_ratios(ratios.length);
    new Float64Array(memory.buffer, at, values.length).set(nominal);
    new BigInt64Array(memory.buffer, rt, ratios.length).set(ratios);
    const status = exports.rm_paraxial_wasm_call_ratio(numbers.get(name));
    if (status !== 0) throw errorOf(status);
    if (kind === 'exact') {
      const text = new TextDecoder().decode(new Uint8Array(memory.buffer, exports.rm_paraxial_wasm_notes_ptr(), exports.rm_paraxial_wasm_notes_len()));
      const [num, den] = text.split(';').map(BigInt);
      return Object.freeze({ num, den });
    }
    const data = Array.from(new Float64Array(memory.buffer, exports.rm_paraxial_wasm_result_ptr(), exports.rm_paraxial_wasm_result_len()));
    return shape(TABLE.find((row) => row[1] === name)[3], data);
  }

  /** @type {{call: typeof call, callMeasured: typeof callMeasured, [member: string]: unknown}} */
  const api = /** @type {{call: typeof call, callMeasured: typeof callMeasured, [member: string]: unknown}} */ ({ call });
  // Not enumerable: the members that tools list with Object.keys stay the plain ones.
  Object.defineProperty(api, 'callMeasured', { value: callMeasured, enumerable: false });
  for (const [member, name, names, kind] of TABLE) {
    const order = names.split(',');
    const fast = name !== 'system_seidel';
    /** @param {...unknown} args */
    api[member] = (...args) => {
      // Plain fast path: numbers only, no record inspection.
      let plain = true;
      for (let k = 0; k < args.length; k += 1) {
        if (typeof args[k] !== 'number') { plain = false; break; }
      }
      if (fast && plain) return shape(kind, call(name, args));
      let list = args;
      if (args.length === 1 && args[0] !== null && typeof args[0] === 'object' && !Array.isArray(args[0]) && order.every((key) => key in /** @type {object} */ (args[0]))) {
        list = order.map((key) => /** @type {Record<string, unknown>} */ (args[0])[key]);
      }
      if (hasRecord(list)) return measured(member, name, order, kind, list);
      if (name === 'system_seidel') list = [/** @type {readonly unknown[]} */ (list[0]).length, ...list];
      return shape(kind, call(name, list));
    };
  }
  for (const [member, name, single, ratioKind, layout] of NUMBER_FORMS) {
    const key = String(member);
    if (single) api[`${key}F32`] = (...args) => shape(TABLE.find((row) => row[1] === name)[3], callSingle(String(name), args));
    if (ratioKind !== '-') {
      api[`${key}Ratio`] = (...args) => callRatio(String(name), String(ratioKind), String(layout), args);
      api[`${key}I64`] = api[`${key}Ratio`];
    }
  }
  return Object.freeze(api);
}

/** File name of the module packaged next to this file (wasm/build-npm.sh copies it). */
const WASM_FILE = 'paraxial.wasm';

/**
 * Bytes of the packaged module: Node reads the file, a browser fetches it.
 * @returns {Promise<ArrayBuffer | Uint8Array>}
 */
async function packagedBytes() {
  const url = new URL(WASM_FILE, import.meta.url);
  if (url.protocol === 'file:') {
    // Module names in variables: the type check of this file has no Node declarations.
    const fsName = 'node:fs/promises';
    const urlName = 'node:url';
    const { readFile } = await import(fsName);
    const { fileURLToPath } = await import(urlName);
    return /** @type {Uint8Array} */ (await readFile(fileURLToPath(url)));
  }
  const response = await fetch(url);
  if (!response.ok) throw new Error(`cannot fetch ${url.href}: ${response.status}`);
  return response.arrayBuffer();
}

/**
 * Load the module. With no argument, load the .wasm file packaged next to this file.
 * @param {ArrayBuffer | ArrayBufferView | WebAssembly.Module} [source]
 */
export async function load(source) {
  if (source === undefined) source = await packagedBytes();
  let instance;
  if (source instanceof WebAssembly.Module) instance = await WebAssembly.instantiate(source, {});
  else instance = (await WebAssembly.instantiate(/** @type {BufferSource} */ (source), {})).instance;
  const { exports } = /** @type {{exports: WasmExports}} */ (instance);
  /** @param {number} address */
  const text = (address) => readText(exports.memory, address);
  const count = exports.rm_paraxial_wasm_function_count();
  const names = [];
  for (let k = 0; k < count; k += 1) names.push(text(exports.rm_paraxial_wasm_function_name(k)));
  const numbers = new Map(names.map((name, k) => [name, k]));
  return {
    version: text(exports.rm_paraxial_wasm_version()),
    exports,
    functionNames: Object.freeze(names),
    f64: makeApi(exports, numbers, 'rm_paraxial_wasm_call', 'rm_paraxial_wasm_call_u'),
    f32: makeApi(exports, numbers, 'rm_paraxial_wasm_call_f32', 'rm_paraxial_wasm_call_u_f32'),
  };
}
