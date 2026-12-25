//! Replay rows of tests/data/modes.tsv through the exported C functions for the five modes.
use ricemath_paraxial::modes;
use ricemath_paraxial_capi::*;

const DATA: &str = include_str!("../../tests/data/modes.tsv");

fn zero_detail() -> RmParaxialErrorDetail {
    // SAFETY: the struct holds only integers, floats and arrays of them; zero bytes are valid.
    unsafe { core::mem::zeroed() }
}

macro_rules! replay {
    ($test:ident, $t:ty, $exact:expr, $hga:ident, $hgi:ident, $lga:ident, $lgi:ident, $ell:ident) => {
        #[test]
        #[expect(
            clippy::too_many_lines,
            reason = "one table-driven replay loop over five functions"
        )]
        fn $test() {
            let mut count = 0;
            for line in DATA
                .lines()
                .filter(|l| !l.starts_with('#') && !l.is_empty())
            {
                let f: Vec<&str> = line.split('\t').collect();
                let a: Vec<&str> = f[1].split(';').collect();
                let (want_re, want_im, scale): (f64, f64, f64) = (
                    f[2].parse().unwrap(),
                    f[3].parse().unwrap(),
                    f[6].parse().unwrap(),
                );
                let v = |i: usize| -> $t { a[i].parse().unwrap() };
                let mut detail = zero_detail();
                let mut out = RmParaxialComplex::<$t> { re: 9.0, im: 9.0 };
                let mut single: $t = 9.0;
                let (code, got, core): (i32, (f64, f64), ($t, $t)) = match f[0] {
                    "hermite_gauss_amplitude" => {
                        let (l, m): (u32, u32) = (a[0].parse().unwrap(), a[1].parse().unwrap());
                        // SAFETY: all pointers are to live locals.
                        let c = unsafe {
                            $hga(
                                l,
                                m,
                                v(2),
                                v(3),
                                v(4),
                                v(5),
                                v(6),
                                v(7),
                                &mut out,
                                &raw mut detail,
                            )
                        };
                        let k = modes::hermite_gauss_amplitude(
                            l,
                            m,
                            v(2),
                            v(3),
                            v(4),
                            v(5),
                            v(6),
                            v(7),
                        )
                        .unwrap();
                        (c, (f64::from(out.re), f64::from(out.im)), k)
                    }
                    "hermite_gauss_intensity" => {
                        let (l, m): (u32, u32) = (a[0].parse().unwrap(), a[1].parse().unwrap());
                        // SAFETY: all pointers are to live locals.
                        let c = unsafe {
                            $hgi(
                                l,
                                m,
                                v(2),
                                v(3),
                                v(4),
                                v(5),
                                v(6),
                                v(7),
                                &mut single,
                                &raw mut detail,
                            )
                        };
                        let k = modes::hermite_gauss_intensity(
                            l,
                            m,
                            v(2),
                            v(3),
                            v(4),
                            v(5),
                            v(6),
                            v(7),
                        )
                        .unwrap();
                        (c, (f64::from(single), 0.0), (k, 0.0))
                    }
                    "laguerre_gauss_amplitude" => {
                        let (p, l): (u32, i32) = (a[0].parse().unwrap(), a[1].parse().unwrap());
                        // SAFETY: all pointers are to live locals.
                        let c = unsafe {
                            $lga(
                                p,
                                l,
                                v(2),
                                v(3),
                                v(4),
                                v(5),
                                v(6),
                                v(7),
                                &mut out,
                                &raw mut detail,
                            )
                        };
                        let k = modes::laguerre_gauss_amplitude(
                            p,
                            l,
                            v(2),
                            v(3),
                            v(4),
                            v(5),
                            v(6),
                            v(7),
                        )
                        .unwrap();
                        (c, (f64::from(out.re), f64::from(out.im)), k)
                    }
                    "laguerre_gauss_intensity" => {
                        let (p, l): (u32, i32) = (a[0].parse().unwrap(), a[1].parse().unwrap());
                        // SAFETY: all pointers are to live locals.
                        let c = unsafe {
                            $lgi(
                                p,
                                l,
                                v(2),
                                v(3),
                                v(4),
                                v(5),
                                v(6),
                                v(7),
                                &mut single,
                                &raw mut detail,
                            )
                        };
                        let k = modes::laguerre_gauss_intensity(
                            p,
                            l,
                            v(2),
                            v(3),
                            v(4),
                            v(5),
                            v(6),
                            v(7),
                        )
                        .unwrap();
                        (c, (f64::from(single), 0.0), (k, 0.0))
                    }
                    "elliptical_gauss_amplitude" => {
                        // SAFETY: all pointers are to live locals.
                        let c = unsafe {
                            $ell(
                                v(0),
                                v(1),
                                v(2),
                                v(3),
                                v(4),
                                v(5),
                                v(6),
                                v(7),
                                v(8),
                                &mut out,
                                &raw mut detail,
                            )
                        };
                        let k = modes::elliptical_gauss_amplitude(
                            v(0),
                            v(1),
                            v(2),
                            v(3),
                            v(4),
                            v(5),
                            v(6),
                            v(7),
                            v(8),
                        )
                        .unwrap();
                        (c, (f64::from(out.re), f64::from(out.im)), k)
                    }
                    other => panic!("unknown function {other}"),
                };
                assert_eq!(code, 0, "{line}");
                assert_eq!(detail.code, 0, "{line}");
                // The export is the core function: same value.
                assert_eq!(got.0, f64::from(core.0), "{line}");
                assert_eq!(got.1, f64::from(core.1), "{line}");
                if $exact {
                    let bound = 256.0 * f64::EPSILON * scale;
                    assert!((got.0 - want_re).abs() <= bound, "{line} re");
                    assert!((got.1 - want_im).abs() <= bound, "{line} im");
                }
                count += 1;
            }
            assert!(count >= 300, "rows replayed: {count}");
        }
    };
}
replay!(
    replay_f64,
    f64,
    true,
    rm_paraxial_hermite_gauss_amplitude,
    rm_paraxial_hermite_gauss_intensity,
    rm_paraxial_laguerre_gauss_amplitude,
    rm_paraxial_laguerre_gauss_intensity,
    rm_paraxial_elliptical_gauss_amplitude
);
replay!(
    replay_f32,
    f32,
    false,
    rm_paraxial_hermite_gauss_amplitude_f32,
    rm_paraxial_hermite_gauss_intensity_f32,
    rm_paraxial_laguerre_gauss_amplitude_f32,
    rm_paraxial_laguerre_gauss_intensity_f32,
    rm_paraxial_elliptical_gauss_amplitude_f32
);

#[test]
fn errors_give_status_and_detail() {
    let mut detail = zero_detail();
    let mut out = RmParaxialComplex::<f64> { re: 7.0, im: 7.0 };
    // SAFETY: all pointers are to live locals.
    let code = unsafe {
        rm_paraxial_hermite_gauss_amplitude(
            0,
            0,
            0.0,
            0.0,
            0.0,
            -1.0,
            1e-6,
            1.0,
            &raw mut out,
            &raw mut detail,
        )
    };
    assert_eq!(code & 255, RM_PARAXIAL_INVALID_INPUT);
    assert_ne!(code, 0);
    assert_eq!((out.re, out.im), (7.0, 7.0));
    // SAFETY: a null output is checked by the export.
    let code = unsafe {
        rm_paraxial_elliptical_gauss_amplitude_f32(
            0.0,
            0.0,
            0.0,
            1.0,
            1.0,
            0.0,
            0.0,
            1.0,
            1.0,
            core::ptr::null_mut(),
            &raw mut detail,
        )
    };
    assert_eq!(code & 255, RM_PARAXIAL_NULL_POINTER);
}
