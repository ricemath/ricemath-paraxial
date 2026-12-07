//! Replay both value fixtures through the exported C API and the Rust core.
use core::ptr;
use ricemath_paraxial::{Error, Float};
use ricemath_paraxial_capi::*;

trait Number: Float {
    fn marker() -> Self;
    fn bits(self) -> u64;
}
impl Number for f64 {
    fn marker() -> Self {
        Self::from_bits(0x7ff4_dead_beef_0001)
    }
    fn bits(self) -> u64 {
        self.to_bits()
    }
}
impl Number for f32 {
    fn marker() -> Self {
        Self::from_bits(0x7fa0_beef)
    }
    fn bits(self) -> u64 {
        u64::from(self.to_bits())
    }
}
trait Output: Copy {
    fn marker() -> Self;
    fn fields(self) -> Vec<(&'static str, u64)>;
}
impl<T: Number> Output for T {
    fn marker() -> Self {
        T::marker()
    }
    fn fields(self) -> Vec<(&'static str, u64)> {
        vec![("-", self.bits())]
    }
}
macro_rules! output {
    ($kind:ident, $($field:ident),+) => {
        impl<T: Number> Output for $kind<T> {
            fn marker() -> Self { Self { $($field: T::marker()),+ } }
            fn fields(self) -> Vec<(&'static str, u64)> {
                vec![$((stringify!($field), self.$field.bits())),+]
            }
        }
    };
}
output!(RmParaxialRayMatrix, a, b, c, d);
output!(RmParaxialRay, height, slope);
output!(RmParaxialComplex, re, im);
output!(RmParaxialWaist, radius, position);
output!(RmParaxialImage, distance, magnification);
output!(
    RmParaxialCardinalPoints,
    power,
    front_focal_point,
    back_focal_point,
    front_principal_point,
    back_principal_point,
    front_nodal_point,
    back_nodal_point
);
output!(
    RmParaxialSeidelSums,
    spherical,
    coma,
    astigmatism,
    petzval,
    distortion
);
impl<T: Number> Output for (T, T) {
    fn marker() -> Self {
        (T::marker(), T::marker())
    }
    fn fields(self) -> Vec<(&'static str, u64)> {
        vec![("mirror_1", self.0.bits()), ("mirror_2", self.1.bits())]
    }
}
fn detail(value: u8) -> RmParaxialErrorDetail {
    RmParaxialErrorDetail {
        code: i32::from(value),
        set: u32::from(value),
        expected: u64::from(value),
        found: u64::from(value),
        index: u64::from(value),
        expected_value: f64::from(value),
        found_value: f64::from(value),
        field: [core::ffi::c_char::from_ne_bytes([value]); 32],
        reason: [core::ffi::c_char::from_ne_bytes([value]); 128],
    }
}
fn same_detail(a: RmParaxialErrorDetail, b: RmParaxialErrorDetail) -> bool {
    a.code == b.code
        && a.set == b.set
        && a.expected == b.expected
        && a.found == b.found
        && a.index == b.index
        && a.expected_value.to_bits() == b.expected_value.to_bits()
        && a.found_value.to_bits() == b.found_value.to_bits()
        && a.field == b.field
        && a.reason == b.reason
}
fn check<O: Output>(
    expected: Result<O, Error>,
    names: &[&str],
    variant: &str,
    error: &str,
    call: impl Fn(&mut O, *mut RmParaxialErrorDetail) -> i32,
) -> bool {
    let mut out = O::marker();
    let mut actual_detail = detail(85);
    let code = call(&mut out, &raw mut actual_detail);
    match expected {
        Ok(expected) => {
            let fields = expected.fields();
            let mut without_detail = O::marker();
            let null_code = call(&mut without_detail, ptr::null_mut());
            code == 0
                && null_code == 0
                && without_detail.fields() == fields
                && error == "-"
                && out.fields() == fields
                && (variant == "-" || fields.iter().any(|(name, _)| *name == variant))
                && same_detail(actual_detail, detail(0))
        }
        Err(e) => {
            let mut fresh = O::marker();
            let null_code = call(&mut fresh, ptr::null_mut());
            let fixture_code = if error == "NoValue" {
                Some(2)
            } else {
                error.strip_prefix("InvalidInput:").and_then(|field| {
                    names
                        .iter()
                        .position(|name| *name == field)
                        .and_then(|i| i32::try_from(i + 1).ok())
                        .map(|i| 1 + i * 256)
                })
            };
            code == error_code(&e, names)
                && fixture_code == Some(code)
                && out.fields() == O::marker().fields()
                && null_code == code
                && fresh.fields() == O::marker().fields()
                && same_detail(actual_detail, fault_of(&e, names).detail())
        }
    }
}

#[test]
fn success_without_detail_must_preserve_result() {
    // Given a binding that changes its result for null detail, when replayed, then reject it.
    assert!(!check(
        Ok(1.0_f64),
        &["distance", "out"],
        "-",
        "-",
        |out, target| {
            *out = 1.0;
            if target.is_null() {
                *out = 2.0;
            } else {
                // SAFETY: check supplies a writable local detail for the duration of the call.
                unsafe { target.write(detail(0)) };
            }
            0
        }
    ));
}

macro_rules! input {
    (T, $a:ident) => {
        $a.next().expect("scalar")
    };
    (RayMatrix, $a:ident) => {
        RmParaxialRayMatrix {
            a: input!(T, $a),
            b: input!(T, $a),
            c: input!(T, $a),
            d: input!(T, $a),
        }
    };
    (Ray, $a:ident) => {
        RmParaxialRay {
            height: input!(T, $a),
            slope: input!(T, $a),
        }
    };
    (Complex, $a:ident) => {
        RmParaxialComplex {
            re: input!(T, $a),
            im: input!(T, $a),
        }
    };
    (Waist, $a:ident) => {
        RmParaxialWaist {
            radius: input!(T, $a),
            position: input!(T, $a),
        }
    };
    (Elements, $a:ident) => {{
        let mut elements = Vec::new();
        while $a.len() > 0 {
            elements.push(input!(RayMatrix, $a));
        }
        elements
    }};
}
macro_rules! core_arg {
    (Elements, $a:ident) => {
        &$a.iter().copied().map(Into::into).collect::<Vec<_>>()
    };
    ($kind:ident, $a:ident) => {
        $a.into()
    };
}
macro_rules! c_arg {
    (u32, $a:ident) => {
        $a
    };
    (i32, $a:ident) => {
        $a
    };
    (T, $a:ident) => {
        $a
    };
    ($kind:ident, $a:ident) => {
        &$a
    };
}
macro_rules! c_call {
    ($f:expr, $out:ident, $detail:ident; Elements: $a:ident) => {{
        // SAFETY: the vector pointer is aligned and non-null even when empty; outputs are disjoint locals.
        unsafe { $f($a.as_ptr(), $a.len(), $out, $detail) }
    }};
    ($f:expr, $out:ident, $detail:ident; Spots: $($a:ident),+) => {{
        // SAFETY: both scalar outputs and the optional detail are disjoint writable locals.
        unsafe { $f($($a,)+ &raw mut $out.0, &raw mut $out.1, $detail) }
    }};
    ($f:expr, $out:ident, $detail:ident; $outkind:ident; $($kind:ident: $a:ident),+) => {{
        // SAFETY: input structs are initialized locals; output and optional detail are disjoint writable locals.
        unsafe { $f($(c_arg!($kind, $a),)+ $out, $detail) }
    }};
}
macro_rules! invoke {
    ($f:expr, $out:ident, $detail:ident; Elements; Elements: $a:ident) => {
        c_call!($f, $out, $detail; Elements: $a)
    };
    ($f:expr, $out:ident, $detail:ident; Spots; $(T: $a:ident),+) => {
        c_call!($f, $out, $detail; Spots: $($a),+)
    };
    ($f:expr, $out:ident, $detail:ident; $outkind:ident; $($kind:ident: $a:ident),+) => {
        c_call!($f, $out, $detail; $outkind; $($kind: $a),+)
    };
}
macro_rules! names {
    (Elements; $a:ident) => { &["elements", "elements_len", "out"] };
    (Spots; $($a:ident),+) => { &[$(stringify!($a),)+ "out_mirror_1", "out_mirror_2"] };
    ($out:ident; $($a:ident),+) => { &[$(stringify!($a),)+ "out"] };
}
macro_rules! out_type {
    (T, $t:ty) => { $t };
    (Spots, $t:ty) => { ($t, $t) };
    (Elements, $t:ty) => { RmParaxialRayMatrix<$t> };
    ($kind:ident, $t:ty) => { $kind<$t> };
}
macro_rules! select64 {
    ($a:ident, $b:ident) => {
        $a
    };
}
macro_rules! select32 {
    ($a:ident, $b:ident) => {
        $b
    };
}
macro_rules! width {
    (T, $n:expr) => {
        1
    };
    (RayMatrix, $n:expr) => {
        4
    };
    (Elements, $n:expr) => {
        $n
    };
    ($kind:ident, $n:expr) => {
        2
    };
}
macro_rules! pointer {
    (T) => {
        false
    };
    ($kind:ident) => {
        true
    };
}
macro_rules! null_arg {
    (T, $a:ident, $null:ident) => {
        $a
    };
    ($kind:ident, $a:ident, $null:ident) => {
        if $null == stringify!($a) {
            ptr::null()
        } else {
            &$a
        }
    };
}
macro_rules! null_call {
    ($f:expr, $out:ident, $detail:ident, $null:ident; Elements; Elements: $a:ident) => {{
        let elements = if $null == "elements" { ptr::null() } else { $a.as_ptr() };
        let output = if $null == "out" { ptr::null_mut() } else { $out };
        // SAFETY: non-null pointers reference disjoint live locals; nulls must be rejected.
        unsafe { $f(elements, $a.len(), output, $detail) }
    }};
    ($f:expr, $out:ident, $detail:ident, $null:ident; Spots; $(T: $a:ident),+) => {{
        let first = if $null == "out_mirror_1" { ptr::null_mut() } else { &raw mut $out.0 };
        let second = if $null == "out_mirror_2" { ptr::null_mut() } else { &raw mut $out.1 };
        // SAFETY: non-null outputs and detail are disjoint live locals.
        unsafe { $f($($a,)+ first, second, $detail) }
    }};
    ($f:expr, $out:ident, $detail:ident, $null:ident; $outkind:ident; $($kind:ident: $a:ident),+) => {{
        let output = if $null == "out" { ptr::null_mut() } else { $out };
        // SAFETY: non-null inputs, output and detail are disjoint live locals.
        unsafe { $f($(null_arg!($kind, $a, $null),)+ output, $detail) }
    }};
}
fn null_check<O: Output>(
    name: &str,
    code: i32,
    call: impl Fn(&mut O, *mut RmParaxialErrorDetail) -> i32,
) {
    let mut expected = detail(0);
    expected.code = code;
    for (target, byte) in expected.field.iter_mut().zip(name.bytes()) {
        *target = core::ffi::c_char::from_ne_bytes([byte]);
    }
    for (target, byte) in expected.reason.iter_mut().zip(b"the pointer is null") {
        *target = core::ffi::c_char::from_ne_bytes([*byte]);
    }
    let mut out = O::marker();
    let mut actual = detail(85);
    // Given a null base argument, when called, then retain its NULL_POINTER kind.
    let status = call(&mut out, &raw mut actual);
    assert_eq!(rm_paraxial_error_kind(status), RM_PARAXIAL_NULL_POINTER);
    assert_eq!(status, code, "{name}");
    assert!(same_detail(actual, expected), "{name}: {actual:?}");
    assert_eq!(out.fields(), O::marker().fields(), "{name}");
    assert_eq!(call(&mut out, ptr::null_mut()), code, "{name}");
    assert_eq!(out.fields(), O::marker().fields(), "{name}");
}
macro_rules! validation {
    ($test:ident, $t:ty, $select:ident, $file:literal;
        $($module:ident::$core:ident, $c64:ident, $c32:ident,
          ($($arg:ident: $kind:ident),+) -> $outkind:ident;)+) => {
        mod $test {
            use super::*;
            fn rows() -> std::collections::BTreeMap<&'static str, Vec<$t>> {
                let mut lines = include_str!($file).lines().filter(|line| !line.starts_with('#'));
                let columns: Vec<_> = lines.next().expect("header").split('\t').collect();
                let column = |name| columns.iter().position(|c| *c == name).expect("column");
                let [cf, ca, ce] = ["function", "args", "error"].map(column);
                let mut rows = std::collections::BTreeMap::new();
                for line in lines {
                    let row: Vec<_> = line.split('\t').collect();
                    let get = |i| *row.get(i).expect("column");
                    // The first system row is the valid empty slice: use its first nonempty value row to poison fields.
                    if get(ce) == "-" && !(get(cf) == "system_matrix" && get(ca) == "-") {
                        rows.entry(get(cf)).or_insert_with(|| if get(ca) == "-" { Vec::new() } else {
                            get(ca).split(';').map(|v| <$t>::from_f64(v.parse().expect("number"))).collect()
                        });
                    }
                }
                rows
            }
            #[test]
            fn input_checks() {
                let started = std::time::Instant::now();
                let rows = rows();
                let mut count = 0;
                $({
                    let values = &rows[stringify!($core)];
                    let widths = [$(width!($kind, values.len())),+];
                    let names = names!($outkind; $($arg),+);
                    let mut offset = 0;
                    for (position, width) in widths.into_iter().enumerate() {
                        // system_matrix has a non-floating length; poison each field of its last element.
                        let start = if stringify!($core) == "system_matrix" { width - 4 } else { 0 };
                        for field in start..width {
                            for bad in [<$t>::NAN, <$t>::INFINITY, <$t>::NEG_INFINITY] {
                                let mut changed = values.clone();
                                changed[offset + field] = bad;
                                let mut args = changed.into_iter();
                                $(let $arg = input!($kind, args);)+
                                let result: Result<out_type!($outkind, $t), Error> =
                                    ricemath_paraxial::$module::$core::<$t>($(core_arg!($kind, $arg)),+).map(Into::into);
                                let e = result.as_ref().expect_err(stringify!($core));
                                let code = error_code(e, names);
                                assert_eq!(rm_paraxial_error_kind(code), 1, "{}", stringify!($core));
                                assert_eq!(code >> 8, i32::try_from(position + 1).expect("position"));
                                assert_eq!(fault_of(e, names).detail().set, 0);
                                assert!(check(result, names, "-", &format!("InvalidInput:{}", names[position]),
                                    |out, detail| invoke!($select!($c64, $c32), out, detail; $outkind; $($kind: $arg),+)),
                                    "{} argument={} field={field} bad={bad}", stringify!($core), names[position]);
                                count += 1;
                            }
                        }
                        offset += width;
                    }
                })+
                eprintln!("{}: {count} input checks, {:?}", stringify!($test), started.elapsed());
                assert_eq!(count, 294);
            }
            #[test]
            fn null_pointers() {
                let started = std::time::Instant::now();
                let rows = rows();
                let mut count = 0;
                $({
                    let mut args = rows[stringify!($core)].clone().into_iter();
                    $(let $arg = input!($kind, args);)+
                    let names = names!($outkind; $($arg),+);
                    let pointers = [$(pointer!($kind)),+];
                    for (position, &null) in names.iter().enumerate() {
                        // elements_len is a scalar between the two pointers of system_matrix.
                        let is_pointer = if stringify!($core) == "system_matrix" { position != 1 }
                            else { pointers.get(position).copied().unwrap_or(true) };
                        if is_pointer {
                            null_check::<out_type!($outkind, $t)>(null, 3 + 256 * i32::try_from(position + 1).expect("position"), |out, detail|
                                null_call!($select!($c64, $c32), out, detail, null; $outkind; $($kind: $arg),+));
                            count += 1;
                        }
                    }
                })+
                let elements: Vec<RmParaxialRayMatrix<$t>> = Vec::new();
                let null = "elements";
                null_check::<RmParaxialRayMatrix<$t>>(null, 259, |out, detail|
                    null_call!($select!(rm_paraxial_system_matrix, rm_paraxial_system_matrix_f32),
                        out, detail, null; Elements; Elements: elements));
                count += 1;
                eprintln!("{}: {count} null cases (each with and without detail), {:?}", stringify!($test), started.elapsed());
                assert_eq!(count, 40);
            }
        }
    };
}
macro_rules! precision {
    ($test:ident, $t:ty, $select:ident, $file:literal, $rows:literal, $errors:literal;
        $($module:ident::$core:ident, $c64:ident, $c32:ident,
          ($($arg:ident: $kind:ident),+) -> $outkind:ident;)+) => {
        validation!($test, $t, $select, $file;
            $($module::$core, $c64, $c32, ($($arg: $kind),+) -> $outkind;)+);
        #[test]
        fn $test() {
            let started = std::time::Instant::now();
            let mut lines = include_str!($file).lines().filter(|line| !line.starts_with('#'));
            let columns: Vec<_> = lines.next().expect("column header").split('\t').collect();
            let column = |name| columns.iter().position(|c| *c == name).expect("column");
            let [cf, cv, ca, ce] = ["function", "variant", "args", "error"].map(column);
            let mut counts = std::collections::BTreeMap::new();
            let mut failures = Vec::new();
            let (mut rows, mut errors) = (0, 0);
            for line in lines {
                let row: Vec<_> = line.split('\t').collect();
                assert_eq!(row.len(), columns.len());
                let values: Vec<$t> = if row[ca] == "-" { Vec::new() } else {
                    row[ca].split(';').map(|v| <$t>::from_f64(v.parse::<f64>().expect("number"))).collect()
                };
                let mut args = values.into_iter();
                let ok = match row[cf] {
                    $(stringify!($core) => {
                        $(let $arg = input!($kind, args);)+
                        let result: Result<out_type!($outkind, $t), Error> =
                            ricemath_paraxial::$module::$core::<$t>($(core_arg!($kind, $arg)),+).map(Into::into);
                        check(result, names!($outkind; $($arg),+),
                            row[cv], row[ce], |out, detail| {
                                invoke!($select!($c64, $c32), out, detail; $outkind; $($kind: $arg),+)
                            })
                    },)+
                    _ => false,
                };
                assert!(args.next().is_none(), "unconsumed arguments: {}", row[cf]);
                rows += 1;
                errors += usize::from(row[ce] != "-");
                *counts.entry(row[cf]).or_insert(0_usize) += 1;
                if !ok { failures.push(format!("{} {} variant={} args={}", $file, row[cf], row[cv], row[ca])); }
            }
            eprintln!("{}: {rows} rows, {errors} error rows, {:?}", $file, started.elapsed());
            assert_eq!((rows, errors), ($rows, $errors));
            assert_eq!(counts.len(), 25);
            $(assert!(counts.contains_key(stringify!($core)), "missing {}", stringify!($core));)+
            assert!(failures.is_empty(), "{} differences:\n{}", failures.len(),
                failures.iter().take(20).cloned().collect::<Vec<_>>().join("\n"));
        }
    };
}
macro_rules! table {
    ($test:ident, $t:ty, $select:ident, $file:literal, $rows:literal, $errors:literal) => {
        precision!($test, $t, $select, $file, $rows, $errors;
            matrix::propagation, rm_paraxial_propagation, rm_paraxial_propagation_f32, (distance: T) -> RmParaxialRayMatrix;
            matrix::thin_lens, rm_paraxial_thin_lens, rm_paraxial_thin_lens_f32, (focal_length: T) -> RmParaxialRayMatrix;
            matrix::curved_mirror, rm_paraxial_curved_mirror, rm_paraxial_curved_mirror_f32, (curvature: T) -> RmParaxialRayMatrix;
            matrix::curved_interface, rm_paraxial_curved_interface, rm_paraxial_curved_interface_f32, (curvature: T, index_before: T, index_after: T) -> RmParaxialRayMatrix;
            matrix::compose, rm_paraxial_compose, rm_paraxial_compose_f32, (second: RayMatrix, first: RayMatrix) -> RmParaxialRayMatrix;
            matrix::trace_ray, rm_paraxial_trace_ray, rm_paraxial_trace_ray_f32, (m: RayMatrix, ray: Ray) -> RmParaxialRay;
            matrix::determinant, rm_paraxial_determinant, rm_paraxial_determinant_f32, (m: RayMatrix) -> T;
            gaussian::rayleigh_range, rm_paraxial_rayleigh_range, rm_paraxial_rayleigh_range_f32, (waist_radius: T, wavelength: T, index: T) -> T;
            gaussian::beam_radius, rm_paraxial_beam_radius, rm_paraxial_beam_radius_f32, (waist_radius: T, rayleigh_range: T, z: T) -> T;
            gaussian::wavefront_curvature, rm_paraxial_wavefront_curvature, rm_paraxial_wavefront_curvature_f32, (rayleigh_range: T, z: T) -> T;
            gaussian::gouy_phase, rm_paraxial_gouy_phase, rm_paraxial_gouy_phase_f32, (rayleigh_range: T, z: T) -> T;
            gaussian::divergence_half_angle, rm_paraxial_divergence_half_angle, rm_paraxial_divergence_half_angle_f32, (waist_radius: T, wavelength: T, index: T) -> T;
            gaussian::waist_from_beam, rm_paraxial_waist_from_beam, rm_paraxial_waist_from_beam_f32, (beam_radius: T, curvature: T, wavelength: T, index: T) -> RmParaxialWaist;
            beam::transform_q, rm_paraxial_transform_q, rm_paraxial_transform_q_f32, (m: RayMatrix, q: Complex) -> RmParaxialComplex;
            beam::waist_after_system, rm_paraxial_waist_after_system, rm_paraxial_waist_after_system_f32, (m: RayMatrix, waist: Waist, wavelength: T, index_in: T, index_out: T) -> RmParaxialWaist;
            cavity::g_parameter, rm_paraxial_g_parameter, rm_paraxial_g_parameter_f32, (length: T, curvature: T) -> T;
            cavity::cavity_waist, rm_paraxial_cavity_waist, rm_paraxial_cavity_waist_f32, (length: T, curvature_1: T, curvature_2: T, wavelength: T) -> RmParaxialWaist;
            cavity::gouy_phase_one_pass, rm_paraxial_gouy_phase_one_pass, rm_paraxial_gouy_phase_one_pass_f32, (length: T, curvature_1: T, curvature_2: T) -> T;
            lens::thick_lens_matrix, rm_paraxial_thick_lens_matrix, rm_paraxial_thick_lens_matrix_f32, (curvature_1: T, curvature_2: T, thickness: T, lens_index: T, medium_index: T) -> RmParaxialRayMatrix;
            lens::thick_lens_focal_length, rm_paraxial_thick_lens_focal_length, rm_paraxial_thick_lens_focal_length_f32, (curvature_1: T, curvature_2: T, thickness: T, lens_index: T, medium_index: T) -> T;
            lens::thin_lens_image, rm_paraxial_thin_lens_image, rm_paraxial_thin_lens_image_f32, (focal_length: T, object_distance: T) -> RmParaxialImage;
            cardinal::cardinal_points, rm_paraxial_cardinal_points, rm_paraxial_cardinal_points_f32, (m: RayMatrix, index_in: T, index_out: T) -> RmParaxialCardinalPoints;
            seidel::surface_seidel, rm_paraxial_surface_seidel, rm_paraxial_surface_seidel_f32, (curvature: T, index_before: T, index_after: T, marginal: Ray, chief: Ray) -> RmParaxialSeidelSums;
            matrix::system_matrix, rm_paraxial_system_matrix, rm_paraxial_system_matrix_f32, (elements: Elements) -> Elements;
            cavity::mirror_spot_radii, rm_paraxial_mirror_spot_radii, rm_paraxial_mirror_spot_radii_f32, (length: T, curvature_1: T, curvature_2: T, wavelength: T) -> Spots;
        );
    };
}
table!(
    replay_f64,
    f64,
    select64,
    "../../tests/fixtures/values.tsv",
    1335,
    199
);
table!(
    replay_f32,
    f32,
    select32,
    "../../tests/fixtures/values_f32.tsv",
    1324,
    204
);

