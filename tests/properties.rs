//! Property tests with a fixed seed: laws, symmetry and round trips. A failure gives the seed case.

use ricemath_paraxial::batch::{divergence_half_angle_batch, rayleigh_range_batch};
use ricemath_paraxial::lens::{abbe_number, thick_lens_focal_length};
use ricemath_paraxial::modes::{hermite_gauss_amplitude, hermite_gauss_intensity};
use ricemath_paraxial::seidel::stop_shift_seidel;
use ricemath_paraxial::{
    Complex, Ray, RayMatrix, SeidelSums, beam::*, cardinal::*, cavity::*, gaussian::*, matrix::*,
};

const CASES: u32 = 2000;

/// A single function of the library is documented to 16 times `f64::EPSILON`.
const SINGLE: f64 = 16.0 * f64::EPSILON;
/// A law that chains up to about ten such functions: 256 times `f64::EPSILON`.
const CHAIN: f64 = 256.0 * f64::EPSILON;

/// The xorshift64 generator. Each test has its own fixed seed.
struct Random(u64);

impl Random {
    /// A number in `low..high`.
    fn number(&mut self, low: f64, high: f64) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        let top = u32::try_from(self.0 >> 32).unwrap();
        low + (high - low) * f64::from(top) / 4_294_967_296.0
    }
}

/// Runs a law with `N` random numbers in the given limits.
fn law<const N: usize>(seed: u64, limits: [(f64, f64); N], check: impl Fn([f64; N])) {
    let mut random = Random(seed);
    for _ in 0..CASES {
        check(limits.map(|(low, high)| random.number(low, high)));
    }
}

fn close(what: &str, got: f64, want: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * want.abs(),
        "{what}: {got:e}, not {want:e}"
    );
}

/// A tolerance relative to a scale, for a result that may be near 0.
fn near(what: &str, got: f64, want: f64, scale: f64, tolerance: f64) {
    assert!(
        (got - want).abs() <= tolerance * scale,
        "{what}: {got:e}, not {want:e}"
    );
}

#[test]
fn rayleigh_range_scales_with_the_square_of_the_waist() {
    law(
        1,
        [(1e-4, 1e-2), (3e-7, 2e-6), (1.0, 2.0), (1.5, 4.0)],
        |[w, l, n, k]| {
            let base = rayleigh_range(w, l, n).unwrap();
            let scaled = rayleigh_range(k * w, l, n).unwrap();
            close("scale", scaled, k * k * base, CHAIN);
        },
    );
}

#[test]
fn divergence_times_rayleigh_range_is_the_waist() {
    law(2, [(1e-4, 1e-2), (3e-7, 2e-6), (1.0, 2.0)], |[w, l, n]| {
        let product = rayleigh_range(w, l, n).unwrap() * divergence_half_angle(w, l, n).unwrap();
        close("theta zR", product, w, CHAIN);
    });
}

#[test]
fn beam_radius_is_even_and_gouy_phase_is_odd_in_z() {
    law(3, [(1e-4, 1e-2), (0.1, 5.0), (0.0, 20.0)], |[w, zr, z]| {
        let plus = beam_radius(w, zr, z).unwrap();
        close("radius", beam_radius(w, zr, -z).unwrap(), plus, SINGLE);
        assert!(plus >= w);
        let phase = gouy_phase(zr, z).unwrap();
        assert_eq!(gouy_phase(zr, -z).unwrap().to_bits(), (-phase).to_bits());
        assert!(phase.abs() < core::f64::consts::FRAC_PI_2);
        assert_eq!(
            wavefront_curvature(zr, -z).unwrap().to_bits(),
            (-wavefront_curvature(zr, z).unwrap()).to_bits()
        );
    });
}

#[test]
fn waist_from_beam_inverts_beam_radius_and_curvature() {
    law(
        4,
        [(1e-4, 1e-2), (3e-7, 2e-6), (1.0, 2.0), (0.1, 5.0)],
        |[w, l, n, f]| {
            let zr = rayleigh_range(w, l, n).unwrap();
            let z = f * zr;
            let radius = beam_radius(w, zr, z).unwrap();
            let curvature = wavefront_curvature(zr, z).unwrap();
            let waist = waist_from_beam(radius, curvature, l, n).unwrap();
            close("waist radius", waist.radius, w, 1e-9);
            near("waist position", waist.position, -z, zr, 1e-9);
        },
    );
}

