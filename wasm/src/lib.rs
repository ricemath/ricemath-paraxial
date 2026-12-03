//! WebAssembly module with a plain C ABI. One numbered call export for f64 and one for f32.
//! The module has no import. Argument and result lists are f64 values in module memory.
use core::cell::RefCell;
use core::ffi::CStr;
use core::marker::PhantomData;
use ricemath_paraxial::{Complex, Error, Float, RayMatrix, Waist, beam, cardinal, cavity, gaussian};
use ricemath_paraxial_capi::{Fault as CoreFault, RmParaxialErrorDetail, fault_of};

/// Status of a call that the module refused before it called the core.
pub const RM_PARAXIAL_WASM_BAD_CALL: i32 = 100;
/// Largest number of values in one argument list.
pub const MAX_VALUES: usize = 16_777_216;

/// Names of the functions. The index is the function number: the 25 functions of the C library
/// in the order of its export lines, then the other public functions in module order.
pub const FUNCTION_NAMES: [&CStr; 49] = [
    c"propagation", c"thin_lens", c"curved_mirror", c"curved_interface", c"compose",
    c"trace_ray", c"determinant", c"rayleigh_range", c"beam_radius", c"wavefront_curvature",
    c"gouy_phase", c"divergence_half_angle", c"waist_from_beam", c"transform_q",
    c"waist_after_system", c"g_parameter", c"cavity_waist", c"gouy_phase_one_pass",
    c"thick_lens_matrix", c"thick_lens_focal_length", c"thin_lens_image", c"cardinal_points",
    c"surface_seidel", c"mirror_spot_radii", c"system_matrix", c"mode_overlap",
    c"mode_matching_distances", c"system_image", c"matrix_from_cardinal",
    c"round_trip_stability", c"round_trip_q", c"round_trip_gouy", c"rayleigh_range_m2",
    c"divergence_half_angle_m2", c"gouy_phase_hermite_gauss", c"gouy_phase_laguerre_gauss",
    c"abbe_number", c"partial_dispersion", c"axial_colour", c"achromat_powers",
    c"secondary_spectrum", c"grin_medium", c"matrix_power", c"real_refract", c"real_transfer",
    c"system_seidel", c"stop_shift_seidel", c"thin_lens_seidel", c"best_form_shape",
];

/// Why a call failed.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// The call is wrong: argument count, function number or list size.
    BadCall(&'static str),
    /// The core function gave an error.
    Core(CoreFault),
}

struct Reader<'a, T> {
    values: &'a [f64],
    next: usize,
    bad: bool,
    kind: PhantomData<T>,
}

impl<T: Float> Reader<'_, T> {
    fn t(&mut self) -> T {
        let value = self.values.get(self.next).copied().unwrap_or(0.0);
        self.next += 1;
        T::from_f64(value)
    }
    fn matrix(&mut self) -> RayMatrix<T> {
        RayMatrix { a: self.t(), b: self.t(), c: self.t(), d: self.t() }
    }
    fn complex(&mut self) -> Complex<T> {
        Complex { re: self.t(), im: self.t() }
    }
    fn waist(&mut self) -> Waist<T> {
        Waist { radius: self.t(), position: self.t() }
    }
    fn unsigned(&mut self) -> u32 {
        let value = self.values.get(self.next).copied().unwrap_or(0.0);
        self.next += 1;
        self.whole(value)
    }
    fn signed(&mut self) -> i32 {
        let value = self.values.get(self.next).copied().unwrap_or(0.0);
        self.next += 1;
        let magnitude = i32::try_from(self.whole(value.abs())).unwrap_or(0);
        if value < 0.0 { -magnitude } else { magnitude }
    }
    /// A whole number in 0..=u32::MAX, read bit by bit; any other value sets `bad`.
    fn whole(&mut self, value: f64) -> u32 {
        let mut rest = value;
        let mut number = 0_u32;
        for bit in (0..32).rev() {
            let weight = f64::from(1_u32 << bit);
            if rest >= weight {
                number |= 1 << bit;
                rest -= weight;
            }
        }
        if rest.to_bits() << 1 != 0 || value.is_nan() {
            self.bad = true;
        }
        number
    }
}

