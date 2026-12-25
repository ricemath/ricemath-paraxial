//! Replay rows of tests/data/modes.tsv through the exported C functions for the five modes.
use ricemath_paraxial::modes;
use ricemath_paraxial_capi::*;

const DATA: &str = include_str!("../../tests/data/modes.tsv");

struct Row {
    name: &'static str,
    args: Vec<String>,
    re: f64,
    im: f64,
    scale: f64,
}

fn rows() -> Vec<Row> {
    let names = [
        "hermite_gauss_amplitude",
        "hermite_gauss_intensity",
        "laguerre_gauss_amplitude",
        "laguerre_gauss_intensity",
        "elliptical_gauss_amplitude",
    ];
    DATA.lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .map(|line| {
            let f: Vec<&str> = line.split('\t').collect();
            let name = names.iter().find(|n| **n == f[0]).expect("known function");
            Row {
                name,
                args: f[1].split(';').map(str::to_owned).collect(),
                re: f[2].parse().unwrap(),
                im: f[3].parse().unwrap(),
                scale: f[6].parse().unwrap(),
            }
        })
        .collect()
}

fn num<T: core::str::FromStr>(row: &Row, i: usize) -> T
where
    T::Err: core::fmt::Debug,
{
    row.args[i].parse().unwrap()
}

macro_rules! replay {
    ($test:ident, $t:ty, $suffix:literal, $eps:expr) => {
        #[test]
        fn $test() {
            let mut count = 0;
            for row in rows() {
                let (mut re, mut im): ($t, $t) = (0.0, 0.0);
                let mut value: $t = 0.0;
                let mut cmp = Err(());
                let mut detail = RmParaxialErrorDetail::default_zero();
                let (code, got_re, got_im, core) = match row.name {
                    "hermite_gauss_amplitude" => {
                        let (l, m) = (num::<u32>(&row, 0), num::<u32>(&row, 1));
                        let a: Vec<$t> = (2..8).map(|i| num(&row, i)).collect();
                        let mut out = RmParaxialComplex::<$t> { re: 9.0, im: 9.0 };
                        let code = call_hga(l, m, &a, &mut out, &mut detail);
                        cmp = modes::hermite_gauss_amplitude(l, m, a[0], a[1], a[2], a[3], a[4], a[5]).map_err(|_| ());
                        (code, out.re, out.im, cmp.clone().ok())
                    }
                    "hermite_gauss_intensity" => {
                        let (l, m) = (num::<u32>(&row, 0), num::<u32>(&row, 1));
                        let a: Vec<$t> = (2..8).map(|i| num(&row, i)).collect();
                        let code = call_hgi(l, m, &a, &mut value, &mut detail);
                        let c = modes::hermite_gauss_intensity(l, m, a[0], a[1], a[2], a[3], a[4], a[5]).ok();
                        (code, value, 0.0, c.map(|v| (v, 0.0)))
                    }
                    "laguerre_gauss_amplitude" => {
                        let (p, l) = (num::<u32>(&row, 0), num::<i32>(&row, 1));
                        let a: Vec<$t> = (2..8).map(|i| num(&row, i)).collect();
                        let mut out = RmParaxialComplex::<$t> { re: 9.0, im: 9.0 };
                        let code = call_lga(p, l, &a, &mut out, &mut detail);
                        let c = modes::laguerre_gauss_amplitude(p, l, a[0], a[1], a[2], a[3], a[4], a[5]).ok();
                        (code, out.re, out.im, c)
                    }
                    "laguerre_gauss_intensity" => {
                        let (p, l) = (num::<u32>(&row, 0), num::<i32>(&row, 1));
                        let a: Vec<$t> = (2..8).map(|i| num(&row, i)).collect();
                        let code = call_lgi(p, l, &a, &mut value, &mut detail);
                        let c = modes::laguerre_gauss_intensity(p, l, a[0], a[1], a[2], a[3], a[4], a[5]).ok();
                        (code, value, 0.0, c.map(|v| (v, 0.0)))
                    }
                    _ => {
                        let a: Vec<$t> = (0..9).map(|i| num(&row, i)).collect();
                        let mut out = RmParaxialComplex::<$t> { re: 9.0, im: 9.0 };
                        let code = call_ell(&a, &mut out, &mut detail);
                        let c = modes::elliptical_gauss_amplitude(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8]).ok();
                        (code, out.re, out.im, c)
                    }
                };
                let _ = (&mut re, &mut im, &cmp);
                assert_eq!(code, 0, "{} {:?}", row.name, row.args);
                assert_eq!(detail.code, 0);
                // The export is the core function: same bits.
                let (cr, ci) = core.expect("core ok");
                assert_eq!(got_re.to_bits(), cr.to_bits(), "{} {:?}", row.name, row.args);
                assert_eq!(got_im.to_bits(), ci.to_bits(), "{} {:?}", row.name, row.args);
                if $suffix.is_empty() {
                    let bound = 256.0 * f64::EPSILON * row.scale;
                    assert!((got_re - row.re).abs() <= bound, "{} {:?} re", row.name, row.args);
                    assert!((got_im - row.im).abs() <= bound, "{} {:?} im", row.name, row.args);
                }
                count += 1;
            }
            assert_eq!(count, 164);
            let _ = $eps;
        }
    };
}