#[test]
fn batch_is_the_scalar_function_bit_for_bit() {
    law(5, [(1e-4, 1e-2), (3e-7, 2e-6), (1.0, 2.0)], |[w, l, n]| {
        let mut out = [Ok(0.0); 1];
        rayleigh_range_batch(&[w], &[l], &[n], &mut out).unwrap();
        assert_eq!(
            out[0].unwrap().to_bits(),
            rayleigh_range(w, l, n).unwrap().to_bits()
        );
        divergence_half_angle_batch(&[w], &[l], &[n], &mut out).unwrap();
        assert_eq!(
            out[0].unwrap().to_bits(),
            divergence_half_angle(w, l, n).unwrap().to_bits()
        );
    });
}

#[test]
fn free_propagation_adds_distances_and_determinant_is_a_product() {
    law(6, [(-2.0, 2.0), (-2.0, 2.0)], |[a, b]| {
        let both = compose(propagation(b).unwrap(), propagation(a).unwrap()).unwrap();
        let one = propagation(a + b).unwrap();
        near("B", both.b, one.b, 1.0, SINGLE);
        assert_eq!(both.a.to_bits(), 1.0_f64.to_bits());
        let lens = thin_lens(1.0 + a.abs()).unwrap();
        let det = determinant(compose(lens, propagation(b).unwrap()).unwrap()).unwrap();
        near("det", det, 1.0, 1.0, SINGLE);
    });
}

#[test]
fn matrix_power_two_is_the_product_with_itself() {
    law(7, [(0.5, 1.5), (-1.0, 1.0), (-1.0, 1.0)], |[a, b, c]| {
        let m = RayMatrix::new(a, b, c, (1.0 + b * c) / a);
        let square = matrix_power(m, 2).unwrap();
        let product = compose(m, m).unwrap();
        for (x, y) in [
            (square.a, product.a),
            (square.b, product.b),
            (square.c, product.c),
            (square.d, product.d),
        ] {
            near("power", x, y, 4.0, CHAIN);
        }
        let zero = matrix_power(m, 0).unwrap();
        assert_eq!(zero, RayMatrix::identity());
    });
}

#[test]
fn a_system_matrix_applies_the_first_element_first() {
    law(8, [(0.05, 1.0), (0.05, 1.0), (0.1, 2.0)], |[d, f, h]| {
        let elements = [propagation(d).unwrap(), thin_lens(f).unwrap()];
        let system = system_matrix(&elements).unwrap();
        let by_hand = compose(elements[1], elements[0]).unwrap();
        assert_eq!(system, by_hand);
        let ray = trace_ray(system, Ray::new(h, 0.0)).unwrap();
        near("height", ray.height, h, h, SINGLE);
        near("slope", ray.slope, -h / f, h / f, SINGLE);
    });
}

#[test]
fn the_beam_parameter_law_has_identity_and_symmetric_overlap() {
    law(
        9,
        [(-1.0, 1.0), (0.1, 2.0), (-1.0, 1.0), (0.1, 2.0)],
        |[a, b, c, d]| {
            let (p, q) = (Complex::new(a, b), Complex::new(c, d));
            let same = transform_q(RayMatrix::identity(), p).unwrap();
            near("re", same.re, p.re, 2.0, SINGLE);
            near("im", same.im, p.im, 2.0, SINGLE);
            close("one", mode_overlap(p, p).unwrap(), 1.0, SINGLE);
            let forward = mode_overlap(p, q).unwrap();
            close("symmetry", mode_overlap(q, p).unwrap(), forward, SINGLE);
            assert!((0.0..=1.0).contains(&forward));
        },
    );
}

#[test]
fn a_thin_lens_has_the_power_one_over_f() {
    law(10, [(0.01, 5.0)], |[f]| {
        let points = cardinal_points(thin_lens(f).unwrap(), 1.0, 1.0).unwrap();
        close("power", points.power, 1.0 / f, CHAIN);
    });
}

