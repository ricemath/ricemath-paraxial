//! WebAssembly module with a plain C ABI. One numbered call export for f64 and one for f32.
//! The module has no import. Argument and result lists are f64 values in module memory.
#[rustfmt::skip]
mod imp {
use core::{cell::RefCell, ffi::CStr, marker::PhantomData};
use ricemath_paraxial::{Complex, Error, Float, Ray, RayMatrix, SeidelSums, Waist, beam, cardinal, cavity, gaussian, lens, matrix, modes, seidel};
use ricemath_paraxial_capi::{Fault as CoreFault, RmParaxialErrorDetail, fault_of};

/// Status of a call that the module refused before it called the core.
pub const RM_PARAXIAL_WASM_BAD_CALL: i32 = 100;
/// Largest number of values in one argument list.
pub const MAX_VALUES: usize = 16_777_216;

/// Names of the functions. The index is the function number: the 25 functions of the C library
/// in the order of its export lines, then the other public functions in module order.
pub const FUNCTION_NAMES: [&CStr; 54] = [
    c"propagation", c"thin_lens", c"curved_mirror", c"curved_interface", c"compose", c"trace_ray",
    c"determinant", c"rayleigh_range", c"beam_radius", c"wavefront_curvature", c"gouy_phase",
    c"divergence_half_angle", c"waist_from_beam", c"transform_q", c"waist_after_system",
    c"g_parameter", c"cavity_waist", c"gouy_phase_one_pass", c"thick_lens_matrix",
    c"thick_lens_focal_length", c"thin_lens_image", c"cardinal_points", c"surface_seidel",
    c"mirror_spot_radii", c"system_matrix", c"mode_overlap", c"mode_matching_distances",
    c"system_image", c"matrix_from_cardinal", c"round_trip_stability", c"round_trip_q",
    c"round_trip_gouy", c"rayleigh_range_m2", c"divergence_half_angle_m2",
    c"gouy_phase_hermite_gauss", c"gouy_phase_laguerre_gauss", c"abbe_number",
    c"partial_dispersion", c"axial_colour", c"achromat_powers", c"secondary_spectrum",
    c"grin_medium", c"matrix_power", c"real_refract", c"real_transfer", c"system_seidel",
    c"stop_shift_seidel", c"thin_lens_seidel", c"best_form_shape",
    c"hermite_gauss_amplitude", c"hermite_gauss_intensity", c"laguerre_gauss_amplitude",
    c"laguerre_gauss_intensity", c"elliptical_gauss_amplitude",
];

/// Why a call failed.
#[derive(Clone, Copy, Debug)]
pub enum Fault {
    /// The call is wrong: argument count, function number or list size.
    BadCall(&'static str),
    /// The core function gave an error.
    Core(CoreFault),
}

struct Reader<'a, T> { values: &'a [f64], next: usize, bad: bool, kind: PhantomData<T> }

impl<T: Float> Reader<'_, T> {
    fn raw(&mut self) -> f64 { self.next += 1; self.values.get(self.next - 1).copied().unwrap_or(0.0) }
    fn t(&mut self) -> T { T::from_f64(self.raw()) }
    fn matrix(&mut self) -> RayMatrix<T> { RayMatrix { a: self.t(), b: self.t(), c: self.t(), d: self.t() } }
    fn complex(&mut self) -> Complex<T> { Complex { re: self.t(), im: self.t() } }
    fn waist(&mut self) -> Waist<T> { Waist { radius: self.t(), position: self.t() } }
    fn ray(&mut self) -> Ray<T> { Ray { height: self.t(), slope: self.t() } }
    fn sums(&mut self) -> SeidelSums<T> { SeidelSums { spherical: self.t(), coma: self.t(), astigmatism: self.t(), petzval: self.t(), distortion: self.t() } }
    fn list(&mut self, n: usize) -> Vec<T> { (0..n).map(|_| self.t()).collect() }
    fn unsigned(&mut self) -> u32 { let v = self.raw(); self.whole(v) }
    fn signed(&mut self) -> i32 {
        let v = self.raw();
        let magnitude = i32::try_from(self.whole(v.abs())).unwrap_or(0);
        if v < 0.0 { -magnitude } else { magnitude }
    }
    /// A whole number in `0..=u32::MAX`, read bit by bit; any other value sets `bad`.
    fn whole(&mut self, value: f64) -> u32 {
        let (mut rest, mut number) = (value, 0_u32);
        for bit in (0..32).rev() {
            let weight = f64::from(1_u32 << bit);
            if rest >= weight { number |= 1 << bit; rest -= weight; }
        }
        self.bad |= rest.to_bits() << 1 != 0 || value.is_nan();
        number
    }
}

