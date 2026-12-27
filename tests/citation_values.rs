//! Checks of the starting equations of the derivations in `docs/methods/` (paraxial wave equation, ABCD law, cavity self-consistency).

#[cfg(test)]
mod common;

use core::f64::consts::PI;
use ricemath_paraxial::modes::{
    elliptical_gauss_amplitude, hermite_gauss_amplitude, laguerre_gauss_amplitude,
};
use ricemath_paraxial::{
    Complex, Ray, RayMatrix, SeidelSums, cardinal_points, cavity_waist, gouy_phase_one_pass,
    mirror_spot_radii, transform_q,
};

fn near(a: f64, b: f64, rel: f64) -> bool {
    (a - b).abs() <= rel * b.abs().max(1e-300)
}

/// Complex value of the field `u` from the amplitude pair (re, im).
fn field(p: (f64, f64)) -> (f64, f64) {
    p
}

/// Residual of `u_xx + u_yy - 2 i k u_z` by central differences, relative to `|2 k u_z| + |u_xx| + |u_yy|`.
fn residual<F: Fn(f64, f64, f64) -> (f64, f64)>(f: F, k: f64, x: f64, y: f64, z: f64) -> f64 {
    let h = 1e-3;
    let c = field(f(x, y, z));
    let d2 = |a: (f64, f64), b: (f64, f64)| {
        (
            (a.0 + b.0 - 2.0 * c.0) / (h * h),
            (a.1 + b.1 - 2.0 * c.1) / (h * h),
        )
    };
    let xx = d2(f(x + h, y, z), f(x - h, y, z));
    let yy = d2(f(x, y + h, z), f(x, y - h, z));
    let zp = f(x, y, z + h);
    let zm = f(x, y, z - h);
    let uz = ((zp.0 - zm.0) / (2.0 * h), (zp.1 - zm.1) / (2.0 * h));
    // -2 i k u_z = 2 k (uz.im, -uz.re)
    let re = xx.0 + yy.0 + 2.0 * k * uz.1;
    let im = xx.1 + yy.1 - 2.0 * k * uz.0;
    let scale = (xx.0.hypot(xx.1)) + (yy.0.hypot(yy.1)) + 2.0 * k * uz.0.hypot(uz.1);
    re.hypot(im) / scale
}

#[test]
fn hermite_gauss_solves_the_paraxial_equation() {
    let (w0, lambda, n) = (1.0, 0.5, 1.0);
    let k = 2.0 * PI * n / lambda;
    for (l, m) in [(0, 0), (1, 2)] {
        let f = |x, y, z| hermite_gauss_amplitude(l, m, x, y, z, w0, lambda, n).unwrap();
        let r = residual(f, k, 0.3, -0.2, 1.7);
        assert!(r < 1e-4, "l={l} m={m} residual {r}");
    }
}

#[test]
fn laguerre_gauss_solves_the_paraxial_equation() {
    let (w0, lambda, n) = (1.0, 0.5, 1.0);
    let k = 2.0 * PI * n / lambda;
    for (p, l) in [(0, 0), (1, 2), (2, -1)] {
        let f = |x: f64, y: f64, z| {
            laguerre_gauss_amplitude(p, l, x.hypot(y), y.atan2(x), z, w0, lambda, n).unwrap()
        };
        let r = residual(f, k, 0.4, 0.3, 1.1);
        assert!(r < 1e-4, "p={p} l={l} residual {r}");
    }
}

#[test]
fn elliptical_gauss_solves_the_paraxial_equation_and_is_normalised() {
    let (wx, wy, zx, zy, lambda, n) = (0.8, 1.3, 0.2, -0.4, 0.5, 1.0);
    let k = 2.0 * PI * n / lambda;
    let f = |x, y, z| elliptical_gauss_amplitude(x, y, z, wx, wy, zx, zy, lambda, n).unwrap();
    let r = residual(f, k, 0.3, -0.2, 1.5);
    assert!(r < 1e-4, "residual {r}");
    let b = 8.0 / 100.0;
    let mut sum = 0.0;
    for i in -100..=100 {
        for j in -100..=100 {
            let (re, im) = f(f64::from(i) * b, f64::from(j) * b, 1.5);
            sum += re * re + im * im;
        }
    }
    assert!(near(sum * b * b, 1.0, 1e-6), "norm {}", sum * b * b);
}