#[test]
fn the_lensmaker_equation_holds_for_zero_thickness() {
    law(11, [(-5.0, 5.0), (-5.0, 5.0), (1.2, 2.2)], |[c1, c2, n]| {
        if (c1 - c2).abs() < 0.1 {
            return;
        }
        let f = thick_lens_focal_length(c1, c2, 0.0, n, 1.0).unwrap();
        close("1/f", 1.0 / f, (n - 1.0) * (c1 - c2), CHAIN);
    });
}

#[test]
fn the_abbe_number_follows_its_definition() {
    law(
        12,
        [(1.4, 1.9), (0.005, 0.02), (0.001, 0.004)],
        |[d, df, fc]| {
            let (f, c) = (d + df * 0.4, d - fc);
            close(
                "abbe",
                abbe_number(d, f, c).unwrap(),
                (d - 1.0) / (f - c),
                CHAIN,
            );
        },
    );
}

#[test]
fn the_cavity_g_parameter_and_mirror_swap() {
    law(
        13,
        [(0.1, 2.0), (-0.5, 0.5), (-0.5, 0.5), (5e-7, 2e-6)],
        |[length, c1, c2, w]| {
            close(
                "g",
                g_parameter(length, c1).unwrap(),
                1.0 - length * c1,
                CHAIN,
            );
            let g_product = (1.0 - length * c1) * (1.0 - length * c2);
            if g_product <= 0.05 || g_product >= 0.95 {
                return;
            }
            let (a, b) = mirror_spot_radii(length, c1, c2, w).unwrap();
            let (d, e) = mirror_spot_radii(length, c2, c1, w).unwrap();
            close("swap one", a, e, CHAIN);
            close("swap two", b, d, CHAIN);
            let gouy = gouy_phase_one_pass(length, c1, c2).unwrap();
            assert!(gouy > 0.0 && gouy < core::f64::consts::PI);
            close(
                "gouy swap",
                gouy_phase_one_pass(length, c2, c1).unwrap(),
                gouy,
                CHAIN,
            );
        },
    );
}

#[test]
fn the_round_trip_stability_is_half_the_trace() {
    law(14, [(0.5, 1.5), (-1.0, 1.0), (-1.0, 1.0)], |[a, b, c]| {
        let d = (1.0 + b * c) / a;
        let m = RayMatrix::new(a, b, c, d);
        if f64::midpoint(a, d).abs() >= 0.99 {
            return; // an unstable or marginal round trip has no mode
        }
        near(
            "stability",
            round_trip_stability(m).unwrap(),
            f64::midpoint(a, d),
            2.0,
            CHAIN,
        );
    });
}

#[test]
fn hermite_gauss_intensity_is_the_squared_amplitude_and_even() {
    law(
        15,
        [(-2e-3, 2e-3), (-2e-3, 2e-3), (-0.5, 0.5)],
        |[x, y, z]| {
            let (re, im) = hermite_gauss_amplitude(1, 2, x, y, z, 1e-3, 1e-6, 1.0).unwrap();
            let intensity = hermite_gauss_intensity(1, 2, x, y, z, 1e-3, 1e-6, 1.0).unwrap();
            near("intensity", intensity, re * re + im * im, intensity, CHAIN);
            let mirrored = hermite_gauss_intensity(1, 2, -x, -y, z, 1e-3, 1e-6, 1.0).unwrap();
            near("parity", mirrored, intensity, intensity, 1e-9);
        },
    );
}

#[test]
fn a_stop_shift_of_zero_changes_no_sum() {
    law(
        16,
        [
            (-3.0, 3.0),
            (-3.0, 3.0),
            (-3.0, 3.0),
            (-3.0, 3.0),
            (-3.0, 3.0),
        ],
        |[a, b, c, d, e]| {
            let sums = SeidelSums {
                spherical: a,
                coma: b,
                astigmatism: c,
                petzval: d,
                distortion: e,
            };
            assert_eq!(stop_shift_seidel(sums, 0.0).unwrap(), sums);
        },
    );
}
