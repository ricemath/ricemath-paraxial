//! Deterministic release evidence from the generated O and X fixture routes.
use core::error::Error as StdError;
use ricemath_paraxial::{
    Complex, Error, Float, Ray, RayMatrix, Waist, beam_radius, cardinal_points, cavity_waist,
    compose, curved_interface, curved_mirror, determinant, divergence_half_angle, g_parameter,
    gouy_phase, gouy_phase_one_pass, mirror_spot_radii, propagation, rayleigh_range, surface_seidel,
    system_matrix, thick_lens_focal_length, thick_lens_matrix, thin_lens, thin_lens_image,
    trace_ray, transform_q, waist_after_system, waist_from_beam, wavefront_curvature,
};
use std::{collections::BTreeMap, fs, io::{self, Write}, path::Path, process::ExitCode};

type Failure = Box<dyn StdError>;

fn field<T: Float>(v: &str, fields: &[(&str, T)]) -> Result<T, Failure> {
    fields.iter().find(|(name, _)| *name == v).map(|(_, value)| *value)
        .ok_or_else(|| format!("unknown result field {v}").into())
}

fn element<T: Float>(m: RayMatrix<T>, v: &str) -> Result<T, Failure> {
    field(v, &[("a", m.a), ("b", m.b), ("c", m.c), ("d", m.d)])
}

fn waist_field<T: Float>(w: Waist<T>, v: &str) -> Result<T, Failure> {
    field(v, &[("radius", w.radius), ("position", w.position)])
}

fn matrix<T: Float>(a: &[T]) -> Result<RayMatrix<T>, Failure> {
    match a {
        [a, b, c, d] => Ok(RayMatrix::new(*a, *b, *c, *d)),
        _ => Err("a matrix needs four elements".into()),
    }
}

fn call<T: Float>(f: &str, v: &str, args: &[T]) -> Result<T, Failure> {
    Ok(match (f, args) {
        ("propagation", [a]) => element(propagation(*a)?, v)?,
        ("thin_lens", [a]) => element(thin_lens(*a)?, v)?,
        ("curved_mirror", [a]) => element(curved_mirror(*a)?, v)?,
        ("curved_interface", [a, b, c]) => element(curved_interface(*a, *b, *c)?, v)?,
        ("compose", [a, b, c, d, e, f, g, h]) =>
            element(compose(RayMatrix::new(*a, *b, *c, *d), RayMatrix::new(*e, *f, *g, *h))?, v)?,
        ("system_matrix", a) => {
            let matrices = a.chunks(4).map(matrix).collect::<Result<Vec<_>, _>>()?;
            element(system_matrix(&matrices)?, v)?
        }
        ("determinant", [a, b, c, d]) => determinant(RayMatrix::new(*a, *b, *c, *d))?,
        ("trace_ray", [a, b, c, d, h, u]) => {
            let r = trace_ray(RayMatrix::new(*a, *b, *c, *d), Ray::new(*h, *u))?;
            field(v, &[("height", r.height), ("slope", r.slope)])?
        }
        ("rayleigh_range", [a, b, c]) => rayleigh_range(*a, *b, *c)?,
        ("beam_radius", [a, b, c]) => beam_radius(*a, *b, *c)?,
        ("wavefront_curvature", [a, b]) => wavefront_curvature(*a, *b)?,
        ("gouy_phase", [a, b]) => gouy_phase(*a, *b)?,
        ("divergence_half_angle", [a, b, c]) => divergence_half_angle(*a, *b, *c)?,
        ("waist_from_beam", [a, b, c, d]) => waist_field(waist_from_beam(*a, *b, *c, *d)?, v)?,
        ("transform_q", [a, b, c, d, re, im]) => {
            let z = transform_q(RayMatrix::new(*a, *b, *c, *d), Complex::new(*re, *im))?;
            field(v, &[("re", z.re), ("im", z.im)])?
        }
        ("waist_after_system", [a, b, c, d, r, p, w, n1, n2]) => waist_field(
            waist_after_system(RayMatrix::new(*a, *b, *c, *d), Waist::new(*r, *p), *w, *n1, *n2)?, v)?,
        ("g_parameter", [a, b]) => g_parameter(*a, *b)?,
        ("cavity_waist", [a, b, c, d]) => waist_field(cavity_waist(*a, *b, *c, *d)?, v)?,
        ("mirror_spot_radii", [a, b, c, d]) => {
            let (w1, w2) = mirror_spot_radii(*a, *b, *c, *d)?;
            field(v, &[("mirror_1", w1), ("mirror_2", w2)])?
        }
        ("gouy_phase_one_pass", [a, b, c]) => gouy_phase_one_pass(*a, *b, *c)?,
        ("thick_lens_matrix", [a, b, c, d, e]) => element(thick_lens_matrix(*a, *b, *c, *d, *e)?, v)?,
        ("thick_lens_focal_length", [a, b, c, d, e]) => thick_lens_focal_length(*a, *b, *c, *d, *e)?,
        ("thin_lens_image", [a, b]) => {
            let i = thin_lens_image(*a, *b)?;
            field(v, &[("distance", i.distance), ("magnification", i.magnification)])?
        }
        ("cardinal_points", [a, b, c, d, n1, n2]) => {
            let c = cardinal_points(RayMatrix::new(*a, *b, *c, *d), *n1, *n2)?;
            field(v, &[("power", c.power), ("front_focal_point", c.front_focal_point),
                ("back_focal_point", c.back_focal_point), ("front_principal_point", c.front_principal_point),
                ("back_principal_point", c.back_principal_point), ("front_nodal_point", c.front_nodal_point),
                ("back_nodal_point", c.back_nodal_point)])?
        }
        ("surface_seidel", [a, b, c, h, u, hc, uc]) => {
            let s = surface_seidel(*a, *b, *c, Ray::new(*h, *u), Ray::new(*hc, *uc))?;
            field(v, &[("spherical", s.spherical), ("coma", s.coma), ("astigmatism", s.astigmatism),
                ("petzval", s.petzval), ("distortion", s.distortion)])?
        }
        _ => return Err(format!("unknown function or wrong arguments: {f}").into()),
    })
}

#[derive(Default)]
struct Report { rows: usize, error_rows: usize, worst: f64, k: f64, x_rows: usize }

impl Report {
    fn check<T: Float>(&mut self, row: &str) -> Result<(), Failure> {
        let columns: Vec<_> = row.split(t).collect();
        let [f, v, args, error, o, _decimal, scale, k, x] = columns.as_slice() else {
            return Err("expected nine columns".into());
        };
        let args = if *args == "-" { Vec::new() } else {
            args.split(