#[test]
fn hermite_and_laguerre_intensity_integrate_to_one() {
    let (w0, lambda, n, z) = (1.0, 0.5, 1.0, 2.0);
    let h = 0.05;
    let mut sum = 0.0;
    for i in -160..=160 {
        for j in -160..=160 {
            let (re, im) =
                hermite_gauss_amplitude(1, 2, f64::from(i) * h, f64::from(j) * h, z, w0, lambda, n)
                    .unwrap();
            sum += re * re + im * im;
        }
    }
    assert!(near(sum * h * h, 1.0, 1e-6), "hg norm {}", sum * h * h);
    let dr = 0.01;
    let mut total = 0.0;
    for i in 0..=1500 {
        let r = f64::from(i) * dr;
        let (re, im) = laguerre_gauss_amplitude(2, -3, r, 0.7, z, w0, lambda, n).unwrap();
        total += 2.0 * PI * r * (re * re + im * im) * dr;
    }
    assert!(near(total, 1.0, 1e-6), "lg norm {total}");
}

#[test]
fn gaussian_beam_laws_and_m2_values() {
    use ricemath_paraxial::gaussian::{
        beam_radius, divergence_half_angle_m2, gouy_phase, gouy_phase_hermite_gauss,
        gouy_phase_laguerre_gauss, rayleigh_range_m2,
    };
    let (w0, lambda, n, m2) = (1.0e-3, 1.064e-6, 1.5, 1.7);
    let zr = rayleigh_range_m2(w0, lambda, n, m2).unwrap();
    assert!(near(zr, PI * n * w0 * w0 / (m2 * lambda), 1e-12));
    let th = divergence_half_angle_m2(w0, lambda, n, m2).unwrap();
    assert!(near(th, m2 * lambda / (PI * n * w0), 1e-12));
    assert!(near(th * zr, w0, 1e-12));
    // w^2 = w0^2 + theta^2 z^2 with the M2 Rayleigh range
    let z = 3.0;
    let w = beam_radius(w0, zr, z).unwrap();
    assert!(near(w * w, w0 * w0 + th * th * z * z, 1e-12));
    let psi = gouy_phase(zr, z).unwrap();
    assert!(near(psi, (z / zr).atan(), 1e-12));
    assert!(near(
        gouy_phase_hermite_gauss(zr, z, 2, 3).unwrap(),
        6.0 * psi,
        1e-12
    ));
    assert!(near(
        gouy_phase_laguerre_gauss(zr, z, 2, -3).unwrap(),
        8.0 * psi,
        1e-12
    ));
}

#[test]
fn q_law_of_elementary_steps_and_waist_after_system() {
    let q = Complex { re: 0.3, im: 1.2 };
    let d = 0.7;
    let free = RayMatrix {
        a: 1.0,
        b: d,
        c: 0.0,
        d: 1.0,
    };
    let r = transform_q(free, q).unwrap();
    assert!(near(r.re, q.re + d, 1e-14) && near(r.im, q.im, 1e-14));
    let f = 0.9;
    let lens = RayMatrix {
        a: 1.0,
        b: 0.0,
        c: -1.0 / f,
        d: 1.0,
    };
    let r = transform_q(lens, q).unwrap();
    // 1/q' = 1/q - 1/f
    let n2 = q.re * q.re + q.im * q.im;
    let inv = (q.re / n2 - 1.0 / f, -q.im / n2);
    let m = inv.0 * inv.0 + inv.1 * inv.1;
    assert!(near(r.re, inv.0 / m, 1e-12) && near(r.im, -inv.1 / m, 1e-12));
    // Across a curved interface, k2/q2 = k1/q1 - (k2-k1)c.
    let (n1, n2, curvature) = (1.0, 1.5, 0.4);
    let e = n1 / n2;
    let interface = RayMatrix {
        a: 1.0,
        b: 0.0,
        c: (e - 1.0) * curvature,
        d: e,
    };
    let out = transform_q(interface, q).unwrap();
    let out_norm = out.re * out.re + out.im * out.im;
    let in_norm = q.re * q.re + q.im * q.im;
    assert!(near(
        n2 * out.re / out_norm,
        n1 * q.re / in_norm - (n2 - n1) * curvature,
        1e-13
    ));
    assert!(near(n2 * out.im / out_norm, n1 * q.im / in_norm, 1e-13));
    // The waist after the system is where Re(q + z) vanishes.
    let lambda = 0.5;
    let input = ricemath_paraxial::Waist {
        radius: (lambda * q.im / (PI * n1)).sqrt(),
        position: -q.re,
    };
    let waist = ricemath_paraxial::waist_after_system(interface, input, lambda, n1, n2).unwrap();
    assert!(near(waist.position, -out.re, 1e-13));
    assert!(near(
        PI * n2 * waist.radius * waist.radius / lambda,
        out.im,
        1e-13
    ));
}