fn finish<T: Float, R: AsRef<[T]>>(
    args: &[f64],
    names: &[&str],
    out: &mut Vec<f64>,
    f: impl FnOnce(&mut Reader<'_, T>) -> Result<R, Error>,
) -> Result<(), Fault> {
    if args.len() != names.len() {
        return Err(Fault::BadCall("wrong argument count"));
    }
    let mut reader = Reader { values: args, next: 0, bad: false, kind: PhantomData };
    let result = f(&mut reader);
    if reader.bad {
        return Err(Fault::BadCall("argument is not a whole number in range"));
    }
    match result {
        Ok(value) => {
            out.extend(value.as_ref().iter().map(|x| x.to_f64()));
            Ok(())
        }
        Err(e) => Err(Fault::Core(fault_of(&e, names))),
    }
}

/// Call the function with the number `function`. The core runs in `T`; each float argument is
/// rounded to `T`. A result struct gives its fields in field order. On error `out` is empty.
///
/// # Errors
/// `Fault::BadCall` for a wrong count, an unknown number or a list above 16777216 values;
/// `Fault::Core` for an error of the core function.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    if args.len() > MAX_VALUES {
        return Err(Fault::BadCall("too many values"));
    }
    let result = dispatch::<T>(function, args, out);
    if result.is_err() {
        out.clear();
    }
    result
}

