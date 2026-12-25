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
    let batch = match f {
        "rayleigh_range_batch" => ricemath_paraxial::rayleigh_range_batch,
        "divergence_half_angle_batch" => ricemath_paraxial::divergence_half_angle_batch,
        _ => return Err(format!("unknown batch function: {f}").into()),
    };
    let [a, b, c] = args else {
        return Err("batch needs three arguments".into());
    };
    let mut out = [Ok(T::ZERO)];
    batch(&[*a], &[*b], &[*c], &mut out)?;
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

/// Splits a `;` list of numbers (`-` is none).
fn nums(s: &str) -> Result<Vec<f64>, Failure> {
    if s == "-" {
        return Ok(Vec::new());
    }
    Ok(s.split(';').map(str::parse).collect::<Result<_, _>>()?)
}

fn typed<T: Float>(s: &str) -> Result<Vec<T>, Failure> {
    Ok(nums(s)?.into_iter().map(T::from_f64).collect())
}

fn pick(v: &[f64], i: usize) -> Result<f64, Failure> {
    v.get(i)
        .or_else(|| v.first())
        .copied()
        .ok_or_else(|| "missing value".into())
}

fn data(name: &str) -> Result<String, Failure> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data")
        .join(name);
    Ok(fs::read_to_string(path)?)
}

type Rows<'a> = Vec<Vec<&'a str>>;

fn split(text: &str) -> Rows<'_> {
    text.lines()
        .filter(|l| !l.starts_with('#'))
        .map(|l| l.split('\t').collect())
        .collect()
}

fn cell<'a>(c: &[&'a str], i: usize) -> Result<&'a str, Failure> {
    c.get(i).copied().ok_or_else(|| "missing column".into())
}

impl Report {
    /// One row of a data file of `tests/data/`: the bound is `k * eps * scale` of each element.
    /// The key `k` of the entry is the largest `k` of its rows.
    fn row<T: Float>(
        &mut self,
        error: &str,
        got: Result<Vec<T>, Error>,
        (o, scale, k, x): (&[f64], &[f64], &[f64], &[f64]),
    ) -> Result<(), Failure> {
        self.rows += 1;
        if error != "-" {
            self.error_rows += 1;
            let matches = match &got {
                Err(Error::InvalidInput { name, .. }) => {
                    error.strip_prefix("InvalidInput:").unwrap_or(error) == *name
                }
                Err(Error::NoValue { .. }) => error == "NoValue",
                _ => false,
            };
            return if matches {
                Ok(())
            } else {
                Err(format!("expected {error}, got {got:?}").into())
            };
        }
        let y = got?;
        if y.len() != o.len() {
            return Err("result and oracle differ in length".into());
        }
        for (i, (y, o)) in y.iter().zip(o).enumerate() {
            let (y, scale, k) = (y.to_f64(), pick(scale, i)?, pick(k, i)?);
            let unit = T::EPSILON.to_f64() * scale;
            let bound = k * unit;
            let delta = (y - o).abs();
            if !(k >= 16.0 && scale.is_finite() && scale >= 0.0 && y.is_finite()) || delta > bound {
                return Err(
                    format!("got {y:e}, oracle {o:e}, error {delta:e}, bound {bound:e}").into(),
                );
            }
            self.k = self.k.max(k);
            if unit > 0.0 {
                self.worst = self.worst.max(delta / unit);
            }
            if !x.is_empty() {
                let x = pick(x, i)?;
                if !x.is_finite() || (y - x).abs() > bound + (x - o).abs() {
                    return Err(format!("route X: got {y:e}, x {x:e}").into());
                }
            }
        }
        if !x.is_empty() {
            self.x_rows += 1;
        }
        Ok(())
    }
}

fn entry<'a>(m: &'a mut BTreeMap<String, Report>, f: &str) -> &'a mut Report {
    m.entry(f.to_owned()).or_default()
}

fn note<T>(r: Result<T, Failure>, file: &str, line: &[&str]) -> Result<T, Failure> {
    r.map_err(|e| format!("{file}: {}\n{e}", line.join("\t")).into())
}

type Call<T> = dyn Fn(&str, &str, &str, &[T]) -> Result<Vec<T>, Error>;