// Structured transport values occupy several slots but one C argument position.
// Keep transport arity checks separate from the names used by the C error encoder.
fn error_arguments<'a>(function: u32, transport: &'a [&'static str]) -> &'a [&'static str] {
    match function {
        4 => &["second", "first"],
        5 => &["m", "ray"],
        6 | 29..=31 => &["m"],
        13 => &["m", "q"],
        14 => &["m", "waist", "wavelength", "index_in", "index_out"],
        21 => &["m", "index_in", "index_out"],
        22 => &["curvature", "index_before", "index_after", "marginal", "chief"],
        25 => &["q1", "q2"],
        27 => &["m", "object_distance"],
        42 => &["m", "n"],
        43 => &["curvature", "index_before", "index_after", "ray"],
        44 => &["distance", "ray"],
        46 => &["sums", "e"],
        _ => transport,
    }
}

fn finish<T: Float, R: AsRef<[T]>>(function: u32, args: &[f64], names: &[&'static str], out: &mut Vec<f64>, f: impl FnOnce(&mut Reader<'_, T>) -> Result<R, Error>) -> Result<(), Fault> {
    if args.len() != names.len() { return Err(Fault::BadCall("wrong argument count")); }
    let mut reader = Reader { values: args, next: 0, bad: false, kind: PhantomData };
    let result = f(&mut reader);
    if reader.bad { return Err(Fault::BadCall("argument is not a whole number in range")); }
    let value = result.map_err(|e| Fault::Core(fault_of(&e, error_arguments(function, names))))?;
    out.extend(value.as_ref().iter().map(|x| x.to_f64()));
    Ok(())
}

/// A function with a list argument: `args.len()` is not fixed, so `f` checks it and sets `bad`
/// (through `Reader::bad`) before it reads a list.
fn finish_list<T: Float, R: AsRef<[T]>>(args: &[f64], names: &[&str], out: &mut Vec<f64>, f: impl FnOnce(&mut Reader<'_, T>) -> Result<R, Error>) -> Result<(), Fault> {
    let mut reader = Reader { values: args, next: 0, bad: false, kind: PhantomData };
    let result = f(&mut reader);
    if reader.bad || reader.next != args.len() { return Err(Fault::BadCall("wrong argument count")); }
    let value = result.map_err(|e| Fault::Core(fault_of(&e, names)))?;
    out.extend(value.as_ref().iter().map(|x| x.to_f64()));
    Ok(())
}

/// The surface count `s` of `system_seidel` (first argument), or `None` when the count of values is wrong.
fn seidel_count(args: &[f64]) -> Option<usize> {
    let s = args.first().copied().filter(|s| *s >= 0.0 && *s <= 1e7 && s.fract().to_bits() << 1 == 0)?;
    let mut count = 0_usize;
    while f64::from(u32::try_from(count).ok()?) < s { count += 1; }
    (args.len() == 2 * count + count.saturating_sub(1) + 6).then_some(count)
}

/// Call the function with the number `function`. The core runs in `T`; each float argument is
/// rounded to `T`. A result struct gives its fields in field order. On error `out` is empty.
///
/// # Errors
/// `Fault::BadCall` for a wrong count, an unknown number or a list above 16777216 values;
/// `Fault::Core` for an error of the core function.
pub fn call<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    out.clear();
    let result = if args.len() > MAX_VALUES { Err(Fault::BadCall("too many values")) } else { dispatch::<T>(function, args, out) };
    if result.is_err() { out.clear(); }
    result
}

// One arm per function: number => [argument names] |reader| core call giving a result array.
macro_rules! arms {
    ($function:ident, $args:ident, $out:ident, $T:ident; $($n:literal => [$($name:literal),*] |$r:ident| $body:expr;)*) => {
        match $function {
            $($n => finish($n, $args, &[$($name),*], $out, |$r: &mut Reader<'_, $T>| $body),)*
            _ => Err(Fault::BadCall("unknown function number")),
        }
    };
}

fn dispatch<T: Float>(function: u32, args: &[f64], out: &mut Vec<f64>) -> Result<(), Fault> {
    match function {
        // elements as 4 values each: count a multiple of 4
        24 => return finish_list(args, &["elements"], out, |r: &mut Reader<'_, T>| {
            if args.len() % 4 != 0 { r.bad = true; return Ok(Vec::new()); }
            let elements: Vec<RayMatrix<T>> = (0..args.len() / 4).map(|_| r.matrix()).collect();
            matrix::system_matrix(&elements).map(|m| vec![m.a, m.b, m.c, m.d])
        }),
        // s, curvatures (s), indices (s + 1), gaps (s - 1), marginal (2), chief (2)
        45 => return finish_list(args, &["s", "curvatures", "indices", "gaps", "marginal", "chief"], out, |r: &mut Reader<'_, T>| {
            let (c, n, g) = if args.first().copied() == Some(-1.0) {
                r.next = 1;
                let counts = [r.unsigned(), r.unsigned(), r.unsigned()];
                let counts = counts.map(|n| usize::try_from(n).unwrap_or(MAX_VALUES));
                let [nc, nn, ng] = counts;
                if counts.iter().any(|n| *n > MAX_VALUES) || args.len() != 8 + nc + nn + ng {
                    r.bad = true; return Ok(Vec::new());
                }
                (r.list(nc), r.list(nn), r.list(ng))
            } else {
                let Some(s) = seidel_count(args) else { r.bad = true; return Ok(Vec::new()); };
                r.next = 1;
                (r.list(s), r.list(s + 1), r.list(s.saturating_sub(1)))
            };
            seidel::system_seidel(&c, &n, &g, r.ray(), r.ray()).map(|s| vec![s.spherical, s.coma, s.astigmatism, s.petzval, s.distortion])
        }),
        _ => {}
    }
    arms! { function, args, out, T;
        0 => ["distance"] |r| matrix::propagation(r.t()).map(|m| [m.a, m.b, m.c, m.d]);
        1 => ["focal_length"] |r| matrix::thin_lens(r.t()).map(|m| [m.a, m.b, m.c, m.d]);
        2 => ["curvature"] |r| matrix::curved_mirror(r.t()).map(|m| [m.a, m.b, m.c, m.d]);
        3 => ["curvature", "index_before", "index_after"] |r| matrix::curved_interface(r.t(), r.t(), r.t()).map(|m| [m.a, m.b, m.c, m.d]);
        4 => ["second_a", "second_b", "second_c", "second_d", "first_a", "first_b", "first_c", "first_d"] |r| matrix::compose(r.matrix(), r.matrix()).map(|m| [m.a, m.b, m.c, m.d]);
        5 => ["m_a", "m_b", "m_c", "m_d", "height", "slope"] |r| matrix::trace_ray(r.matrix(), r.ray()).map(|y| [y.height, y.slope]);
        6 => ["m_a", "m_b", "m_c", "m_d"] |r| matrix::determinant(r.matrix()).map(|v| [v]);
        18 => ["curvature_1", "curvature_2", "thickness", "lens_index", "medium_index"] |r| lens::thick_lens_matrix(r.t(), r.t(), r.t(), r.t(), r.t()).map(|m| [m.a, m.b, m.c, m.d]);
        19 => ["curvature_1", "curvature_2", "thickness", "lens_index", "medium_index"] |r| lens::thick_lens_focal_length(r.t(), r.t(), r.t(), r.t(), r.t()).map(|v| [v]);
        20 => ["focal_length", "object_distance"] |r| lens::thin_lens_image(r.t(), r.t()).map(|i| [i.distance, i.magnification]);
        22 => ["curvature", "index_before", "index_after", "marginal_height", "marginal_slope", "chief_height", "chief_slope"] |r| seidel::surface_seidel(r.t(), r.t(), r.t(), r.ray(), r.ray()).map(|s| [s.spherical, s.coma, s.astigmatism, s.petzval, s.distortion]);
        36 => ["index_d", "index_f", "index_c"] |r| lens::abbe_number(r.t(), r.t(), r.t()).map(|v| [v]);
        37 => ["index_short", "index_long", "index_f", "index_c"] |r| lens::partial_dispersion(r.t(), r.t(), r.t(), r.t()).map(|v| [v]);
        38 => ["focal_length", "abbe"] |r| lens::axial_colour(r.t(), r.t()).map(|v| [v]);
        39 => ["power", "abbe_1", "abbe_2"] |r| lens::achromat_powers(r.t(), r.t(), r.t()).map(|(a, b)| [a, b]);
        40 => ["focal_length", "partial_1", "abbe_1", "partial_2", "abbe_2"] |r| lens::secondary_spectrum(r.t(), r.t(), r.t(), r.t(), r.t()).map(|v| [v]);
        41 => ["length", "gradient"] |r| matrix::grin_medium(r.t(), r.t()).map(|m| [m.a, m.b, m.c, m.d]);
        42 => ["m_a", "m_b", "m_c", "m_d", "n"] |r| matrix::matrix_power(r.matrix(), r.unsigned()).map(|m| [m.a, m.b, m.c, m.d]);
        43 => ["curvature", "index_before", "index_after", "height", "slope"] |r| matrix::real_refract(r.t(), r.t(), r.t(), r.ray()).map(|y| [y.height, y.slope]);
        44 => ["distance", "height", "slope"] |r| matrix::real_transfer(r.t(), r.ray()).map(|y| [y.height, y.slope]);
        46 => ["spherical", "coma", "astigmatism", "petzval", "distortion", "e"] |r| seidel::stop_shift_seidel(r.sums(), r.t()).map(|s| [s.spherical, s.coma, s.astigmatism, s.petzval, s.distortion]);
        47 => ["power", "lens_index", "shape", "position", "height", "lagrange"] |r| seidel::thin_lens_seidel(r.t(), r.t(), r.t(), r.t(), r.t(), r.t()).map(|s| [s.spherical, s.coma, s.astigmatism, s.petzval, s.distortion]);
        48 => ["lens_index", "position"] |r| seidel::best_form_shape(r.t(), r.t()).map(|v| [v]);
<<<<<<< HEAD
        49 => ["l", "m", "x", "y", "z", "waist_radius", "wavelength", "index"] |r| modes::hermite_gauss_amplitude(r.unsigned(), r.unsigned(), r.t(), r.t(), r.t(), r.t(), r.t(), r.t()).map(|(re, im)| [re, im]);
        50 => ["l", "m", "x", "y", "z", "waist_radius", "wavelength", "index"] |r| modes::hermite_gauss_intensity(r.unsigned(), r.unsigned(), r.t(), r.t(), r.t(), r.t(), r.t(), r.t()).map(|v| [v]);
        51 => ["p", "l", "r", "phi", "z", "waist_radius", "wavelength", "index"] |r| modes::laguerre_gauss_amplitude(r.unsigned(), r.signed(), r.t(), r.t(), r.t(), r.t(), r.t(), r.t()).map(|(re, im)| [re, im]);
        52 => ["p", "l", "r", "phi", "z", "waist_radius", "wavelength", "index"] |r| modes::laguerre_gauss_intensity(r.unsigned(), r.signed(), r.t(), r.t(), r.t(), r.t(), r.t(), r.t()).map(|v| [v]);
        53 => ["x", "y", "z", "waist_x", "waist_y", "z0_x", "z0_y", "wavelength", "index"] |r| modes::elliptical_gauss_amplitude(r.t(), r.t(), r.t(), r.t(), r.t(), r.t(), r.t(), r.t(), r.t()).map(|(re, im)| [re, im]);
=======
        49 => ["l", "m", "x", "y", "z", "waist_radius", "wavelength", "index"] |r| modes::hermite_gauss_amplitude(r.unsigned(), r.unsigned(), r.t(), r.t(), r.t(), r.t(), r.t(), r.t()).map(|c| [c.0, c.1]);
        50 => ["l", "m", "x", "y", "z", "waist_radius", "wavelength", "index"] |r| modes::hermite_gauss_intensity(r.unsigned(), r.unsigned(), r.t(), r.t(), r.t(), r.t(), r.t(), r.t()).map(|v| [v]);
        51 => ["p", "l", "r", "phi", "z", "waist_radius", "wavelength", "index"] |r| modes::laguerre_gauss_amplitude(r.unsigned(), r.signed(), r.t(), r.t(), r.t(), r.t(), r.t(), r.t()).map(|c| [c.0, c.1]);
        52 => ["p", "l", "r", "phi", "z", "waist_radius", "wavelength", "index"] |r| modes::laguerre_gauss_intensity(r.unsigned(), r.signed(), r.t(), r.t(), r.t(), r.t(), r.t(), r.t()).map(|v| [v]);
        53 => ["x", "y", "z", "waist_x", "waist_y", "z0_x", "z0_y", "wavelength", "index"] |r| modes::elliptical_gauss_amplitude(r.t(), r.t(), r.t(), r.t(), r.t(), r.t(), r.t(), r.t(), r.t()).map(|c| [c.0, c.1]);
>>>>>>> c65baffb694e322a7e9d6bed750dd267b46d8b97
        7 => ["waist_radius", "wavelength", "index"] |r| gaussian::rayleigh_range(r.t(), r.t(), r.t()).map(|v| [v]);
        8 => ["waist_radius", "rayleigh_range", "z"] |r| gaussian::beam_radius(r.t(), r.t(), r.t()).map(|v| [v]);
        9 => ["rayleigh_range", "z"] |r| gaussian::wavefront_curvature(r.t(), r.t()).map(|v| [v]);
        10 => ["rayleigh_range", "z"] |r| gaussian::gouy_phase(r.t(), r.t()).map(|v| [v]);
        11 => ["waist_radius", "wavelength", "index"] |r| gaussian::divergence_half_angle(r.t(), r.t(), r.t()).map(|v| [v]);
        12 => ["beam_radius", "curvature", "wavelength", "index"] |r| gaussian::waist_from_beam(r.t(), r.t(), r.t(), r.t()).map(|w| [w.radius, w.position]);
        13 => ["m_a", "m_b", "m_c", "m_d", "q_re", "q_im"] |r| beam::transform_q(r.matrix(), r.complex()).map(|q| [q.re, q.im]);
        14 => ["m_a", "m_b", "m_c", "m_d", "waist_radius", "waist_position", "wavelength", "index_in", "index_out"] |r| beam::waist_after_system(r.matrix(), r.waist(), r.t(), r.t(), r.t()).map(|w| [w.radius, w.position]);
        15 => ["length", "curvature"] |r| cavity::g_parameter(r.t(), r.t()).map(|v| [v]);
        16 => ["length", "curvature_1", "curvature_2", "wavelength"] |r| cavity::cavity_waist(r.t(), r.t(), r.t(), r.t()).map(|w| [w.radius, w.position]);
        17 => ["length", "curvature_1", "curvature_2"] |r| cavity::gouy_phase_one_pass(r.t(), r.t(), r.t()).map(|v| [v]);
        21 => ["m_a", "m_b", "m_c", "m_d", "index_in", "index_out"] |r| cardinal::cardinal_points(r.matrix(), r.t(), r.t()).map(|p| [p.power, p.front_focal_point, p.back_focal_point, p.front_principal_point, p.back_principal_point, p.front_nodal_point, p.back_nodal_point]);
        23 => ["length", "curvature_1", "curvature_2", "wavelength"] |r| cavity::mirror_spot_radii(r.t(), r.t(), r.t(), r.t()).map(|(a, b)| [a, b]);
        25 => ["q1_re", "q1_im", "q2_re", "q2_im"] |r| beam::mode_overlap(r.complex(), r.complex()).map(|v| [v]);
        26 => ["waist_in", "waist_out", "focal_length", "wavelength", "index"] |r| beam::mode_matching_distances(r.t(), r.t(), r.t(), r.t(), r.t()).map(|(a, b)| [a, b]);
        27 => ["m_a", "m_b", "m_c", "m_d", "object_distance"] |r| cardinal::system_image(r.matrix(), r.t()).map(|i| [i.distance, i.magnification]);
        28 => ["power", "front_principal_point", "back_principal_point", "index_in", "index_out"] |r| cardinal::matrix_from_cardinal(r.t(), r.t(), r.t(), r.t(), r.t()).map(|m| [m.a, m.b, m.c, m.d]);
        29 => ["m_a", "m_b", "m_c", "m_d"] |r| cavity::round_trip_stability(r.matrix()).map(|v| [v]);
        30 => ["m_a", "m_b", "m_c", "m_d"] |r| cavity::round_trip_q(r.matrix()).map(|q| [q.re, q.im]);
        31 => ["m_a", "m_b", "m_c", "m_d"] |r| cavity::round_trip_gouy(r.matrix()).map(|v| [v]);
        32 => ["waist_radius", "wavelength", "index", "m2"] |r| gaussian::rayleigh_range_m2(r.t(), r.t(), r.t(), r.t()).map(|v| [v]);
        33 => ["waist_radius", "wavelength", "index", "m2"] |r| gaussian::divergence_half_angle_m2(r.t(), r.t(), r.t(), r.t()).map(|v| [v]);
        34 => ["rayleigh_range", "z", "m", "n"] |r| gaussian::gouy_phase_hermite_gauss(r.t(), r.t(), r.unsigned(), r.unsigned()).map(|v| [v]);
        35 => ["rayleigh_range", "z", "p", "l"] |r| gaussian::gouy_phase_laguerre_gauss(r.t(), r.t(), r.unsigned(), r.signed()).map(|v| [v]);
    }
}

/// Measured-input calls (the file `measured.rs` is included as this module).
mod measured { include!("measured.rs"); }

struct State { args: Vec<f64>, stds: Vec<f64>, notes: Vec<u8>, result: Vec<f64>, detail: RmParaxialErrorDetail }

const fn zero_detail() -> RmParaxialErrorDetail {
    // SAFETY: the struct holds only integers, floats and arrays of them; all-zero bytes are valid.
    unsafe { core::mem::zeroed() }
}

std::thread_local! {
    static STATE: RefCell<State> = const { RefCell::new(State { args: Vec::new(), stds: Vec::new(), notes: Vec::new(), result: Vec::new(), detail: zero_detail() }) };
}

fn run_u<T: Float>(function: u32) -> i32 {
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        let State { args, stds, notes, result, detail } = &mut *state;
        *detail = zero_detail();
        match measured::call_u::<T>(function, args, stds, result, notes) {
            Ok(()) => {}
            Err(Fault::BadCall(_)) => detail.code = RM_PARAXIAL_WASM_BAD_CALL,
            Err(Fault::Core(fault)) => *detail = fault.detail(),
        }
        detail.code
    })
}

