//! Deterministic release evidence from the generated O and X fixture routes.
use core::error::Error as StdError;
use ricemath_paraxial::{
    Complex, Error, Float, Ray, RayMatrix, Waist, beam_radius, cardinal_points, cavity_waist,
    compose, curved_interface, curved_mirror, determinant, divergence_half_angle, g_parameter,
    gouy_phase, gouy_phase_one_pass, mirror_spot_radii, propagation, rayleigh_range,
    surface_seidel, system_matrix, thick_lens_focal_length, thick_lens_matrix, thin_lens,
    thin_lens_image, trace_ray, transform_q, waist_after_system, waist_from_beam,
    wavefront_curvature,
};
use std::{
    collections::BTreeMap,
    fs,
    io::{self, Write},
    path::Path,
    process::ExitCode,
};

type Failure = Box<dyn StdError>;

fn field<T: Float>(v: &str, fields: &[(&str, T)]) -> Result<T, Failure> {
    fields
        .iter()
        .find(|(name, _)| *name == v)
        .map(|(_, value)| *value)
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
            waist_after_system(
                RayMatrix::new(*a, *b, *c, *d),
                Waist::new(*r, *p),
                *w,
                *n1,
                *n2,
            )?,
            v,
        )?,
        ("g_parameter", [a, b]) => g_parameter(*a, *b)?,
        ("cavity_waist", [a, b, c, d]) => waist_field(cavity_waist(*a, *b, *c, *d)?, v)?,
        ("mirror_spot_radii", [a, b, c, d]) => {
            let (w1, w2) = mirror_spot_radii(*a, *b, *c, *d)?;
            field(v, &[("mirror_1", w1), ("mirror_2", w2)])?
        }
        ("gouy_phase_one_pass", [a, b, c]) => gouy_phase_one_pass(*a, *b, *c)?,
        ("thick_lens_matrix", [a, b, c, d, e]) => {
            element(thick_lens_matrix(*a, *b, *c, *d, *e)?, v)?
        }
        ("thick_lens_focal_length", [a, b, c, d, e]) => {
            thick_lens_focal_length(*a, *b, *c, *d, *e)?
        }
        ("thin_lens_image", [a, b]) => {
            let i = thin_lens_image(*a, *b)?;
            field(
                v,
                &[("distance", i.distance), ("magnification", i.magnification)],
            )?
        }
        ("cardinal_points", [a, b, c, d, n1, n2]) => {
            let c = cardinal_points(RayMatrix::new(*a, *b, *c, *d), *n1, *n2)?;
            field(
                v,
                &[
                    ("power", c.power),
                    ("front_focal_point", c.front_focal_point),
                    ("back_focal_point", c.back_focal_point),
                    ("front_principal_point", c.front_principal_point),
                    ("back_principal_point", c.back_principal_point),
                    ("front_nodal_point", c.front_nodal_point),
                    ("back_nodal_point", c.back_nodal_point),
                ],
            )?
        }
        ("surface_seidel", [a, b, c, h, u, hc, uc]) => {
            let s = surface_seidel(*a, *b, *c, Ray::new(*h, *u), Ray::new(*hc, *uc))?;
            field(
                v,
                &[
                    ("spherical", s.spherical),
                    ("coma", s.coma),
                    ("astigmatism", s.astigmatism),
                    ("petzval", s.petzval),
                    ("distortion", s.distortion),
                ],
            )?
        }
        _ if f.ends_with("_batch") => return call_batch(f, args),
        _ => return call_matrix(f, v, args),
    })
}

fn call_batch<T: Float>(f: &str, args: &[T]) -> Result<T, Failure> {
    let [a, b, c] = args else {
        return Err("batch needs three arguments".into());
    };
    let mut out = [Ok(T::ZERO)];
    match f {
        "rayleigh_range_batch" => {
            ricemath_paraxial::rayleigh_range_batch(&[*a], &[*b], &[*c], &mut out)?;
        }
        "divergence_half_angle_batch" => {
            ricemath_paraxial::divergence_half_angle_batch(&[*a], &[*b], &[*c], &mut out)?;
        }
        _ => return Err(format!("unknown batch function: {f}").into()),
    }
    Ok(out[0]?)
}

fn call_matrix<T: Float>(f: &str, v: &str, args: &[T]) -> Result<T, Failure> {
    Ok(match (f, args) {
        ("propagation", [a]) => element(propagation(*a)?, v)?,
        ("thin_lens", [a]) => element(thin_lens(*a)?, v)?,
        ("curved_mirror", [a]) => element(curved_mirror(*a)?, v)?,
        ("curved_interface", [a, b, c]) => element(curved_interface(*a, *b, *c)?, v)?,
        ("compose", [a, b, c, d, e, f, g, h]) => element(
            compose(
                RayMatrix::new(*a, *b, *c, *d),
                RayMatrix::new(*e, *f, *g, *h),
            )?,
            v,
        )?,
        ("system_matrix", a) => {
            let matrices = a.chunks(4).map(matrix).collect::<Result<Vec<_>, _>>()?;
            element(system_matrix(&matrices)?, v)?
        }
        ("determinant", [a, b, c, d]) => determinant(RayMatrix::new(*a, *b, *c, *d))?,
        ("trace_ray", [a, b, c, d, h, u]) => {
            let r = trace_ray(RayMatrix::new(*a, *b, *c, *d), Ray::new(*h, *u))?;
            field(v, &[("height", r.height), ("slope", r.slope)])?
        }
        _ => return Err(format!("unknown function or wrong arguments: {f}").into()),
    })
}