/// The nine-column files `function variant args error o o_dec scale k x`.
fn nine<T: Float>(
    file: &str,
    out: &mut BTreeMap<String, Report>,
    call: &Call<T>,
) -> Result<(), Failure> {
    let text = data(file)?;
    for c in split(&text) {
        let one = |i| -> Result<Vec<f64>, Failure> { nums(cell(&c, i)?) };
        let mut step = || -> Result<(), Failure> {
            let (f, v, args) = (cell(&c, 0)?, cell(&c, 1)?, cell(&c, 2)?);
            let got = call(f, v, args, &typed::<T>(args)?);
            entry(out, f).row(cell(&c, 3)?, got, (&one(4)?, &one(6)?, &one(7)?, &one(8)?))
        };
        note(step(), file, &c)?;
    }
    Ok(())
}

fn field_of<T: Float>(v: &str, f: &[(&str, T)]) -> Result<Vec<T>, Error> {
    f.iter()
        .find(|(n, _)| *n == v)
        .map(|(_, x)| vec![*x])
        .ok_or(Error::NoValue { reason: "variant" })
}

fn bad<T>() -> Result<T, Error> {
    Err(Error::NoValue {
        reason: "arguments",
    })
}

fn sums<T: Copy>(a: &[T]) -> Option<ricemath_paraxial::SeidelSums<T>> {
    match a {
        [spherical, coma, astigmatism, petzval, distortion] => {
            Some(ricemath_paraxial::SeidelSums {
                spherical: *spherical,
                coma: *coma,
                astigmatism: *astigmatism,
                petzval: *petzval,
                distortion: *distortion,
            })
        }
        _ => None,
    }
}

fn seidel_fields<T: Float>(v: &str, s: ricemath_paraxial::SeidelSums<T>) -> Result<Vec<T>, Error> {
    field_of(
        v,
        &[
            ("spherical", s.spherical),
            ("coma", s.coma),
            ("astigmatism", s.astigmatism),
            ("petzval", s.petzval),
            ("distortion", s.distortion),
        ],
    )
}

fn groups<T: Float>(args: &str) -> Result<Vec<Vec<T>>, Failure> {
    args.split(';')
        .map(|g| {
            g.split(',')
                .filter(|x| !x.is_empty())
                .map(|x| Ok(T::from_f64(x.parse()?)))
                .collect()
        })
        .collect()
}

fn one<T>(r: Result<T, Error>) -> Result<Vec<T>, Error> {
    r.map(|v| vec![v])
}

fn m4<T: Float>(a: &[T]) -> Result<RayMatrix<T>, Error> {
    match a {
        [a, b, c, d] => Ok(RayMatrix::new(*a, *b, *c, *d)),
        _ => bad(),
    }
}

/// The orders `c` and `d` of the fourth and third argument of a row.
fn order(s: &str) -> Result<(u32, i32), Failure> {
    let a: Vec<&str> = s.split(';').collect();
    Ok((a.get(2).ok_or("c")?.parse()?, a.get(3).ok_or("d")?.parse()?))
}

