//! Concurrent C calls reproduce single-thread codes, output bits and caller-owned details.
use ricemath_paraxial::Float;
use ricemath_paraxial_capi::*;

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
fn compare_detail(actual: RmParaxialErrorDetail, expected: RmParaxialErrorDetail) {
    assert_eq!(actual, expected);
    assert_eq!(
        actual.expected_value.to_bits(),
        expected.expected_value.to_bits()
    );
    assert_eq!(actual.found_value.to_bits(), expected.found_value.to_bits());
}
macro_rules! precision {
    ($module:ident, $t:ty, $file:literal, $q:ident, $waist:ident, $system:ident) => {
        mod $module {
            use super::*;
            struct Row {
                function: &'static str,
                args: Vec<$t>,
                error: &'static str,
            }
            fn matrix(a: &[$t]) -> RmParaxialRayMatrix<$t> {
                RmParaxialRayMatrix {
                    a: *a.get(0).expect("argument"),
                    b: *a.get(1).expect("argument"),
                    c: *a.get(2).expect("argument"),
                    d: *a.get(3).expect("argument"),
                }
            }
            fn call(row: &Row) -> (i32, Vec<u64>, RmParaxialErrorDetail) {
                let mut actual = detail(85);
                let marker = <$t>::from_f64(-123.0);
                let a = &row.args;
                let (code, fields) = match row.function {
                    "transform_q" => {
                        let m = matrix(a);
                        let q = RmParaxialComplex {
                            re: *a.get(4).expect("argument"),
                            im: *a.get(5).expect("argument"),
                        };
                        let mut out = RmParaxialComplex {
                            re: marker,
                            im: marker,
                        };
                        // SAFETY: initialized inputs, output and detail are disjoint live locals.
                        let code = unsafe {
                            $q(&raw const m, &raw const q, &raw mut out, &raw mut actual)
                        };
                        (code, vec![out.re, out.im])
                    }
                    "cavity_waist" => {
                        let mut out = RmParaxialWaist {
                            radius: marker,
                            position: marker,
                        };
                        // SAFETY: output and detail are disjoint writable locals.
                        let code = unsafe {
                            $waist(
                                *a.get(0).expect("argument"),
                                *a.get(1).expect("argument"),
                                *a.get(2).expect("argument"),
                                *a.get(3).expect("argument"),
                                &raw mut out,
                                &raw mut actual,
                            )
                        };
                        (code, vec![out.radius, out.position])
                    }
                    "system_matrix" => {
                        let elements: Vec<_> = a.chunks_exact(4).map(matrix).collect();
                        let mut out = RmParaxialRayMatrix {
                            a: marker,
                            b: marker,
                            c: marker,
                            d: marker,
                        };
                        // SAFETY: the vector pointer is non-null even when empty; writable locals are disjoint.
                        let code = unsafe {
                            $system(
                                elements.as_ptr(),
                                elements.len(),
                                &raw mut out,
                                &raw mut actual,
                            )
                        };
                        (code, vec![out.a, out.b, out.c, out.d])
                    }
                    _ => unreachable!("reader restricts function names"),
                };
                (
                    code,
                    fields.into_iter().map(|v| u64::from(v.to_bits())).collect(),
                    actual,
                )
            }
            #[test]
            fn independent_threads() {
                let mut lines = include_str!($file)
                    .lines()
                    .filter(|line| !line.starts_with('#'));
                let columns: Vec<_> = lines.next().expect("header").split('\t').collect();
                let column = |name| columns.iter().position(|c| *c == name).expect("column");
                let [cf, ca, ce] = ["function", "args", "error"].map(column);
                let rows: Vec<_> = lines
                    .filter_map(|line| {
                        let fields: Vec<_> = line.split('\t').collect();
                        ["transform_q", "cavity_waist", "system_matrix"]
                            .contains(&fields[cf])
                            .then(|| Row {
                                function: fields[cf],
                                error: fields[ce],
                                args: if fields[ca] == "-" {
                                    Vec::new()
                                } else {
                                    fields[ca]
                                        .split(';')
                                        .map(|v| <$t>::from_f64(v.parse().expect("number")))
                                        .collect()
                                },
                            })
                    })
                    .collect();
                assert!(
                    rows.iter()
                        .any(|r| r.function == "cavity_waist" && r.error == "NoValue")
                );
                assert!(
                    rows.iter()
                        .any(|r| r.function == "system_matrix"
                            && r.error.starts_with("InvalidInput:"))
                );
                let expected: Vec<_> = rows.iter().map(call).collect();
                for (row, (code, _, actual)) in rows.iter().zip(&expected) {
                    assert_eq!(*code == 0, row.error == "-", "{}", row.function);
                    if *code == 0 {
                        compare_detail(*actual, detail(0));
                    }
                }
                let barrier = std::sync::Barrier::new(4);
                std::thread::scope(|scope| {
                    for thread in 0..4 {
                        let (rows, expected, barrier) = (&rows, &expected, &barrier);
                        scope.spawn(move || {
                            barrier.wait();
                            for round in 0..3 {
                                for offset in 0..rows.len() {
                                    let index = (thread * rows.len() / 4 + offset) % rows.len();
                                    let row = &rows[index];
                                    let actual = call(row);
                                    let expected = &expected[index];
                                    assert_eq!(
                                        actual.0, expected.0,
                                        "{} thread={thread} round={round} row={index}",
                                        row.function
                                    );
                                    assert_eq!(
                                        actual.1, expected.1,
                                        "{} thread={thread} round={round} row={index}",
                                        row.function
                                    );
                                    compare_detail(actual.2, expected.2);
                                }
                            }
                        });
                    }
                });
                eprintln!(
                    "{}: {} baseline rows, {} concurrent calls",
                    stringify!($module),
                    rows.len(),
                    rows.len() * 12
                );
            }
        }
    };
}
precision!(
    f64,
    f64,
    "../../tests/fixtures/values.tsv",
    rm_paraxial_transform_q,
    rm_paraxial_cavity_waist,
    rm_paraxial_system_matrix
);
precision!(
    f32,
    f32,
    "../../tests/fixtures/values_f32.tsv",
    rm_paraxial_transform_q_f32,
    rm_paraxial_cavity_waist_f32,
    rm_paraxial_system_matrix_f32
);