macro_rules! supplemental_route {
                        ($args:ident, $t:ty, $select:ident, $error:expr; $module:ident::$core:ident, $c64:ident, $c32:ident, ($($arg:ident: $kind:ident),+) -> $out:ident) => {{
                            $(let $arg = input!($kind, $args);)+
                            let result: Result<out_type!($out, $t), Error> = ricemath_paraxial::$module::$core::<$t>($(core_arg!($kind, $arg)),+).map(Into::into);
                            check(result, names!($out; $($arg),+), "-", $error, |out, detail| {
                                invoke!($select!($c64, $c32), out, detail; $out; $($kind: $arg),+)
                            })
                        }};
                    }
// Given supplemental fixtures, C results and error details match the core in both precisions.
macro_rules! supplemental {
    ($test:ident, $t:ty, $select:ident, $mode:literal, $image:literal, $trip:literal, $trip_rows:literal) => {
        #[test]
        fn $test() {
            for (data, layout, expected_rows) in [
                (include_str!($mode), 0, 40), (include_str!($image), 1, 40),
                (include_str!($trip), 2, $trip_rows),
            ] {
                let (replayed, skipped) = $test::replay(data, layout);
                assert_eq!((replayed, skipped), (expected_rows, 0), "every fixture row must be replayed");
                eprintln!("{}: {replayed} replayed, {skipped} skipped", stringify!($test));
            }
        }
        mod $test {
            use super::*;

            #[test]
            fn unknown_functions_are_rejected() {
                let data = include_str!($mode)
                    .replace("mode_overlap", "future_overlap")
                    .replace("mode_matching_distances", "future_matching");
                assert!(std::panic::catch_unwind(|| replay(&data, 0)).is_err());
            }

            pub(super) fn replay(data: &str, layout: u8) -> (usize, usize) {
                let mut count = 0;

                for line in data.lines().filter(|line| !line.starts_with('#')) {
                    let cells: Vec<_> = line.split('\t').collect();
                    let (function, input, error) = match (layout, cells.as_slice()) {
                        (0 | 2, [f, _, a, e, ..]) => (*f, *a, *e),
                        (1, [f, a, e, ..]) => (*f, *a, *e),
                        _ => panic!("invalid fixture: {line}"),
                    };
                    let error = if error == "-" || error == "NoValue" {
                        error.to_owned()
                    } else { format!("InvalidInput:{error}") };
                    let values: Vec<$t> = input.split(';').map(|v| <$t>::from_f64(v.parse().expect("number"))).collect();
                    let mut args = values.into_iter();
                    let ok = match function {
                        "mode_overlap" => supplemental_route!(args, $t, $select, &error; beam::mode_overlap, rm_paraxial_mode_overlap, rm_paraxial_mode_overlap_f32, (q1: Complex, q2: Complex) -> T),
                        "mode_matching_distances" => supplemental_route!(args, $t, $select, &error; beam::mode_matching_distances, rm_paraxial_mode_matching_distances, rm_paraxial_mode_matching_distances_f32, (waist_in: T, waist_out: T, focal_length: T, wavelength: T, index: T) -> Spots),
                        "system_image" => supplemental_route!(args, $t, $select, &error; cardinal::system_image, rm_paraxial_system_image, rm_paraxial_system_image_f32, (m: RayMatrix, object_distance: T) -> RmParaxialImage),
                        "matrix_from_cardinal" => supplemental_route!(args, $t, $select, &error; cardinal::matrix_from_cardinal, rm_paraxial_matrix_from_cardinal, rm_paraxial_matrix_from_cardinal_f32, (power: T, front_principal_point: T, back_principal_point: T, index_in: T, index_out: T) -> RmParaxialRayMatrix),
                        "round_trip_stability" => supplemental_route!(args, $t, $select, &error; cavity::round_trip_stability, rm_paraxial_round_trip_stability, rm_paraxial_round_trip_stability_f32, (m: RayMatrix) -> T),
                        "round_trip_q" => supplemental_route!(args, $t, $select, &error; cavity::round_trip_q, rm_paraxial_round_trip_q, rm_paraxial_round_trip_q_f32, (m: RayMatrix) -> RmParaxialComplex),
                        "round_trip_gouy" => supplemental_route!(args, $t, $select, &error; cavity::round_trip_gouy, rm_paraxial_round_trip_gouy, rm_paraxial_round_trip_gouy_f32, (m: RayMatrix) -> T),
                        _ => panic!("unexpected function: {function}"),
                    };
                    assert!(ok && args.next().is_none(), "{line}");
                    count += 1;
                }
                (count, 0)
            }
        }
    };
}
supplemental!(
    supplemental_f64,
    f64,
    select64,
    "../../tests/data/mode_matching.tsv",
    "../../tests/data/system_image.tsv",
    "../../tests/data/round_trip.tsv",
    48
);
supplemental!(
    supplemental_f32,
    f32,
    select32,
    "../../tests/data/mode_matching_f32.tsv",
    "../../tests/data/system_image_f32.tsv",
    "../../tests/data/round_trip_f32.tsv",
    45
);