fn part_matching<T: Float>(
    suffix: &str,
    out: &mut BTreeMap<String, Report>,
) -> Result<(), Failure> {
    use ricemath_paraxial::{beam, cardinal};
    let file = |stem: &str| format!("{stem}{suffix}.tsv");
    // mode_matching: `function variant args error oracle scale k x`
    let text = data(&file("mode_matching"))?;
    for c in split(&text) {
        let mut step = || -> Result<(), Failure> {
            let (f, a) = (cell(&c, 0)?, typed::<T>(cell(&c, 2)?)?);
            let (mut o, mut s) = (nums(cell(&c, 4)?)?, nums(cell(&c, 5)?)?);
            let mut x = nums(cell(&c, 7)?)?;
            let got = match (f, a.as_slice()) {
                ("mode_overlap", [r, i, s2, j]) => {
                    o.truncate(1);
                    s.truncate(1);
                    x.truncate(1);
                    one(beam::mode_overlap(
                        Complex::new(*r, *i),
                        Complex::new(*s2, *j),
                    ))
                }
                ("mode_matching_distances", [a, b, c, d, e]) => {
                    x.clear();
                    beam::mode_matching_distances(*a, *b, *c, *d, *e).map(|(p, q)| vec![p, q])
                }
                _ => return Err("unknown mode_matching row".into()),
            };
            entry(out, f).row(cell(&c, 3)?, got, (&o, &s, &nums(cell(&c, 6)?)?, &x))
        };
        note(step(), "mode_matching", &c)?;
    }

    // system_image: `function args error o scale k x`
    let text = data(&file("system_image"))?;
    for c in split(&text) {
        let mut step = || -> Result<(), Failure> {
            let (f, a) = (cell(&c, 0)?, typed::<T>(cell(&c, 1)?)?);
            let got = match (f, a.as_slice()) {
                ("system_image", [a, b, c, d, s]) => {
                    cardinal::system_image(RayMatrix::new(*a, *b, *c, *d), *s)
                        .map(|v| vec![v.distance, v.magnification])
                }
                ("matrix_from_cardinal", [p, h, k, n, q]) => {
                    cardinal::matrix_from_cardinal(*p, *h, *k, *n, *q)
                        .map(|v| vec![v.a, v.b, v.c, v.d])
                }
                _ => return Err("unknown system_image row".into()),
            };
            entry(out, f).row(
                cell(&c, 2)?,
                got,
                (
                    &nums(cell(&c, 3)?)?,
                    &nums(cell(&c, 4)?)?,
                    &nums(cell(&c, 5)?)?,
                    &nums(cell(&c, 6)?)?,
                ),
            )
        };
        note(step(), "system_image", &c)?;
    }

    Ok(())
}

fn part_matrix<T: Float>(suffix: &str, out: &mut BTreeMap<String, Report>) -> Result<(), Failure> {
    use ricemath_paraxial::matrix as mx;
    let file = |stem: &str| format!("{stem}{suffix}.tsv");
    // grin_power: `function args exponent error oracle scale k cross`
    let text = data(&file("grin_power"))?;
    for c in split(&text) {
        let mut step = || -> Result<(), Failure> {
            let (f, a) = (cell(&c, 0)?, typed::<T>(cell(&c, 1)?)?);
            let got = match (f, a.as_slice()) {
                ("grin_medium", [l, g]) => {
                    mx::grin_medium(*l, *g).map(|m| vec![m.a, m.b, m.c, m.d])
                }
                ("matrix_power", [_, _, _, _]) => mx::matrix_power(m4(&a)?, cell(&c, 2)?.parse()?)
                    .map(|m| vec![m.a, m.b, m.c, m.d]),
                _ => return Err("unknown grin_power row".into()),
            };
            entry(out, f).row(
                cell(&c, 3)?,
                got,
                (
                    &nums(cell(&c, 4)?)?,
                    &nums(cell(&c, 5)?)?,
                    &nums(cell(&c, 6)?)?,
                    &nums(cell(&c, 7)?)?,
                ),
            )
        };
        note(step(), "grin_power", &c)?;
    }

    nine::<T>(&file("real_ray"), out, &|f, v, _, a| match (f, a) {
        ("real_transfer", [d, y, t]) => {
            mx::real_transfer(*d, Ray::new(*y, *t)).map(|r| vec![r.height])
        }
        ("real_refract", [c, n1, n2, y, t]) => mx::real_refract(*c, *n1, *n2, Ray::new(*y, *t))
            .map(|r| {
                vec![if v.ends_with(".height") {
                    r.height
                } else {
                    r.slope
                }]
            }),
        _ => bad(),
    })?;

    Ok(())
}

