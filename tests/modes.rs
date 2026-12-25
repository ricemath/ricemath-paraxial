//! Mode amplitudes: oracle replay (O), normalisation, orthogonality, the paraxial equation (P).
use ricemath_paraxial::Error;
use ricemath_paraxial::modes::{
    elliptical_gauss_amplitude, hermite_gauss_amplitude, hermite_gauss_intensity,
    laguerre_gauss_amplitude, laguerre_gauss_intensity,
};

fn order_u(v: f64) -> u32 {
    format!("{v}").parse().unwrap()
}

fn order_i(v: f64) -> i32 {
    format!("{v}").parse().unwrap()
}

const DATA: &str = include_str!("data/modes.tsv");

fn parse(s: &str) -> Vec<f64> {
    s.split(';').map(|v| v.parse().unwrap()).collect()
}

#[test]
fn replay_oracle_rows() {
    let mut rows = 0;
    let mut worst = 0.0_f64;
    for line in DATA.lines().filter(|l| !l.starts_with('#')) {
        let c: Vec<&str> = line.split('\t').collect();
        let a = parse(c[1]);
        let (re, im): (f64, f64) = (c[2].parse().unwrap(), c[3].parse().unwrap());
        let scale: f64 = c[6].parse().unwrap();
        let (yr, yi) = match c[0] {
            "hermite_gauss_amplitude" => hermite_gauss_amplitude(
                order_u(a[0]),
                order_u(a[1]),
                a[2],
                a[3],
                a[4],
                a[5],
                a[6],
                a[7],
            ),
            "laguerre_gauss_amplitude" => laguerre_gauss_amplitude(
                order_u(a[0]),
                order_i(a[1]),
                a[2],
                a[3],
                a[4],
                a[5],
                a[6],
                a[7],
            ),
            "hermite_gauss_intensity" => hermite_gauss_intensity(
                order_u(a[0]),
                order_u(a[1]),
                a[2],
                a[3],
                a[4],
                a[5],
                a[6],
                a[7],
            )
            .map(|v| (v, 0.0)),
            "laguerre_gauss_intensity" => laguerre_gauss_intensity(
                order_u(a[0]),
                order_i(a[1]),
                a[2],
                a[3],
                a[4],
                a[5],
                a[6],
                a[7],
            )
            .map(|v| (v, 0.0)),
            _ => elliptical_gauss_amplitude(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8]),
        }
        .unwrap();
        let err = (yr - re).abs().max((yi - im).abs()) / (f64::EPSILON * scale);
        worst = worst.max(err);
        assert!(err <= 256.0, "{line}: {err}");
        rows += 1;
    }
    assert_eq!(rows, 164 + 160);
    eprintln!("worst error in eps*scale: {worst}");
}

const W0: f64 = 1.0;
const LAM: f64 = 0.1;

fn grid_sum(f: impl Fn(f64, f64) -> f64) -> f64 {
    let (h, n) = (0.1, 160);
    let mut s = 0.0;
    for i in -n..=n {
        for j in -n..=n {
            s += f(f64::from(i) * h, f64::from(j) * h);
        }
    }
    s * h * h
}

#[test]
fn hermite_intensity_integrates_to_one() {
    for (l, m) in [(0, 0), (1, 0), (2, 3), (5, 7)] {
        let z = 1.3;
        let s = grid_sum(|x, y| hermite_gauss_intensity(l, m, x, y, z, W0, LAM, 1.0).unwrap());
        assert!((s - 1.0).abs() < 1e-9, "{l} {m} {s}");
    }
}

#[test]
fn laguerre_intensity_integrates_to_one() {
    for (p, l) in [(0, 0), (1, 2), (3, -1), (6, 4)] {
        let z = -0.8;
        let s = grid_sum(|x, y| {
            laguerre_gauss_intensity(p, l, x.hypot(y), y.atan2(x), z, W0, LAM, 1.5).unwrap()
        });
        assert!((s - 1.0).abs() < 1e-9, "{p} {l} {s}");
    }
}