fn address<P>(pointer: *const P) -> u32 { u32::try_from(pointer.addr() & 0xFFFF_FFFF).unwrap_or(0) }

fn run<T: Float>(function: u32) -> i32 {
    STATE.with(|cell| {
        let mut state = cell.borrow_mut();
        let State { args, result, detail, .. } = &mut *state;
        *detail = zero_detail();
        match call::<T>(function, args, result) {
            Ok(()) => {}
            Err(Fault::BadCall(_)) => detail.code = RM_PARAXIAL_WASM_BAD_CALL,
            Err(Fault::Core(fault)) => *detail = fault.detail(),
        }
        detail.code
    })
}

fn status_name(status: i32) -> &'static CStr {
    match (status, status & 255) {
        (RM_PARAXIAL_WASM_BAD_CALL, _) => c"bad_call",
        (_, 0) => c"ok",
        (_, 1) => c"invalid_input",
        (_, 2) => c"no_value",
        (_, 3) => c"null_pointer",
        (_, 4) => c"panic",
        _ => c"unknown_error",
    }
}

// The exports: a documented `extern "C"` function each, with no import.
macro_rules! exports {
    ($($doc:literal $name:ident($($p:ident: $pt:ty),*) -> $r:ty $body:block)*) => {
        $(#[doc = $doc] #[unsafe(no_mangle)] pub extern "C" fn $name($($p: $pt),*) -> $r $body)*
    };
}

exports! {
    "Set the argument list to `count` zero values and give its address; 0 when `count` is too large."
    rm_paraxial_wasm_args(count: u32) -> u32 {
        let Some(count) = usize::try_from(count).ok().filter(|c| *c <= MAX_VALUES) else { return 0 };
        STATE.with(|cell| { let mut state = cell.borrow_mut(); state.args.clear(); state.args.resize(count, 0.0); address(state.args.as_ptr()) })
    }
    "Call function `function` in f64. Give 0, the C code of a core error, or 100."
    rm_paraxial_wasm_call(function: u32) -> i32 { run::<f64>(function) }
    "Call function `function` with each float argument rounded to f32."
    rm_paraxial_wasm_call_f32(function: u32) -> i32 { run::<f32>(function) }
    "Set the standard deviation list to `count` zero values and give its address; 0 when `count` is too large."
    rm_paraxial_wasm_stds(count: u32) -> u32 {
        let Some(count) = usize::try_from(count).ok().filter(|c| *c <= MAX_VALUES) else { return 0 };
        STATE.with(|cell| { let mut state = cell.borrow_mut(); state.stds.clear(); state.stds.resize(count, 0.0); address(state.stds.as_ptr()) })
    }
    "Call function `function` with measured inputs in f64: values from the argument list, deviations from the standard deviation list."
    rm_paraxial_wasm_call_u(function: u32) -> i32 { run_u::<f64>(function) }
    "Call function `function` with measured inputs, each float argument rounded to f32."
    rm_paraxial_wasm_call_u_f32(function: u32) -> i32 { run_u::<f32>(function) }
    "Address of the note text of the last measured call: one line for each output."
    rm_paraxial_wasm_notes_ptr() -> u32 { STATE.with(|cell| address(cell.borrow().notes.as_ptr())) }
    "Number of bytes in the note text of the last measured call."
    rm_paraxial_wasm_notes_len() -> u32 { STATE.with(|cell| u32::try_from(cell.borrow().notes.len()).unwrap_or(0)) }
    "Address of the result list of the last call."
    rm_paraxial_wasm_result_ptr() -> u32 { STATE.with(|cell| address(cell.borrow().result.as_ptr())) }
    "Number of values in the result list of the last call."
    rm_paraxial_wasm_result_len() -> u32 { STATE.with(|cell| u32::try_from(cell.borrow().result.len()).unwrap_or(0)) }
    "Address of the detail struct of the last call (the layout of `RmParaxialErrorDetail`)."
    rm_paraxial_wasm_error_ptr() -> u32 { STATE.with(|cell| address(&raw const cell.borrow().detail)) }
    "Number of functions."
    rm_paraxial_wasm_function_count() -> u32 { u32::try_from(FUNCTION_NAMES.len()).unwrap_or(0) }
    "Address of the NUL-terminated name of function `function`; 0 for an unknown number."
    rm_paraxial_wasm_function_name(function: u32) -> u32 {
        usize::try_from(function).ok().and_then(|k| FUNCTION_NAMES.get(k)).map_or(0, |name| address(name.as_ptr()))
    }
    "Address of the NUL-terminated name of a status code (`bad_call` for 100)."
    rm_paraxial_wasm_status_name(status: i32) -> u32 { address(status_name(status).as_ptr()) }
    "Address of the NUL-terminated version text."
    rm_paraxial_wasm_version() -> u32 { address(concat!(env!("CARGO_PKG_VERSION"), "\0").as_ptr()) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn explicit_seidel_lengths_preserve_legacy_and_core_errors() {
        fn check<T: Float>(legacy: &[f64], explicit: &[f64]) {
            let (mut a, mut b) = (Vec::new(), Vec::new());
            assert!(call::<T>(45, legacy, &mut a).is_ok());
            assert!(call::<T>(45, explicit, &mut b).is_ok());
            assert_eq!(a.iter().map(|x| x.to_bits()).collect::<Vec<_>>(), b.iter().map(|x| x.to_bits()).collect::<Vec<_>>());
            let malformed = [-1.0, 1.0, 0.0, 0.0, 0.1, 1.0, 0.0, 0.0, 0.5];
            let Err(Fault::Core(fault)) = call::<T>(45, &malformed, &mut b) else { panic!("expected core list error"); };
            assert_eq!(fault.detail().code & 255, 1);
            assert_eq!(b.len(), 0);
            for header in [[-1.0, 1.5, 0.0, 0.0], [-1.0, 1e30, 0.0, 0.0], [-1.0, 0.0, 0.0, 0.0]] {
                assert!(matches!(call::<T>(45, &header, &mut b), Err(Fault::BadCall(_))));
            }
        }
        let legacy = [1.0, 0.1, 1.0, 1.5, 1.0, 0.0, 0.0, 0.5];
        let explicit = [-1.0, 1.0, 2.0, 0.0, 0.1, 1.0, 1.5, 1.0, 0.0, 0.0, 0.5];
        check::<f64>(&legacy, &explicit);
        check::<f32>(&legacy, &explicit);
    }

    /// The call `function` with `args` gives the bits of the direct core call.
    fn case<T: Float, R: AsRef<[T]>, const N: usize>(function: u32, args: [f64; N], direct: impl FnOnce([T; N]) -> Result<R, Error>) {
        let expected = direct(args.map(T::from_f64));
        let mut out = Vec::new();
        assert!(call::<T>(function, &args, &mut out).is_ok(), "function {function}");
        let want: Vec<u64> = expected.iter().flat_map(AsRef::as_ref).map(|x| x.to_f64().to_bits()).collect();
        assert!(!want.is_empty(), "function {function}: the direct call must be valid");
        assert_eq!(out.iter().map(|x| x.to_bits()).collect::<Vec<_>>(), want, "function {function}");
    }

    // One line per function: number, arguments, closure with the direct core call.
    macro_rules! cases {
        ($T:ident; $($n:literal $args:tt |$($v:ident),*| $e:expr;)*) => { $(case::<$T, _, _>($n, $args, |[$($v),*]| $e);)* };
    }

    fn mx<T>(a: T, b: T, c: T, d: T) -> RayMatrix<T> { RayMatrix { a, b, c, d } }

    fn all<T: Float>() {
        cases! { T;
            7 [1e-3, 5e-7, 1.0] |a, b, c| gaussian::rayleigh_range(a, b, c).map(|v| [v]);
            8 [1e-3, 2e-3, 1e-3] |a, b, c| gaussian::beam_radius(a, b, c).map(|v| [v]);
            9 [2.0, 1.0] |a, b| gaussian::wavefront_curvature(a, b).map(|v| [v]);
            10 [2.0, 1.0] |a, b| gaussian::gouy_phase(a, b).map(|v| [v]);
            11 [1e-3, 5e-7, 1.0] |a, b, c| gaussian::divergence_half_angle(a, b, c).map(|v| [v]);
            12 [1e-3, 0.5, 5e-7, 1.0] |a, b, c, d| gaussian::waist_from_beam(a, b, c, d).map(|w| [w.radius, w.position]);
            13 [1.0, 0.5, 0.0, 1.0, 0.1, 0.2] |a, b, c, d, e, f| beam::transform_q(mx(a, b, c, d), Complex { re: e, im: f }).map(|q| [q.re, q.im]);
            14 [1.0, 0.5, 0.0, 1.0, 1e-3, 0.0, 5e-7, 1.0, 1.0] |a, b, c, d, e, f, g, h, i| beam::waist_after_system(mx(a, b, c, d), Waist { radius: e, position: f }, g, h, i).map(|w| [w.radius, w.position]);
            15 [0.1, 2.0] |a, b| cavity::g_parameter(a, b).map(|v| [v]);
            16 [0.1, 5.0, 5.0, 5e-7] |a, b, c, d| cavity::cavity_waist(a, b, c, d).map(|w| [w.radius, w.position]);
            17 [0.1, 5.0, 5.0] |a, b, c| cavity::gouy_phase_one_pass(a, b, c).map(|v| [v]);
            21 [1.0, 0.1, -5.0, 0.5, 1.0, 1.0] |a, b, c, d, e, f| cardinal::cardinal_points(mx(a, b, c, d), e, f).map(|p| [p.power, p.front_focal_point, p.back_focal_point, p.front_principal_point, p.back_principal_point, p.front_nodal_point, p.back_nodal_point]);
            23 [0.1, 5.0, 5.0, 5e-7] |a, b, c, d| cavity::mirror_spot_radii(a, b, c, d).map(|(x, y)| [x, y]);
            25 [0.0, 0.5, 0.1, 0.6] |a, b, c, d| beam::mode_overlap(Complex { re: a, im: b }, Complex { re: c, im: d }).map(|v| [v]);
            26 [1e-3, 2e-3, 20.0, 5e-7, 1.0] |a, b, c, d, e| beam::mode_matching_distances(a, b, c, d, e).map(|(x, y)| [x, y]);
            27 [1.0, 0.1, -5.0, 0.5, 0.5] |a, b, c, d, e| cardinal::system_image(mx(a, b, c, d), e).map(|i| [i.distance, i.magnification]);
            28 [5.0, 0.01, 0.02, 1.0, 1.0] |a, b, c, d, e| cardinal::matrix_from_cardinal(a, b, c, d, e).map(|x| [x.a, x.b, x.c, x.d]);
            29 [0.5, 1.0, -0.75, 0.5] |a, b, c, d| cavity::round_trip_stability(mx(a, b, c, d)).map(|v| [v]);
            30 [0.5, 1.0, -0.75, 0.5] |a, b, c, d| cavity::round_trip_q(mx(a, b, c, d)).map(|q| [q.re, q.im]);
            31 [0.5, 1.0, -0.75, 0.5] |a, b, c, d| cavity::round_trip_gouy(mx(a, b, c, d)).map(|v| [v]);
            32 [1e-3, 5e-7, 1.0, 1.3] |a, b, c, d| gaussian::rayleigh_range_m2(a, b, c, d).map(|v| [v]);
            33 [1e-3, 5e-7, 1.0, 1.3] |a, b, c, d| gaussian::divergence_half_angle_m2(a, b, c, d).map(|v| [v]);
            34 [2.0, 1.0, 2.0, 3.0] |a, b, _m, _n| gaussian::gouy_phase_hermite_gauss(a, b, 2, 3).map(|v| [v]);
            35 [2.0, 1.0, 1.0, -2.0] |a, b, _p, _l| gaussian::gouy_phase_laguerre_gauss(a, b, 1, -2).map(|v| [v]);
            0 [0.25] |a| matrix::propagation(a).map(|m| [m.a, m.b, m.c, m.d]);
            1 [0.5] |a| matrix::thin_lens(a).map(|m| [m.a, m.b, m.c, m.d]);
            2 [0.5] |a| matrix::curved_mirror(a).map(|m| [m.a, m.b, m.c, m.d]);
            3 [0.1, 1.0, 1.5] |a, b, c| matrix::curved_interface(a, b, c).map(|m| [m.a, m.b, m.c, m.d]);
            4 [1.0, 0.5, 0.0, 1.0, 1.0, 0.0, -0.5, 1.0] |a, b, c, d, e, f, g, h| matrix::compose(mx(a, b, c, d), mx(e, f, g, h)).map(|m| [m.a, m.b, m.c, m.d]);
            5 [1.0, 0.5, 0.0, 1.0, 0.1, 0.2] |a, b, c, d, e, f| matrix::trace_ray(mx(a, b, c, d), Ray { height: e, slope: f }).map(|y| [y.height, y.slope]);
            6 [1.0, 0.5, -0.5, 1.25] |a, b, c, d| matrix::determinant(mx(a, b, c, d)).map(|v| [v]);
            18 [0.1, -0.1, 0.01, 1.5, 1.0] |a, b, c, d, e| lens::thick_lens_matrix(a, b, c, d, e).map(|m| [m.a, m.b, m.c, m.d]);
            19 [0.1, -0.1, 0.01, 1.5, 1.0] |a, b, c, d, e| lens::thick_lens_focal_length(a, b, c, d, e).map(|v| [v]);
            20 [0.1, 0.3] |a, b| lens::thin_lens_image(a, b).map(|i| [i.distance, i.magnification]);
            22 [0.1, 1.0, 1.5, 1.0, 0.0, 0.0, 0.5] |a, b, c, d, e, f, g| seidel::surface_seidel(a, b, c, Ray { height: d, slope: e }, Ray { height: f, slope: g }).map(|s| [s.spherical, s.coma, s.astigmatism, s.petzval, s.distortion]);
            24 [1.0, 0.5, 0.0, 1.0, 1.0, 0.0, -0.5, 1.0] |a, b, c, d, e, f, g, h| matrix::system_matrix(&[mx(a, b, c, d), mx(e, f, g, h)]).map(|m| [m.a, m.b, m.c, m.d]);
            36 [1.5, 1.6, 1.4] |a, b, c| lens::abbe_number(a, b, c).map(|v| [v]);
            37 [1.7, 1.4, 1.6, 1.5] |a, b, c, d| lens::partial_dispersion(a, b, c, d).map(|v| [v]);
            38 [0.1, 60.0] |a, b| lens::axial_colour(a, b).map(|v| [v]);
            39 [2.0, 60.0, 30.0] |a, b, c| lens::achromat_powers(a, b, c).map(|(x, y)| [x, y]);
            40 [0.1, 0.5, 60.0, 0.25, 30.0] |a, b, c, d, e| lens::secondary_spectrum(a, b, c, d, e).map(|v| [v]);
            41 [0.5, 2.0] |a, b| matrix::grin_medium(a, b).map(|m| [m.a, m.b, m.c, m.d]);
            42 [1.0, 0.5, -0.5, 1.25, 3.0] |a, b, c, d, _n| matrix::matrix_power(mx(a, b, c, d), 3).map(|m| [m.a, m.b, m.c, m.d]);
            43 [0.1, 1.0, 1.5, 0.5, 0.1] |a, b, c, d, e| matrix::real_refract(a, b, c, Ray { height: d, slope: e }).map(|y| [y.height, y.slope]);
            44 [0.5, 0.5, 0.1] |a, b, c| matrix::real_transfer(a, Ray { height: b, slope: c }).map(|y| [y.height, y.slope]);
            45 [2.0, 0.1, -0.1, 1.0, 1.5, 1.0, 0.2, 1.0, 0.0, 0.0, 0.5] |_s, a, b, c, d, e, f, g, h, i, j| seidel::system_seidel(&[a, b], &[c, d, e], &[f], Ray { height: g, slope: h }, Ray { height: i, slope: j }).map(|x| [x.spherical, x.coma, x.astigmatism, x.petzval, x.distortion]);
            46 [1.0, 0.5, 0.25, 0.125, 0.0625, 2.0] |a, b, c, d, e, f| seidel::stop_shift_seidel(SeidelSums { spherical: a, coma: b, astigmatism: c, petzval: d, distortion: e }, f).map(|x| [x.spherical, x.coma, x.astigmatism, x.petzval, x.distortion]);
            47 [2.0, 1.5, 0.5, 0.0, 1.0, 0.1] |a, b, c, d, e, f| seidel::thin_lens_seidel(a, b, c, d, e, f).map(|x| [x.spherical, x.coma, x.astigmatism, x.petzval, x.distortion]);
            48 [1.5, 0.0] |a, b| seidel::best_form_shape(a, b).map(|v| [v]);
<<<<<<< HEAD
            49 [1.0, 0.0, 5e-4, 1e-4, 0.2, 1e-3, 1e-6, 1.0] |_l, _m, a, b, c, d, e, f| modes::hermite_gauss_amplitude(1, 0, a, b, c, d, e, f).map(|(re, im)| [re, im]);
            50 [1.0, 0.0, 5e-4, 1e-4, 0.2, 1e-3, 1e-6, 1.0] |_l, _m, a, b, c, d, e, f| modes::hermite_gauss_intensity(1, 0, a, b, c, d, e, f).map(|v| [v]);
            51 [1.0, -2.0, 5e-4, 0.3, 0.2, 1e-3, 1e-6, 1.0] |_p, _l, a, b, c, d, e, f| modes::laguerre_gauss_amplitude(1, -2, a, b, c, d, e, f).map(|(re, im)| [re, im]);
            52 [1.0, -2.0, 5e-4, 0.3, 0.2, 1e-3, 1e-6, 1.0] |_p, _l, a, b, c, d, e, f| modes::laguerre_gauss_intensity(1, -2, a, b, c, d, e, f).map(|v| [v]);
            53 [5e-4, 0.0, 0.2, 1e-3, 2e-3, 0.0, 0.0, 1e-6, 1.0] |a, b, c, d, e, f, g, h, i| modes::elliptical_gauss_amplitude(a, b, c, d, e, f, g, h, i).map(|(re, im)| [re, im]);
=======
            49 [1.0, 2.0, 1e-4, -2e-4, 0.5, 1e-3, 5e-7, 1.0] |_l, _m, x, y, z, w, k, n| modes::hermite_gauss_amplitude(1, 2, x, y, z, w, k, n).map(|c| [c.0, c.1]);
            50 [1.0, 2.0, 1e-4, -2e-4, 0.5, 1e-3, 5e-7, 1.0] |_l, _m, x, y, z, w, k, n| modes::hermite_gauss_intensity(1, 2, x, y, z, w, k, n).map(|v| [v]);
            51 [1.0, -2.0, 1e-4, 0.3, 0.5, 1e-3, 5e-7, 1.0] |_p, _l, r, f, z, w, k, n| modes::laguerre_gauss_amplitude(1, -2, r, f, z, w, k, n).map(|c| [c.0, c.1]);
            52 [1.0, -2.0, 1e-4, 0.3, 0.5, 1e-3, 5e-7, 1.0] |_p, _l, r, f, z, w, k, n| modes::laguerre_gauss_intensity(1, -2, r, f, z, w, k, n).map(|v| [v]);
            53 [1e-4, -2e-4, 0.5, 1e-3, 2e-3, 0.1, -0.1, 5e-7, 1.0] |x, y, z, a, b, c, d, k, n| modes::elliptical_gauss_amplitude(x, y, z, a, b, c, d, k, n).map(|c| [c.0, c.1]);
>>>>>>> c65baffb694e322a7e9d6bed750dd267b46d8b97
        }
    }

    fn set_args(values: &[f64]) {
        assert!(rm_paraxial_wasm_args(u32::try_from(values.len()).unwrap_or(0)) != 0 || values.is_empty());
        STATE.with(|cell| cell.borrow_mut().args.copy_from_slice(values));
    }

    #[test]
    fn measured_call_gives_the_core_propagate_bits_and_rejects_bad_calls() {
        let (mut out, mut notes) = (Vec::new(), Vec::new());
        let (x, s) = ([1e-3, 5e-7, 1.0], [1e-5, 1e-8, 0.0]);
        assert!(measured::call_u::<f64>(7, &x, &s, &mut out, &mut notes).is_ok());
        let direct = gaussian::rayleigh_range_propagate(x, s, None).unwrap();
        let want = [direct.output.value, direct.output.std_dev, direct.gradient[0], direct.gradient[1], direct.gradient[2]];
        assert_eq!(out.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), want.iter().map(|v| v.to_bits()).collect::<Vec<_>>());
        assert_eq!(notes, b"\n");
        for (function, args, stds) in [(7_u32, vec![1.0], vec![0.0]), (24, vec![1.0; 4], vec![0.0; 4]), (45, vec![1.0; 3], vec![0.0; 3]), (7, vec![1.0; 3], vec![0.0; 2]), (42, vec![1.0, 0.0, 0.0, 1.0, -1.0], vec![0.0; 5])] {
            assert!(matches!(measured::call_u::<f64>(function, &args, &stds, &mut out, &mut notes), Err(Fault::BadCall(_))), "function {function}");
            assert_eq!(out.len(), 0);
        }
        let Err(Fault::Core(fault)) = measured::call_u::<f64>(7, &x, &[0.0, -1.0, 0.0], &mut out, &mut notes) else { panic!("expected core fault") };
        assert_eq!(fault.detail().code & 255, 1);
    }

    #[test]
    fn each_function_gives_the_core_bits() { all::<f64>(); all::<f32>(); }

    #[test]
    fn core_errors_give_the_c_code_and_field() {
        // beam, cardinal, cavity, gaussian: (function, arguments, code, field)
        let cases: [(u32, &[f64], i32, &[u8]); 9] = [
            (1, &[0.0], 257, b"focal_length"),
            (36, &[0.0, 1.6, 1.4], 257, b"index_d"),
            (48, &[0.5, 0.0], 257, b"lens_index"),
            (26, &[0.0, 2e-3, 20.0, 5e-7, 1.0], 257, b"waist_in"),
            (28, &[5.0, 0.01, 0.02, 0.0, 1.0], 1025, b"index_in"),
            (15, &[-1.0, 2.0], 257, b"length"),
            (7, &[0.0, 5e-7, 1.0], 257, b"waist_radius"),
            (49, &[10001.0, 0.0, 0.0, 0.0, 0.0, 1e-3, 1e-6, 1.0], 257, b"l"),
            (51, &[0.0, 0.0, -1.0, 0.0, 0.0, 1e-3, 1e-6, 1.0], 769, b"r"),
        ];
        for (function, args, code, name) in cases {
            set_args(args);
            assert_eq!(rm_paraxial_wasm_call(function), code, "function {function}");
            assert_eq!(rm_paraxial_wasm_result_len(), 0);
            let field = STATE.with(|cell| cell.borrow().detail.field);
            let bytes: Vec<u8> = field.iter().map(|c| c.to_ne_bytes()[0]).take_while(|b| *b != 0).collect();
            assert_eq!(bytes, name);
        }
    }

    #[test]
    fn a_wrong_call_gives_100_and_no_result() {
<<<<<<< HEAD
        for (function, args) in [(7_u32, vec![1.0]), (999, vec![1.0, 2.0, 3.0]), (54, vec![]), (49, vec![1.0]), (36, vec![]), (0, vec![1.0, 2.0]), (24, vec![1.0; 5]), (45, vec![2.0, 1.0]), (42, vec![1.0, 0.0, 0.0, 1.0, -1.0]), (34, vec![1.0, 1.0, -1.0, 0.0]), (49, vec![-1.0, 0.0, 0.0, 0.0, 0.0, 1e-3, 1e-6, 1.0])] {
=======
        for (function, args) in [(7_u32, vec![1.0]), (999, vec![1.0, 2.0, 3.0]), (54, vec![]), (36, vec![]), (0, vec![1.0, 2.0]), (24, vec![1.0; 5]), (45, vec![2.0, 1.0]), (42, vec![1.0, 0.0, 0.0, 1.0, -1.0]), (34, vec![1.0, 1.0, -1.0, 0.0])] {
>>>>>>> c65baffb694e322a7e9d6bed750dd267b46d8b97
            set_args(&args);
            assert_eq!(rm_paraxial_wasm_call(function), RM_PARAXIAL_WASM_BAD_CALL);
            assert_eq!(rm_paraxial_wasm_call_f32(function), RM_PARAXIAL_WASM_BAD_CALL);
            assert_eq!(rm_paraxial_wasm_result_len(), 0);
        }
    }

    #[test]
    fn the_name_table_has_the_c_export_lines() {
        let source = include_str!("../../capi/src/lib.rs");
        let names: Vec<&str> = source.lines().filter_map(|l| l.strip_prefix("export!(\"")).filter_map(|r| r.split("\", ").nth(1)).filter_map(|r| r.split(", ").nth(2)).filter_map(|p| p.split("::").nth(1)).collect();
        // The first 23 lines give the numbers 0 to 22; later lines add functions after them.
        assert_eq!(names.len(), 49);
        for (k, name) in names.iter().take(23).enumerate() {
            assert_eq!(FUNCTION_NAMES.get(k).map(|n| n.to_bytes()), Some(name.as_bytes()), "export line {k}");
        }
        assert_eq!(rm_paraxial_wasm_function_count(), 54);
    }
}
}
pub use imp::*;