fn dispatch<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    match function {
        7 => finish(args, &["waist_radius", "wavelength", "index"], out, |r: &mut Reader<'_, T>| {
            gaussian::rayleigh_range(r.t(), r.t(), r.t()).map(|v| [v])
        }),
        8 => finish(args, &["waist_radius", "rayleigh_range", "z"], out, |r: &mut Reader<'_, T>| {
            gaussian::beam_radius(r.t(), r.t(), r.t()).map(|v| [v])
        }),
        9 => finish(args, &["rayleigh_range", "z"], out, |r: &mut Reader<'_, T>| {
            gaussian::wavefront_curvature(r.t(), r.t()).map(|v| [v])
        }),
        10 => finish(args, &["rayleigh_range", "z"], out, |r: &mut Reader<'_, T>| {
            gaussian::gouy_phase(r.t(), r.t()).map(|v| [v])
        }),
        11 => finish(args, &["waist_radius", "wavelength", "index"], out, |r: &mut Reader<'_, T>| {
            gaussian::divergence_half_angle(r.t(), r.t(), r.t()).map(|v| [v])
        }),
        12 => finish(
            args,
            &["beam_radius", "curvature", "wavelength", "index"],
            out,
            |r: &mut Reader<'_, T>| {
                gaussian::waist_from_beam(r.t(), r.t(), r.t(), r.t()).map(|w| [w.radius, w.position])
            },
        ),
        13 => finish(
            args,
            &["m_a", "m_b", "m_c", "m_d", "q_re", "q_im"],
            out,
            |r: &mut Reader<'_, T>| beam::transform_q(r.matrix(), r.complex()).map(|q| [q.re, q.im]),
        ),
        14 => finish(
            args,
            &["m_a", "m_b", "m_c", "m_d", "waist_radius", "waist_position", "wavelength", "index_in", "index_out"],
            out,
            |r: &mut Reader<'_, T>| {
                beam::waist_after_system(r.matrix(), r.waist(), r.t(), r.t(), r.t())
                    .map(|w| [w.radius, w.position])
            },
        ),
        15 => finish(args, &["length", "curvature"], out, |r: &mut Reader<'_, T>| {
            cavity::g_parameter(r.t(), r.t()).map(|v| [v])
        }),
        16 => finish(
            args,
            &["length", "curvature_1", "curvature_2", "wavelength"],
            out,
            |r: &mut Reader<'_, T>| {
                cavity::cavity_waist(r.t(), r.t(), r.t(), r.t()).map(|w| [w.radius, w.position])
            },
        ),
        17 => finish(args, &["length", "curvature_1", "curvature_2"], out, |r: &mut Reader<'_, T>| {
            cavity::gouy_phase_one_pass(r.t(), r.t(), r.t()).map(|v| [v])
        }),
        21 => finish(
            args,
            &["m_a", "m_b", "m_c", "m_d", "index_in", "index_out"],
            out,
            |r: &mut Reader<'_, T>| {
                cardinal::cardinal_points(r.matrix(), r.t(), r.t()).map(|p| {
                    [
                        p.power,
                        p.front_focal_point,
                        p.back_focal_point,
                        p.front_principal_point,
                        p.back_principal_point,
                        p.front_nodal_point,
                        p.back_nodal_point,
                    ]
                })
            },
        ),
        23 => finish(
            args,
            &["length", "curvature_1", "curvature_2", "wavelength"],
            out,
            |r: &mut Reader<'_, T>| {
                cavity::mirror_spot_radii(r.t(), r.t(), r.t(), r.t()).map(|(a, b)| [a, b])
            },
        ),
        25 => finish(args, &["q1_re", "q1_im", "q2_re", "q2_im"], out, |r: &mut Reader<'_, T>| {
            beam::mode_overlap(r.complex(), r.complex()).map(|v| [v])
        }),
        26 => finish(
            args,
            &["waist_in", "waist_out", "focal_length", "wavelength", "index"],
            out,
            |r: &mut Reader<'_, T>| {
                beam::mode_matching_distances(r.t(), r.t(), r.t(), r.t(), r.t()).map(|(a, b)| [a, b])
            },
        ),
        27 => finish(
            args,
            &["m_a", "m_b", "m_c", "m_d", "object_distance"],
            out,
            |r: &mut Reader<'_, T>| {
                cardinal::system_image(r.matrix(), r.t()).map(|i| [i.distance, i.magnification])
            },
        ),
        28 => finish(
            args,
            &["power", "front_principal_point", "back_principal_point", "index_in", "index_out"],
            out,
            |r: &mut Reader<'_, T>| {
                cardinal::matrix_from_cardinal(r.t(), r.t(), r.t(), r.t(), r.t())
                    .map(|m| [m.a, m.b, m.c, m.d])
            },
        ),
        29 => finish(args, &["m_a", "m_b", "m_c", "m_d"], out, |r: &mut Reader<'_, T>| {
            cavity::round_trip_stability(r.matrix()).map(|v| [v])
        }),
        30 => finish(args, &["m_a", "m_b", "m_c", "m_d"], out, |r: &mut Reader<'_, T>| {
            cavity::round_trip_q(r.matrix()).map(|q| [q.re, q.im])
        }),
        31 => finish(args, &["m_a", "m_b", "m_c", "m_d"], out, |r: &mut Reader<'_, T>| {
            cavity::round_trip_gouy(r.matrix()).map(|v| [v])
        }),
        32 => finish(
            args,
            &["waist_radius", "wavelength", "index", "m2"],
            out,
            |r: &mut Reader<'_, T>| gaussian::rayleigh_range_m2(r.t(), r.t(), r.t(), r.t()).map(|v| [v]),
        ),
        33 => finish(
            args,
            &["waist_radius", "wavelength", "index", "m2"],
            out,
            |r: &mut Reader<'_, T>| {
                gaussian::divergence_half_angle_m2(r.t(), r.t(), r.t(), r.t()).map(|v| [v])
            },
        ),
        34 => finish(args, &["rayleigh_range", "z", "m", "n"], out, |r: &mut Reader<'_, T>| {
            gaussian::gouy_phase_hermite_gauss(r.t(), r.t(), r.unsigned(), r.unsigned()).map(|v| [v])
        }),
        35 => finish(args, &["rayleigh_range", "z", "p", "l"], out, |r: &mut Reader<'_, T>| {
            gaussian::gouy_phase_laguerre_gauss(r.t(), r.t(), r.unsigned(), r.signed()).map(|v| [v])
        }),
        _ => Err(Fault::BadCall("unknown function number")),
    }
}

struct State {
    args: Vec<f64>,
    result: Vec<f64>,
    detail: RmParaxialErrorDetail,
}

fn zero_detail(code: i32) -> RmParaxialErrorDetail {
    RmParaxialErrorDetail {
        code,
        set: 0,
        expected: 0,
        found: 0,
        index: 0,
        expected_value: 0.0,
        found_value: 0.0,
        field: [0; 32],
        reason: [0; 128],
    }
}

std::thread_local! {
    static STATE: RefCell<State> = const {
        RefCell::new(State { args: Vec::new(), result: Vec::new(), detail: zero_detail_const() })
    };
}

const fn zero_detail_const() -> RmParaxialErrorDetail {
    zero_detail(0)
}