#[test]
fn mode_matching_distances_make_the_second_waist() {
    use ricemath_paraxial::beam::{mode_matching_distances, mode_overlap};
    let (w_in, w_out, f, lambda, n) = (0.5e-3, 1.2e-3, 3.0, 1.0e-6, 1.0);
    let (d1, d2) = mode_matching_distances(w_in, w_out, f, lambda, n).unwrap();
    let zr1 = PI * n * w_in * w_in / lambda;
    let zr2 = PI * n * w_out * w_out / lambda;
    let free = |d: f64| RayMatrix {
        a: 1.0,
        b: d,
        c: 0.0,
        d: 1.0,
    };
    let lens = RayMatrix {
        a: 1.0,
        b: 0.0,
        c: -1.0 / f,
        d: 1.0,
    };
    let mut q = Complex { re: 0.0, im: zr1 };
    for m in [free(d1), lens, free(d2)] {
        q = transform_q(m, q).unwrap();
    }
    assert!(q.re.abs() <= 1e-9 * zr2, "re {}", q.re);
    assert!(near(q.im, zr2, 1e-9), "im {} vs {zr2}", q.im);
    // the overlap of the result with the target waist is 1
    let eta = mode_overlap(q, Complex { re: 0.0, im: zr2 }).unwrap();
    assert!(near(eta, 1.0, 1e-9));
    // value of the overlap formula
    let eta = mode_overlap(Complex { re: 1.0, im: 2.0 }, Complex { re: -0.5, im: 3.0 }).unwrap();
    assert!(near(eta, 24.0 / 27.25, 1e-14));
}

#[test]
fn cavity_mode_repeats_at_the_mirrors() {
    let (len, r1, r2, lambda) = (0.8, 1.0, 2.0, 1.0e-6);
    let wv = cavity_waist(len, 1.0 / r1, 1.0 / r2, lambda).unwrap();
    let (w1, w2) = mirror_spot_radii(len, 1.0 / r1, 1.0 / r2, lambda).unwrap();
    let zr = PI * wv.radius * wv.radius / lambda;
    let (t1, t2) = (wv.position, len - wv.position);
    assert!(near(t1 + zr * zr / t1, r1, 1e-9));
    assert!(near(t2 + zr * zr / t2, r2, 1e-9));
    assert!(near(
        w1 * w1,
        wv.radius * wv.radius * (1.0 + t1 * t1 / (zr * zr)),
        1e-9
    ));
    assert!(near(
        w2 * w2,
        wv.radius * wv.radius * (1.0 + t2 * t2 / (zr * zr)),
        1e-9
    ));
    let psi = gouy_phase_one_pass(len, 1.0 / r1, 1.0 / r2).unwrap();
    assert!(near(psi, (t1 / zr).atan() + (t2 / zr).atan(), 1e-9));
}

#[test]
fn round_trip_gouy_of_a_rotation_matrix() {
    use ricemath_paraxial::cavity::round_trip_gouy;
    for theta in [1.0_f64, 5.0] {
        let m = RayMatrix {
            a: theta.cos(),
            b: theta.sin(),
            c: -theta.sin(),
            d: theta.cos(),
        };
        assert!(
            near(round_trip_gouy(m).unwrap(), theta, 1e-12),
            "theta {theta}"
        );
    }
}