fn part_cavity_gauss<T: Float>(
    suffix: &str,
    out: &mut BTreeMap<String, Report>,
) -> Result<(), Failure> {
    use ricemath_paraxial::{cavity, gaussian};
    let file = |stem: &str| format!("{stem}{suffix}.tsv");
    nine::<T>(&file("round_trip"), out, &|f, v, _, a| match (f, a) {
        ("round_trip_q", [..]) if a.len() == 4 => cavity::round_trip_q(m4(a)?).map(|q| {
            vec![if v.rsplit('.').next() == Some("re") {
                q.re
            } else {
                q.im
            }]
        }),
        ("round_trip_gouy", [..]) if a.len() == 4 => one(cavity::round_trip_gouy(m4(a)?)),
        ("round_trip_stability", [..]) if a.len() == 4 => one(cavity::round_trip_stability(m4(a)?)),
        _ => bad(),
    })?;

    nine::<T>(&file("m2_beam"), out, &|f, _, raw, a| {
        let (c, d) = order(raw).unwrap_or((0, 0));
        match (f, a) {
            ("rayleigh_range_m2", [a, b, c, d]) => one(gaussian::rayleigh_range_m2(*a, *b, *c, *d)),
            ("divergence_half_angle_m2", [a, b, c, d]) => {
                one(gaussian::divergence_half_angle_m2(*a, *b, *c, *d))
            }
            ("gouy_phase_hermite_gauss", [a, b, ..]) => {
                let Ok(d) = u32::try_from(d) else {
                    return bad();
                };
                one(gaussian::gouy_phase_hermite_gauss(*a, *b, c, d))
            }
            ("gouy_phase_laguerre_gauss", [a, b, ..]) => {
                one(gaussian::gouy_phase_laguerre_gauss(*a, *b, c, d))
            }
            _ => bad(),
        }
    })?;

    Ok(())
}

fn part_lens<T: Float>(suffix: &str, out: &mut BTreeMap<String, Report>) -> Result<(), Failure> {
    use ricemath_paraxial::lens;
    let file = |stem: &str| format!("{stem}{suffix}.tsv");
    nine::<T>(&file("chromatic"), out, &|f, v, _, a| match (f, a) {
        ("abbe_number", [d, f, c]) => one(lens::abbe_number(*d, *f, *c)),
        ("partial_dispersion", [s, l, f, c]) => one(lens::partial_dispersion(*s, *l, *f, *c)),
        ("axial_colour", [f, v]) => one(lens::axial_colour(*f, *v)),
        ("achromat_powers", [p, v2, w]) => {
            lens::achromat_powers(*p, *v2, *w).map(|(a, b)| vec![if v == "1" { a } else { b }])
        }
        ("secondary_spectrum", [f, p, v, q, w]) => {
            one(lens::secondary_spectrum(*f, *p, *v, *q, *w))
        }
        _ => bad(),
    })?;

    Ok(())
}

fn part_seidel<T: Float>(suffix: &str, out: &mut BTreeMap<String, Report>) -> Result<(), Failure> {
    use ricemath_paraxial::seidel;
    let file = |stem: &str| format!("{stem}{suffix}.tsv");
    nine::<T>(&file("thin_lens_seidel"), out, &|f, v, _, a| match (f, a) {
        ("best_form_shape", [n, y]) => one(seidel::best_form_shape(*n, *y)),
        ("thin_lens_seidel", [p, n, x, y, h, l]) => {
            seidel::thin_lens_seidel(*p, *n, *x, *y, *h, *l).and_then(|s| seidel_fields(v, s))
        }
        _ => bad(),
    })?;

    // system_seidel and stop_shift_seidel: the arguments are groups
    let name = file("system_seidel");
    let text = data(&name)?;
    for c in split(&text) {
        let mut step = || -> Result<(), Failure> {
            let (f, v) = (cell(&c, 0)?, cell(&c, 1)?);
            let a = groups::<T>(cell(&c, 2)?)?;
            let hand = |i: usize| -> Result<Ray<T>, Failure> {
                match a.get(i).map(Vec::as_slice) {
                    Some([h, u]) => Ok(Ray::new(*h, *u)),
                    _ => Err("a ray needs two numbers".into()),
                }
            };
            let got = match (f, a.as_slice()) {
                ("system_seidel", [cv, n, t, _, _]) => {
                    seidel::system_seidel(cv, n, t, hand(3)?, hand(4)?)
                        .and_then(|s| seidel_fields(v, s))
                }
                ("stop_shift_seidel", [s, e]) => match (sums(s), e.first()) {
                    (Some(s), Some(e)) => {
                        seidel::stop_shift_seidel(s, *e).and_then(|s| seidel_fields(v, s))
                    }
                    _ => bad(),
                },
                _ => return Err("unknown system_seidel row".into()),
            };
            entry(out, f).row(
                cell(&c, 3)?,
                got,
                (
                    &nums(cell(&c, 4)?)?,
                    &nums(cell(&c, 6)?)?,
                    &nums(cell(&c, 7)?)?,
                    &nums(cell(&c, 8)?)?,
                ),
            )
        };
        note(step(), &name, &c)?;
    }
    Ok(())
}