fn address<P>(pointer: *const P) -> u32 {
    u32::try_from(pointer.addr()).unwrap_or(0)
}

fn run<T: Float>(function: u32) -> i32 {
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        let State { args, result, detail } = &mut *state;
        match call::<T>(function, args, result) {
            Ok(()) => {
                *detail = zero_detail(0);
                0
            }
            Err(Fault::BadCall(_)) => {
                *detail = zero_detail(RM_PARAXIAL_WASM_BAD_CALL);
                RM_PARAXIAL_WASM_BAD_CALL
            }
            Err(Fault::Core(fault)) => {
                *detail = fault.detail();
                detail.code
            }
        }
    })
}

/// Set the argument list to `count` zero values and give its address; 0 when `count` is too large.
#[unsafe(no_mangle)]
pub extern "C" fn rm_paraxial_wasm_args(count: u32) -> u32 {
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        let Ok(count) = usize::try_from(count) else { return 0 };
        if count > MAX_VALUES {
            return 0;
        }
        state.args.clear();
        state.args.resize(count, 0.0);
        address(state.args.as_ptr())
    })
}

/// Call function `function` in f64. Give 0, the C code of a core error, or 100.
#[unsafe(no_mangle)]
pub extern "C" fn rm_paraxial_wasm_call(function: u32) -> i32 {
    run::<f64>(function)
}

/// Call function `function` with each float argument rounded to f32.
#[unsafe(no_mangle)]
pub extern "C" fn rm_paraxial_wasm_call_f32(function: u32) -> i32 {
    run::<f32>(function)
}

/// Address of the result list of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_paraxial_wasm_result_ptr() -> u32 {
    STATE.with(|cell| address(cell.borrow().result.as_ptr()))
}

/// Number of values in the result list of the last call.
#[unsafe(no_mangle)]
pub extern "C" fn rm_paraxial_wasm_result_len() -> u32 {
    STATE.with(|cell| u32::try_from(cell.borrow().result.len()).unwrap_or(0))
}

/// Address of the detail struct of the last call (the layout of `RmParaxialErrorDetail`).
#[unsafe(no_mangle)]
pub extern "C" fn rm_paraxial_wasm_error_ptr() -> u32 {
    STATE.with(|cell| address(&raw const cell.borrow().detail))
}

/// Number of functions.
#[unsafe(no_mangle)]
pub extern "C" fn rm_paraxial_wasm_function_count() -> u32 {
    u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0)
}

/// Address of the NUL-terminated name of function `function`; 0 for an unknown number.
#[unsafe(no_mangle)]
pub extern "C" fn rm_paraxial_wasm_function_name(function: u32) -> u32 {
    usize::try_from(function)
        .ok()
        .and_then(|k| FUNCTION_NAMES.get(k))
        .map_or(0, |name| address(name.as_ptr()))
}

/// Address of the NUL-terminated name of a status code (`bad_call` for 100).
#[unsafe(no_mangle)]
pub extern "C" fn rm_paraxial_wasm_status_name(status: i32) -> u32 {
    let name = if status == RM_PARAXIAL_WASM_BAD_CALL {
        c"bad_call"
    } else {
        match status & 255 {
            0 => c"ok",
            1 => c"invalid_input",
            2 => c"no_value",
            3 => c"null_pointer",
            4 => c"panic",
            _ => c"unknown_error",
        }
    };
    address(name.as_ptr())
}