#[test]
fn cardinal_points_formulas_and_inverse() {
    use ricemath_paraxial::cardinal::matrix_from_cardinal;
    let m = RayMatrix {
        a: 0.9,
        b: 0.05,
        c: -8.0,
        d: 1.1,
    };
    let r = m.a * m.d - m.b * m.c; // n_in / n_out
    let cp = cardinal_points(m, r, 1.0).unwrap();
    assert!(near(cp.power, 8.0, 1e-12));
    assert!(near(cp.front_focal_point, m.d / m.c, 1e-12));
    assert!(near(cp.back_focal_point, -m.a / m.c, 1e-12));
    assert!(near(cp.front_principal_point, (m.d - r) / m.c, 1e-12));
    assert!(near(cp.back_principal_point, (1.0 - m.a) / m.c, 1e-12));
    assert!(near(cp.front_nodal_point, (m.d - 1.0) / m.c, 1e-12));
    assert!(near(cp.back_nodal_point, (r - m.a) / m.c, 1e-12));
    let b = matrix_from_cardinal(
        cp.power,
        cp.front_principal_point,
        cp.back_principal_point,
        r,
        1.0,
    )
    .unwrap();
    assert!(
        near(b.a, m.a, 1e-12)
            && near(b.b, m.b, 1e-12)
            && near(b.c, m.c, 1e-12)
            && near(b.d, m.d, 1e-12)
    );
}

#[test]
fn real_refract_obeys_snell_in_vector_form() {
    use ricemath_paraxial::matrix::real_refract;
    // flat surface: sin(angle) law
    let t = 0.5_f64;
    let out = real_refract(
        0.0,
        1.0,
        1.5,
        Ray {
            height: 0.1,
            slope: t,
        },
    )
    .unwrap();
    let s1 = t / (1.0 + t * t).sqrt();
    let s2 = s1 / 1.5;
    assert!(near(out.slope, s2 / (1.0 - s2 * s2).sqrt(), 1e-12));
    // sphere: normal from the exact intersection (plain quadratic root), tangential part scaled by n1/n2
    let (c, y, t) = (0.4_f64, 0.3_f64, 0.2_f64);
    let (l, m) = (t / (1.0 + t * t).sqrt(), 1.0 / (1.0 + t * t).sqrt());
    let b = m - c * y * l;
    let s = (b - (b * b - c * c * y * y).sqrt()) / c;
    let (py, pz) = (y + s * l, s * m);
    let (ny, nz) = (-c * py, 1.0 - c * pz);
    let e = 1.0 / 1.6;
    let ci = l * ny + m * nz;
    let ct = (1.0 - e * e * (1.0 - ci * ci)).sqrt();
    let (dy, dz) = (e * l + (ct - e * ci) * ny, e * m + (ct - e * ci) * nz);
    let out = real_refract(
        c,
        1.0,
        1.6,
        Ray {
            height: y,
            slope: t,
        },
    )
    .unwrap();
    assert!(
        near(out.slope, dy / dz, 1e-10),
        "{} vs {}",
        out.slope,
        dy / dz
    );
}

#[test]
fn stop_shift_matches_the_shifted_ray_definition() {
    use ricemath_paraxial::seidel::stop_shift_seidel;
    let (a, ab, k, s4, e) = (0.7_f64, -0.35_f64, 1.3_f64, 0.21_f64, 0.45_f64);
    let sums = |a: f64, ab: f64| {
        let s3 = ab * ab * k;
        SeidelSums {
            spherical: a * a * k,
            coma: a * ab * k,
            astigmatism: s3,
            petzval: s4,
            distortion: (ab / a) * (s3 + s4),
        }
    };
    let before = sums(a, ab);
    // chief ray plus e times the marginal ray: ab' = ab + e a
    let want = sums(a, ab + e * a);
    let got = stop_shift_seidel(before, e).unwrap();
    assert!(near(got.spherical, want.spherical, 1e-12));
    assert!(near(got.coma, want.coma, 1e-12));
    assert!(near(got.astigmatism, want.astigmatism, 1e-12));
    assert!(near(got.petzval, want.petzval, 1e-12));
    assert!(near(got.distortion, want.distortion, 1e-12));
}