#[derive(Default)]
struct Report {
    rows: usize,
    error_rows: usize,
    worst: f64,
    k: f64,
    x_rows: usize,
}

impl Report {
    fn check<T: Float>(&mut self, row: &str) -> Result<(), Failure> {
        let columns: Vec<_> = row.split('\t').collect();
        let [f, v, args, error, o, _decimal, scale, k, x] = columns.as_slice() else {
            return Err("expected nine columns".into());
        };
        let args = if *args == "-" {
            Vec::new()
        } else {
            args.split(';')
                .map(|s| s.parse::<f64>().map(T::from_f64))
                .collect::<Result<Vec<_>, _>>()?
        };
        self.rows += 1;
        let got = call(f, v, &args);
        if *error != "-" {
            self.error_rows += 1;
            let optical = got.as_ref().err().and_then(|e| e.downcast_ref::<Error>());
            let matches = match optical {
                Some(Error::InvalidInput { name, .. }) => {
                    error.strip_prefix("InvalidInput:") == Some(*name)
                }
                Some(Error::NoValue { .. }) => *error == "NoValue",
                _ => false,
            };
            return if matches {
                Ok(())
            } else {
                Err(format!("expected {error}, got {got:?}").into())
            };
        }
        let k = k.parse::<f64>()?;
        if !k.is_finite() || k <= 0.0 || (self.k > 0.0 && k.to_bits() != self.k.to_bits()) {
            return Err("invalid or inconsistent bound k".into());
        }
        self.k = k;
        let y = got?.to_f64();
        let o = o.parse::<f64>()?;
        let scale = scale.parse::<f64>()?;
        let unit = T::EPSILON.to_f64() * scale;
        let bound = k * unit;
        let delta = (y - o).abs();
        if !scale.is_finite() || scale < 0.0 || !y.is_finite() || !o.is_finite() || delta > bound {
            return Err(format!(
                "route O: got {y:e}, oracle {o:e}, error {delta:e}, bound {bound:e}"
            )
            .into());
        }
        if unit > 0.0 {
            self.worst = self.worst.max(delta / unit);
        }
        if *x != "-" {
            self.x_rows += 1;
            let x = x.parse::<f64>()?;
            if !x.is_finite() || (y - x).abs() > bound + (x - o).abs() {
                return Err(format!("route X: got {y:e}, x {x:e}").into());
            }
        }
        Ok(())
    }

    fn json(&self) -> String {
        format!(
            "{{\"error_rows\": {}, \"k\": {:.0}, \"rows\": {}, \"worst\": {:.3}, \"x_rows\": {}}}",
            self.error_rows, self.k, self.rows, self.worst, self.x_rows
        )
    }
}

fn replay<T: Float>(name: &str) -> Result<BTreeMap<String, Report>, Failure> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(name);
    let text = fs::read_to_string(path)?;
    let mut lines = text.lines().filter(|l| !l.starts_with('#'));
    if lines.next() != Some("function\tvariant\targs\terror\to\to_dec\tscale\tk\tx") {
        return Err(format!("{name}: unexpected fixture columns").into());
    }
    let mut reports = BTreeMap::<String, Report>::new();
    for (index, row) in lines.enumerate() {
        let function = row.split('\t').next().ok_or("missing function")?;
        reports
            .entry(function.to_owned())
            .or_default()
            .check::<T>(row)
            .map_err(|e| format!("{name}: data row {}: {row}\n{e}", index + 1))?;
    }
    for function in ["rayleigh_range", "divergence_half_angle"] {
        let mut report = Report::default();
        for row in text
            .lines()
            .filter(|r| r.starts_with(&format!("{function}\t")))
        {
            let batch_row = row.replacen(function, &format!("{function}_batch"), 1);
            report.check::<T>(&batch_row)?;
        }
        reports.insert(format!("{function}_batch"), report);
    }
    if reports.len() != 27 {
        return Err(format!("{name}: expected all 27 functions").into());
    }
    Ok(reports)
}

fn run() -> Result<(), Failure> {
    let single = replay::<f32>("values_f32.tsv")?;
    let double = replay::<f64>("values.tsv")?;
    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(out, "{{")?;
    for (index, (function, f32)) in single.iter().enumerate() {
        let f64 = double.get(function).ok_or("function sets differ")?;
        let comma = if index + 1 == single.len() { "" } else { "," };
        writeln!(
            out,
            "  \"{function}\": {{\"f32\": {}, \"f64\": {}}}{comma}",
            f32.json(),
            f64.json()
        )?;
    }
    writeln!(out, "}}")?;
    out.flush()?;
    Ok(())
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            let _ = writeln!(io::stderr().lock(), "{e}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Given a valid fixture, when its oracle changes, then replay rejects that row.
    #[test]
    fn changed_oracle_is_rejected() -> Result<(), Failure> {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/values.tsv");
        let text = fs::read_to_string(path)?;
        let row = text
            .lines()
            .find(|r| r.starts_with("propagation\ta\t"))
            .ok_or("missing propagation fixture")?;
        Report::default().check::<f64>(row)?;
        let mut changed: Vec<_> = row.split('\t').map(str::to_owned).collect();
        let oracle = changed.get_mut(4).ok_or("missing oracle column")?;
        *oracle = (oracle.parse::<f64>()? + 1.0).to_string();
        assert!(Report::default().check::<f64>(&changed.join("\t")).is_err());
        Ok(())
    }
}