macro_rules! text_input {
    (T, $a:ident, $t:ty) => {
        <$t>::from_f64($a.next().expect("scalar").parse().expect("number"))
    };
    (Ray, $a:ident, $t:ty) => {
        RmParaxialRay {
            height: text_input!(T, $a, $t),
            slope: text_input!(T, $a, $t),
        }
    };
    (SeidelSums, $a:ident, $t:ty) => {
        RmParaxialSeidelSums {
            spherical: text_input!(T, $a, $t),
            coma: text_input!(T, $a, $t),
            astigmatism: text_input!(T, $a, $t),
            petzval: text_input!(T, $a, $t),
            distortion: text_input!(T, $a, $t),
        }
    };
    (RayMatrix, $a:ident, $t:ty) => {{
        let [a, b, c, d] = core::array::from_fn(|_| text_input!(T, $a, $t));
        RmParaxialRayMatrix { a, b, c, d }
    }};
    ($kind:ty, $a:ident, $t:ty) => {
        $a.next().expect("order").parse::<$kind>().expect("integer")
    };
}
macro_rules! text_route {
    ($args:ident, $t:ty, $select:ident, $error:expr; $module:ident::$core:ident, $c64:ident, $c32:ident, ($($arg:ident: $kind:ident),+) -> $out:ident) => {{
        $(let $arg = text_input!($kind, $args, $t);)+
        let result: Result<out_type!($out, $t), Error> = ricemath_paraxial::$module::$core::<$t>($(core_arg!($kind, $arg)),+).map(Into::into);
        check(result, names!($out; $($arg),+), "-", $error, |out, detail| {
            invoke!($select!($c64, $c32), out, detail; $out; $($kind: $arg),+)
        })
    }};
}
// Given every later fixture row, replay every exported function without missing-function skips.
macro_rules! remaining_replay {
    ($test:ident, $t:ty, $select:ident, $suffix:literal) => {
        #[test]
        fn $test() {
            $test::replay();
        }
        mod $test {
            use super::*;

            #[test]
            fn mismatched_error_is_rejected() {
                let data = include_str!(concat!("../../tests/data/chromatic", $suffix, ".tsv"));
                let row = data.lines().find(|line| !line.starts_with('#')).expect("value row");
                let cells: Vec<_> = row.split('\t').collect();
                assert_eq!(cells[0], "abbe_number");
                let mut args = cells[2].split(';');
                assert!(!text_route!(args, $t, $select, "NoValue"; lens::abbe_number,
                    rm_paraxial_abbe_number, rm_paraxial_abbe_number_f32,
                    (index_d: T, index_f: T, index_c: T) -> T));
            }

            pub(super) fn replay() {
            let mut counts = std::collections::BTreeMap::new();
            for (data, layout) in [(include_str!(concat!("../../tests/data/m2_beam", $suffix, ".tsv")), 0), (include_str!(concat!("../../tests/data/chromatic", $suffix, ".tsv")), 0), (include_str!(concat!("../../tests/data/grin_power", $suffix, ".tsv")), 1), (include_str!(concat!("../../tests/data/system_seidel", $suffix, ".tsv")), 2), (include_str!(concat!("../../tests/data/real_ray", $suffix, ".tsv")), 0), (include_str!(concat!("../../tests/data/thin_lens_seidel", $suffix, ".tsv")), 0)] {
                for line in data.lines().filter(|l| !l.starts_with('#')) {
                    let cells: Vec<_> = line.split('\t').collect();
                    let function = *cells.first().expect("function");
                    let (input, error) = if layout == 1 { (*cells.get(1).unwrap(), *cells.get(3).unwrap()) } else { (*cells.get(2).unwrap(), *cells.get(3).unwrap()) };
                    let error = if error == "-" || error == "NoValue" { error.to_owned() } else { format!("InvalidInput:{error}") };
                    let flattened = if function == "stop_shift_seidel" { input.replace(',', ";") } else { input.to_owned() };
                    let mut args = flattened.split(';');
                    let ok = match function {
                        "abbe_number" => text_route!(args, $t, $select, &error; lens::abbe_number, rm_paraxial_abbe_number, rm_paraxial_abbe_number_f32, (index_d: T, index_f: T, index_c: T) -> T),
                        "partial_dispersion" => text_route!(args, $t, $select, &error; lens::partial_dispersion, rm_paraxial_partial_dispersion, rm_paraxial_partial_dispersion_f32, (index_short: T, index_long: T, index_f: T, index_c: T) -> T),
                        "axial_colour" => text_route!(args, $t, $select, &error; lens::axial_colour, rm_paraxial_axial_colour, rm_paraxial_axial_colour_f32, (focal_length: T, abbe: T) -> T),
                        "secondary_spectrum" => text_route!(args, $t, $select, &error; lens::secondary_spectrum, rm_paraxial_secondary_spectrum, rm_paraxial_secondary_spectrum_f32, (focal_length: T, partial_1: T, abbe_1: T, partial_2: T, abbe_2: T) -> T),
                        "grin_medium" => text_route!(args, $t, $select, &error; matrix::grin_medium, rm_paraxial_grin_medium, rm_paraxial_grin_medium_f32, (length: T, gradient: T) -> RmParaxialRayMatrix),
                        "real_refract" => text_route!(args, $t, $select, &error; matrix::real_refract, rm_paraxial_real_refract, rm_paraxial_real_refract_f32, (curvature: T, index_before: T, index_after: T, ray: Ray) -> RmParaxialRay),
                        "real_transfer" => text_route!(args, $t, $select, &error; matrix::real_transfer, rm_paraxial_real_transfer, rm_paraxial_real_transfer_f32, (distance: T, ray: Ray) -> RmParaxialRay),
                        "stop_shift_seidel" => text_route!(args, $t, $select, &error; seidel::stop_shift_seidel, rm_paraxial_stop_shift_seidel, rm_paraxial_stop_shift_seidel_f32, (sums: SeidelSums, e: T) -> RmParaxialSeidelSums),
                        "thin_lens_seidel" => text_route!(args, $t, $select, &error; seidel::thin_lens_seidel, rm_paraxial_thin_lens_seidel, rm_paraxial_thin_lens_seidel_f32, (power: T, lens_index: T, shape: T, position: T, height: T, lagrange: T) -> RmParaxialSeidelSums),
                        "best_form_shape" => text_route!(args, $t, $select, &error; seidel::best_form_shape, rm_paraxial_best_form_shape, rm_paraxial_best_form_shape_f32, (lens_index: T, position: T) -> T),
                        "rayleigh_range_m2" => text_route!(args, $t, $select, &error; gaussian::rayleigh_range_m2, rm_paraxial_rayleigh_range_m2, rm_paraxial_rayleigh_range_m2_f32, (waist_radius: T, wavelength: T, index: T, m2: T) -> T),
                        "divergence_half_angle_m2" => text_route!(args, $t, $select, &error; gaussian::divergence_half_angle_m2, rm_paraxial_divergence_half_angle_m2, rm_paraxial_divergence_half_angle_m2_f32, (waist_radius: T, wavelength: T, index: T, m2: T) -> T),
                        "gouy_phase_hermite_gauss" => text_route!(args, $t, $select, &error; gaussian::gouy_phase_hermite_gauss, rm_paraxial_gouy_phase_hermite_gauss, rm_paraxial_gouy_phase_hermite_gauss_f32, (rayleigh_range: T, z: T, m: u32, n: u32) -> T),
                        "gouy_phase_laguerre_gauss" => text_route!(args, $t, $select, &error; gaussian::gouy_phase_laguerre_gauss, rm_paraxial_gouy_phase_laguerre_gauss, rm_paraxial_gouy_phase_laguerre_gauss_f32, (rayleigh_range: T, z: T, p: u32, l: i32) -> T),
                        "achromat_powers" => text_route!(args, $t, $select, &error; lens::achromat_powers, rm_paraxial_achromat_powers, rm_paraxial_achromat_powers_f32, (power: T, abbe_1: T, abbe_2: T) -> Spots),
                        "matrix_power" => {
                            let m = text_input!(RayMatrix, args, $t);
                            let n: u32 = cells.get(2).unwrap().parse().unwrap();
                            check(ricemath_paraxial::matrix::matrix_power::<$t>(m.into(), n).map(RmParaxialRayMatrix::from), &["m", "n", "out"], "-", &error, |out, detail| {
                                // SAFETY: input and outputs are live aligned disjoint locals.
                                unsafe { $select!(rm_paraxial_matrix_power, rm_paraxial_matrix_power_f32)(&m, n, out, detail) }
                            })
                        }
                        "system_seidel" => {
                            let parse = |s: &str| -> Vec<$t> { if s.is_empty() { Vec::new() } else { s.split(',').map(|v| <$t>::from_f64(v.parse().unwrap())).collect() } };
                            let c = parse(args.next().unwrap());
                            let indices = parse(args.next().unwrap());
                            let gaps = parse(args.next().unwrap());
                            let ray = |s| { let v = parse(s); RmParaxialRay { height: *v.first().unwrap(), slope: *v.get(1).unwrap() } };
                            let marginal = ray(args.next().unwrap());
                            let chief = ray(args.next().unwrap());
                            check(ricemath_paraxial::seidel::system_seidel(&c, &indices, &gaps, marginal.into(), chief.into()).map(RmParaxialSeidelSums::from), &["curvatures", "curvatures_len", "indices", "indices_len", "gaps", "gaps_len", "marginal", "chief", "out"], "-", &error, |out, detail| {
                                // SAFETY: arrays and rays are initialized and readable; outputs are disjoint locals.
                                unsafe { $select!(rm_paraxial_system_seidel, rm_paraxial_system_seidel_f32)(c.as_ptr(), c.len(), indices.as_ptr(), indices.len(), gaps.as_ptr(), gaps.len(), &marginal, &chief, out, detail) }
                            })
                        }
                        _ => unreachable!(),
                    };
                    assert!(ok && args.next().is_none(), "{line}");
                    *counts.entry(function).or_insert(0) += 1;
                }
            }
            assert_eq!(counts.len(), 17);
            eprintln!("{counts:?}; no skipped functions");
            }
        }
    };
}
remaining_replay!(remaining_f64, f64, select64, "");
remaining_replay!(remaining_f32, f32, select32, "_f32");

#[test]
fn rare_status_codes_decode() {
    // Given C status codes, when decoded, then kinds and names match the header.
    for (kind, name) in [
        (RM_PARAXIAL_NULL_POINTER, c"null_pointer"),
        (RM_PARAXIAL_PANIC, c"panic"),
        (RM_PARAXIAL_UNKNOWN_ERROR, c"unknown_error"),
    ] {
        for position in [0, 1, 7] {
            let code = kind + 256 * position;
            assert_eq!(rm_paraxial_error_kind(code), kind);
            // SAFETY: the decoder returns a static, NUL-terminated string.
            let actual = unsafe { core::ffi::CStr::from_ptr(rm_paraxial_error_kind_name(code)) };
            assert_eq!(actual, name);
        }
    }
}