/// Address of the NUL-terminated version text.
#[unsafe(no_mangle)]
pub extern "C" fn rm_paraxial_wasm_version() -> u32 {
    address(concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn case<T: Float, R: AsRef<[T]>, const N: usize>(
        function: u32,
        args: [f64; N],
        direct: impl FnOnce([T; N]) -> Result<R, Error>,
    ) {
        let expected = direct(args.map(T::from_f64));
        assert!(expected.is_ok(), "function {function}: the direct call must be valid");
        let mut out = Vec::new();
        assert!(call::<T>(function, &args, &mut out).is_ok(), "function {function}");
        let want: Vec<u64> = expected.iter().flat_map(|r| r.as_ref().iter()).map(|x| x.to_f64().to_bits()).collect();
        let got: Vec<u64> = out.iter().map(|x| x.to_bits()).collect();
        assert_eq!(got, want, "function {function}");
    }

    fn all<T: Float>() {
        let m = [1.0, 0.1, -5.0, 0.5];
        let r = [0.5, 1.0, -0.75, 0.5];
        case::<T, _, 3>(7, [1e-3, 5e-7, 1.0], |[a, b, c]| gaussian::rayleigh_range(a, b, c).map(|v| [v]));
        case::<T, _, 3>(8, [1e-3, 2e-3, 1e-3], |[a, b, c]| gaussian::beam_radius(a, b, c).map(|v| [v]));
        case::<T, _, 2>(9, [2.0, 1.0], |[a, b]| gaussian::wavefront_curvature(a, b).map(|v| [v]));
        case::<T, _, 2>(10, [2.0, 1.0], |[a, b]| gaussian::gouy_phase(a, b).map(|v| [v]));
        case::<T, _, 3>(11, [1e-3, 5e-7, 1.0], |[a, b, c]| gaussian::divergence_half_angle(a, b, c).map(|v| [v]));
        case::<T, _, 4>(12, [1e-3, 0.5, 5e-7, 1.0], |[a, b, c, d]| {
            gaussian::waist_from_beam(a, b, c, d).map(|w| [w.radius, w.position])
        });
        case::<T, _, 6>(13, [1.0, 0.5, 0.0, 1.0, 0.1, 0.2], |[a, b, c, d, e, f]| {
            beam::transform_q(RayMatrix { a, b, c, d }, Complex { re: e, im: f }).map(|q| [q.re, q.im])
        });
        case::<T, _, 9>(14, [1.0, 0.5, 0.0, 1.0, 1e-3, 0.0, 5e-7, 1.0, 1.0], |[a, b, c, d, e, f, g, h, i]| {
            beam::waist_after_system(RayMatrix { a, b, c, d }, Waist { radius: e, position: f }, g, h, i)
                .map(|w| [w.radius, w.position])
        });
        case::<T, _, 2>(15, [0.1, 2.0], |[a, b]| cavity::g_parameter(a, b).map(|v| [v]));
        case::<T, _, 4>(16, [0.1, 5.0, 5.0, 5e-7], |[a, b, c, d]| {
            cavity::cavity_waist(a, b, c, d).map(|w| [w.radius, w.position])
        });
        case::<T, _, 3>(17, [0.1, 5.0, 5.0], |[a, b, c]| cavity::gouy_phase_one_pass(a, b, c).map(|v| [v]));
        case::<T, _, 6>(21, [m[0], m[1], m[2], m[3], 1.0, 1.0], |[a, b, c, d, e, f]| {
            cardinal::cardinal_points(RayMatrix { a, b, c, d }, e, f).map(|p| {
                [p.power, p.front_focal_point, p.back_focal_point, p.front_principal_point,
                 p.back_principal_point, p.front_nodal_point, p.back_nodal_point]
            })
        });
        case::<T, _, 4>(23, [0.1, 5.0, 5.0, 5e-7], |[a, b, c, d]| {
            cavity::mirror_spot_radii(a, b, c, d).map(|(x, y)| [x, y])
        });
        case::<T, _, 4>(25, [0.0, 0.5, 0.1, 0.6], |[a, b, c, d]| {
            beam::mode_overlap(Complex { re: a, im: b }, Complex { re: c, im: d }).map(|v| [v])
        });
        case::<T, _, 5>(26, [1e-3, 2e-3, 0.1, 5e-7, 1.0], |[a, b, c, d, e]| {
            beam::mode_matching_distances(a, b, c, d, e).map(|(x, y)| [x, y])
        });
        case::<T, _, 5>(27, [m[0], m[1], m[2], m[3], 0.5], |[a, b, c, d, e]| {
            cardinal::system_image(RayMatrix { a, b, c, d }, e).map(|i| [i.distance, i.magnification])
        });
        case::<T, _, 5>(28, [5.0, 0.01, 0.02, 1.0, 1.0], |[a, b, c, d, e]| {
            cardinal::matrix_from_cardinal(a, b, c, d, e).map(|x| [x.a, x.b, x.c, x.d])
        });
        case::<T, _, 4>(29, r, |[a, b, c, d]| cavity::round_trip_stability(RayMatrix { a, b, c, d }).map(|v| [v]));
        case::<T, _, 4>(30, r, |[a, b, c, d]| {
            cavity::round_trip_q(RayMatrix { a, b, c, d }).map(|q| [q.re, q.im])
        });
        case::<T, _, 4>(31, r, |[a, b, c, d]| cavity::round_trip_gouy(RayMatrix { a, b, c, d }).map(|v| [v]));
        case::<T, _, 4>(32, [1e-3, 5e-7, 1.0, 1.3], |[a, b, c, d]| {
            gaussian::rayleigh_range_m2(a, b, c, d).map(|v| [v])
        });
        case::<T, _, 4>(33, [1e-3, 5e-7, 1.0, 1.3], |[a, b, c, d]| {
            gaussian::divergence_half_angle_m2(a, b, c, d).map(|v| [v])
        });
        case::<T, _, 4>(34, [2.0, 1.0, 2.0, 3.0], |[a, b, _, _]| {
            gaussian::gouy_phase_hermite_gauss(a, b, 2, 3).map(|v| [v])
        });
        case::<T, _, 4>(35, [2.0, 1.0, 1.0, -2.0], |[a, b, _, _]| {
            gaussian::gouy_phase_laguerre_gauss(a, b, 1, -2).map(|v| [v])
        });
    }

    fn set_args(values: &[f64]) {
        let pointer = rm_paraxial_wasm_args(u32::try_from(values.len()).unwrap_or(0));
        assert!(pointer != 0 || values.is_empty());
        STATE.with(|cell| cell.borrow_mut().args.copy_from_slice(values));
    }

    fn field() -> Vec<u8> {
        STATE.with(|cell| {
            let detail = cell.borrow().detail;
            let bytes: Vec<u8> = detail.field.iter().map(|c| c.to_ne_bytes()[0]).collect();
            bytes.into_iter().take_while(|b| *b != 0).collect()
        })
    }

    #[test]
    fn each_function_gives_the_core_bits() {
        all::<f64>();
        all::<f32>();
    }

    #[test]
    fn core_errors_give_the_c_code_and_field() {
        // beam, cardinal, cavity, gaussian: (function, arguments, code, field)
        let cases: [(u32, &[f64], i32, &str); 4] = [
            (26, &[0.0, 2e-3, 0.1, 5e-7, 1.0], 257, "waist_in"),
            (28, &[5.0, 0.01, 0.02, 0.0, 1.0], 1025, "index_in"),
            (15, &[-1.0, 2.0], 257, "length"),
            (7, &[0.0, 5e-7, 1.0], 257, "waist_radius"),
        ];
        for (function, args, code, name) in cases {
            set_args(args);
            assert_eq!(rm_paraxial_wasm_call(function), code, "function {function}");
            assert_eq!(rm_paraxial_wasm_result_len(), 0);
            assert_eq!(field(), name.as_bytes());
        }
    }

    #[test]
    fn a_wrong_call_gives_100_and_no_result() {
        for (function, args) in [(7_u32, vec![1.0]), (999, vec![1.0, 2.0, 3.0]), (36, vec![]), (34, vec![1.0, 1.0, -1.0, 0.0])] {
            set_args(&args);
            assert_eq!(rm_paraxial_wasm_call(function), RM_PARAXIAL_WASM_BAD_CALL);
            assert_eq!(rm_paraxial_wasm_call_f32(function), RM_PARAXIAL_WASM_BAD_CALL);
            assert_eq!(rm_paraxial_wasm_result_len(), 0);
        }
    }

    #[test]
    fn the_name_table_has_the_c_export_lines() {
        let source = include_str!("../../capi/src/lib.rs");
        let names: Vec<&str> = source
            .lines()
            .filter_map(|line| line.strip_prefix("export!(\""))
            .filter_map(|rest| rest.split("\", ").nth(1))
            .filter_map(|rest| rest.split(", ").nth(2))
            .filter_map(|path| path.split("::").nth(1))
            .collect();
        assert_eq!(names.len(), 23);
        for (k, name) in names.iter().enumerate() {
            let listed = FUNCTION_NAMES.get(k).map(|n| n.to_bytes());
            assert_eq!(listed, Some(name.as_bytes()), "export line {k}");
        }
        assert_eq!(FUNCTION_NAMES.len(), 49);
        assert_eq!(rm_paraxial_wasm_function_count(), 49);
    }
}