#[test]
fn different_modes_are_orthogonal() {
    let z = 0.7;
    let pairs = [
        ((1, 0), (0, 1)),
        ((2, 0), (0, 0)),
        ((3, 2), (1, 2)),
        ((4, 1), (2, 1)),
    ];
    for ((l1, m1), (l2, m2)) in pairs {
        let f = |x: f64, y: f64| {
            let a = hermite_gauss_amplitude(l1, m1, x, y, z, W0, LAM, 1.0).unwrap();
            let b = hermite_gauss_amplitude(l2, m2, x, y, z, W0, LAM, 1.0).unwrap();
            (a.0 * b.0 + a.1 * b.1, a.0 * b.1 - a.1 * b.0)
        };
        let re = grid_sum(|x, y| f(x, y).0);
        let im = grid_sum(|x, y| f(x, y).1);
        assert!(re.abs() < 1e-9 && im.abs() < 1e-9, "{re} {im}");
    }
    let g = |p, l, x: f64, y: f64| {
        laguerre_gauss_amplitude(p, l, x.hypot(y), y.atan2(x), z, W0, LAM, 1.0).unwrap()
    };
    for ((p1, l1), (p2, l2)) in [((0, 0), (1, 0)), ((1, 2), (1, 1)), ((2, -1), (0, -1))] {
        let re = grid_sum(|x, y| {
            let (a, b) = (g(p1, l1, x, y), g(p2, l2, x, y));
            a.0 * b.0 + a.1 * b.1
        });
        let im = grid_sum(|x, y| {
            let (a, b) = (g(p1, l1, x, y), g(p2, l2, x, y));
            a.0 * b.1 - a.1 * b.0
        });
        assert!(re.abs() < 1e-9 && im.abs() < 1e-9, "{re} {im}");
    }
}

#[test]
fn lowest_modes_agree() {
    for (x, y, z) in [(0.3, -0.2, 0.0), (0.9, 0.4, 2.0), (-1.2, 0.1, -3.0)] {
        let h = hermite_gauss_amplitude(0, 0, x, y, z, W0, LAM, 1.2).unwrap();
        let g = laguerre_gauss_amplitude(0, 0, x.hypot(y), y.atan2(x), z, W0, LAM, 1.2).unwrap();
        let e = elliptical_gauss_amplitude(x, y, z, W0, W0, 0.0, 0.0, LAM, 1.2).unwrap();
        for (a, b) in [(h, g), (h, e)] {
            assert!(
                (a.0 - b.0).abs() < 1e-13 && (a.1 - b.1).abs() < 1e-13,
                "{a:?} {b:?}"
            );
        }
    }
}

type Field = Box<dyn Fn(f64, f64, f64) -> (f64, f64)>;

#[test]
fn field_satisfies_the_paraxial_equation() {
    let k = 2.0 * core::f64::consts::PI / LAM;
    let (x0, y0, z0) = (0.4, -0.3, 1.1);
    let h = 1e-3;
    let fields: Vec<Field> = vec![
        Box::new(|x, y, z| hermite_gauss_amplitude(2, 1, x, y, z, W0, LAM, 1.0).unwrap()),
        Box::new(|x, y, z| {
            laguerre_gauss_amplitude(1, -2, x.hypot(y), y.atan2(x), z, W0, LAM, 1.0).unwrap()
        }),
        Box::new(|x, y, z| {
            elliptical_gauss_amplitude(x, y, z, 1.0, 1.5, 0.2, -0.4, LAM, 1.0).unwrap()
        }),
    ];
    for f in &fields {
        let d2 = |dx: f64, dy: f64, dz: f64| {
            let p = f(x0 + dx, y0 + dy, z0 + dz);
            let m = f(x0 - dx, y0 - dy, z0 - dz);
            let c = f(x0, y0, z0);
            (
                (p.0 + m.0 - 2.0 * c.0) / (h * h),
                (p.1 + m.1 - 2.0 * c.1) / (h * h),
            )
        };
        let (xx, yy) = (d2(h, 0.0, 0.0), d2(0.0, h, 0.0));
        let (zp, zm) = (f(x0, y0, z0 + h), f(x0, y0, z0 - h));
        let dz = ((zp.0 - zm.0) / (2.0 * h), (zp.1 - zm.1) / (2.0 * h));
        // -2 i k du/dz = 2 k (dz.im, -dz.re)
        let res = (xx.0 + yy.0 + 2.0 * k * dz.1, xx.1 + yy.1 - 2.0 * k * dz.0);
        let size = 2.0 * k * dz.0.hypot(dz.1);
        assert!(res.0.hypot(res.1) < 1e-5 * size, "{res:?} {size}");
    }
}

#[test]
fn order_one_hundred_does_not_overflow() {
    let a = hermite_gauss_amplitude(100, 100, 3.0, -2.0, 0.5, W0, LAM, 1.0).unwrap();
    assert!(a.0.is_finite() && a.1.is_finite());
    let b = laguerre_gauss_amplitude(100, -100, 2.0, 1.0, 0.5, W0, LAM, 1.0).unwrap();
    assert!(b.0.is_finite() && b.1.is_finite());
    let c = hermite_gauss_intensity(100, 100, 1e6, 0.0, 0.0, W0, LAM, 1.0).unwrap();
    assert_eq!(c.to_bits(), 0.0_f64.to_bits());
}