/// The functions whose reference rows are in `tests/data/`.
fn more<T: Float>(suffix: &str) -> Result<BTreeMap<String, Report>, Failure> {
    let mut out = BTreeMap::new();
    part_matching::<T>(suffix, &mut out)?;
    part_matrix::<T>(suffix, &mut out)?;
    part_cavity_gauss::<T>(suffix, &mut out)?;
    part_lens::<T>(suffix, &mut out)?;
    part_seidel::<T>(suffix, &mut out)?;
    Ok(out)
}

/// The mode amplitudes: one `f64` file, `function args re im re_dec im_dec scale`, the bound
/// is 256 eps scale for each part (the bound of `tests/modes.rs`).
fn modes() -> Result<BTreeMap<String, Report>, Failure> {
    use ricemath_paraxial::modes as md;
    let text = data("modes.tsv")?;
    let mut out = BTreeMap::<String, Report>::new();
    for c in split(&text) {
        let mut step = || -> Result<(), Failure> {
            let (f, a) = (cell(&c, 0)?, nums(cell(&c, 1)?)?);
            let ord = |i: usize| -> Result<(u32, i32), Failure> {
                let v = format!("{}", pick(&a, i)?);
                Ok((v.parse().unwrap_or(0), v.parse().unwrap_or(0)))
            };
            let (l, lag) = (ord(0)?, ord(0)?);
            let (m, ml) = (ord(1)?, ord(1)?);
            let g = |i: usize| a.get(i).copied().ok_or("missing argument");
            let got = match f {
                "hermite_gauss_amplitude" => {
                    md::hermite_gauss_amplitude(l.0, m.0, g(2)?, g(3)?, g(4)?, g(5)?, g(6)?, g(7)?)
                }
                "laguerre_gauss_amplitude" => md::laguerre_gauss_amplitude(
                    lag.0,
                    ml.1,
                    g(2)?,
                    g(3)?,
                    g(4)?,
                    g(5)?,
                    g(6)?,
                    g(7)?,
                ),
                "hermite_gauss_intensity" => {
                    md::hermite_gauss_intensity(l.0, m.0, g(2)?, g(3)?, g(4)?, g(5)?, g(6)?, g(7)?)
                        .map(|v| (v, 0.0))
                }
                "laguerre_gauss_intensity" => md::laguerre_gauss_intensity(
                    lag.0,
                    ml.1,
                    g(2)?,
                    g(3)?,
                    g(4)?,
                    g(5)?,
                    g(6)?,
                    g(7)?,
                )
                .map(|v| (v, 0.0)),
                "elliptical_gauss_amplitude" => md::elliptical_gauss_amplitude(
                    g(0)?,
                    g(1)?,
                    g(2)?,
                    g(3)?,
                    g(4)?,
                    g(5)?,
                    g(6)?,
                    g(7)?,
                    g(8)?,
                ),
                _ => return Err("unknown modes row".into()),
            }?;
            let o = [cell(&c, 2)?.parse::<f64>()?, cell(&c, 3)?.parse::<f64>()?];
            let scale = cell(&c, 6)?.parse::<f64>()?;
            entry(&mut out, f).row::<f64>(
                "-",
                Ok(vec![got.0, got.1]),
                (&o, &[scale], &[256.0], &[]),
            )
        };
        note(step(), "modes.tsv", &c)?;
    }
    Ok(out)
}

fn run() -> Result<(), Failure> {
    let mut single = replay::<f32>("values_f32.tsv")?;
    let mut double = replay::<f64>("values.tsv")?;
    single.extend(more::<f32>("_f32")?);
    double.extend(more::<f64>("")?);
    double.extend(modes()?);
    let mut out = io::BufWriter::new(io::stdout().lock());
    writeln!(out, "{{")?;
    for (index, (function, f64)) in double.iter().enumerate() {
        let comma = if index + 1 == double.len() { "" } else { "," };
        match single.get(function) {
            Some(f32) => writeln!(
                out,
                "  \"{function}\": {{\"f32\": {}, \"f64\": {}}}{comma}",
                f32.json(),
                f64.json()
            )?,
            None => writeln!(out, "  \"{function}\": {{\"f64\": {}}}{comma}", f64.json())?,
        }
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