#[test]
fn f32_agrees_with_f64() {
    let a = hermite_gauss_amplitude(3, 2, 0.5_f32, -0.25, 0.5, 1.0, 0.5, 1.0).unwrap();
    let b = hermite_gauss_amplitude(3, 2, 0.5_f64, -0.25, 0.5, 1.0, 0.5, 1.0).unwrap();
    assert!((f64::from(a.0) - b.0).abs() < 1e-6 && (f64::from(a.1) - b.1).abs() < 1e-6);
}

fn bad(e: Result<impl Sized, Error>, name: &str) {
    match e.map(|_| ()) {
        Err(Error::InvalidInput { name: n, .. }) => assert_eq!(n, name),
        Err(other) => panic!("{other:?}"),
        Ok(()) => panic!("no error for {name}"),
    }
}

#[test]
fn invalid_inputs_name_the_argument() {
    let (n, i) = (f64::NAN, f64::INFINITY);
    bad(
        hermite_gauss_amplitude(10_001, 0, 0.0, 0.0, 0.0, W0, LAM, 1.0),
        "l",
    );
    bad(
        hermite_gauss_amplitude(0, 10_001, 0.0, 0.0, 0.0, W0, LAM, 1.0),
        "m",
    );
    bad(
        hermite_gauss_amplitude(0, 0, n, 0.0, 0.0, W0, LAM, 1.0),
        "x",
    );
    bad(
        hermite_gauss_amplitude(0, 0, 0.0, i, 0.0, W0, LAM, 1.0),
        "y",
    );
    bad(
        hermite_gauss_amplitude(0, 0, 0.0, 0.0, n, W0, LAM, 1.0),
        "z",
    );
    bad(
        hermite_gauss_amplitude(0, 0, 0.0, 0.0, 0.0, 0.0, LAM, 1.0),
        "waist_radius",
    );
    bad(
        hermite_gauss_intensity(0, 0, 0.0, 0.0, 0.0, W0, -LAM, 1.0),
        "wavelength",
    );
    bad(
        hermite_gauss_intensity(0, 0, 0.0, 0.0, 0.0, W0, LAM, 0.0),
        "index",
    );
    bad(
        laguerre_gauss_amplitude(10_001, 0, 0.0, 0.0, 0.0, W0, LAM, 1.0),
        "p",
    );
    bad(
        laguerre_gauss_amplitude(0, i32::MIN, 0.0, 0.0, 0.0, W0, LAM, 1.0),
        "l",
    );
    bad(
        laguerre_gauss_amplitude(0, 0, -1.0, 0.0, 0.0, W0, LAM, 1.0),
        "r",
    );
    bad(
        laguerre_gauss_amplitude(0, 0, 1.0, n, 0.0, W0, LAM, 1.0),
        "phi",
    );
    bad(
        laguerre_gauss_intensity(0, 0, 1.0, 0.0, i, W0, LAM, 1.0),
        "z",
    );
    bad(
        laguerre_gauss_intensity(0, 0, 1.0, 0.0, 0.0, n, LAM, 1.0),
        "waist_radius",
    );
    bad(
        laguerre_gauss_intensity(0, 0, 1.0, 0.0, 0.0, W0, 0.0, 1.0),
        "wavelength",
    );
    bad(
        laguerre_gauss_intensity(0, 0, 1.0, 0.0, 0.0, W0, LAM, -1.0),
        "index",
    );
}

#[test]
fn invalid_elliptical_inputs_name_the_argument() {
    let n = f64::NAN;
    let e = |a: [f64; 9]| {
        elliptical_gauss_amplitude(a[0], a[1], a[2], a[3], a[4], a[5], a[6], a[7], a[8])
    };
    let ok = [0.1, 0.1, 0.0, 1.0, 1.0, 0.0, 0.0, LAM, 1.0];
    for (j, name) in [
        "x",
        "y",
        "z",
        "waist_x",
        "waist_y",
        "z0_x",
        "z0_y",
        "wavelength",
        "index",
    ]
    .iter()
    .enumerate()
    {
        let mut a = ok;
        a[j] = if j == 3 || j == 4 || j >= 7 { 0.0 } else { n };
        bad(e(a), name);
    }
}
