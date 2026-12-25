//! Native fixture results for language-binding replay, with binary64 transport bits.
use core::error::Error;
use ricemath_paraxial::Float;
use ricemath_paraxial_wasm::{FUNCTION_NAMES, Fault, call};
use std::io::{self, Write};
type Failure = Box<dyn Error>;

fn numbers(text: &str) -> Result<Vec<f64>, Failure> {
    if text == "-" || text.is_empty() {
        return Ok(Vec::new());
    }
    text.split([';', ','])
        .filter(|v| !v.is_empty())
        .map(|v| v.parse().map_err(Into::into))
        .collect()
}
fn bits(values: &[f64]) -> String {
    if values.is_empty() {
        return "-".into();
    }
    values
        .iter()
        .map(|v| format!("{:016x}", v.to_bits()))
        .collect::<Vec<_>>()
        .join(";")
}
fn arguments(function: u32, cells: &[&str], column: usize) -> Result<Vec<f64>, Failure> {
    let input = cells.get(column).ok_or("missing arguments")?;
    let mut args = numbers(input)?;
    if function == 42 {
        args.extend(numbers(cells.get(2).ok_or("missing exponent")?)?);
    }
    if function == 45 {
        let groups = input
            .split(';')
            .map(numbers)
            .collect::<Result<Vec<_>, _>>()?;
        let mut encoded = vec![-1.0];
        for group in groups.iter().take(3) {
            encoded.push(f64::from(u32::try_from(group.len())?));
        }
        encoded.extend(args);
        args = encoded;
    }
    Ok(args)
}
fn replay<T: Float>(name: &str, text: &str, writer: &mut impl Write) -> Result<usize, Failure> {
    let mut count = 0;
    for (line_number, line) in text.lines().enumerate() {
        if line.starts_with('#') || line.starts_with("function\t") || line.is_empty() {
            continue;
        }
        let cells: Vec<_> = line.split('\t').collect();
        let function_name = *cells.first().ok_or("missing function")?;
        let function = u32::try_from(
            FUNCTION_NAMES
                .iter()
                .position(|n| n.to_bytes() == function_name.as_bytes())
                .ok_or_else(|| format!("unknown function {function_name}"))?,
        )?;
        let column =
            if name.contains("system_image") || name.contains("grin_power") || name == "modes" {
                1
            } else {
                2
            };
        let args = arguments(function, &cells, column)?;
        let error_column = if name.contains("system_image") { 2 } else { 3 };
        // The mode file has no error column: every row is a valid call.
        let expected = if name == "modes" {
            "-"
        } else {
            *cells.get(error_column).ok_or("missing error")?
        };
        let mut out = Vec::new();
        let (status, field) = match call::<T>(function, &args, &mut out) {
            Ok(()) if expected == "-" => (0, String::new()),
            Err(Fault::Core(fault)) if expected != "-" => {
                let detail = fault.detail();
                let field = String::from_utf8(
                    detail
                        .field
                        .iter()
                        .take_while(|c| **c != 0)
                        .map(|c| c.to_ne_bytes()[0])
                        .collect(),
                )?;
                let want = expected.strip_prefix("InvalidInput:").unwrap_or(expected);
                if (want == "NoValue" && detail.code & 255 != 2)
                    || (want != "NoValue" && (detail.code & 255 != 1 || field != want))
                {
                    return Err(format!(
                        "{name}:{} expected {expected}, got {fault:?}",
                        line_number + 1
                    )
                    .into());
                }
                (detail.code, field)
            }
            other => {
                return Err(format!(
                    "{name}:{} expected {expected}, got {other:?}",
                    line_number + 1
                )
                .into());
            }
        };
        writeln!(
            writer,
            "R\t{}\t{function}\t{name}:{}\t{}\t{}\t{status}\t{}",
            if T::MANTISSA_DIGITS == 53 {
                "f64"
            } else {
                "f32"
            },
            line_number + 1,
            bits(&args),
            bits(&out),
            if field.is_empty() { "-" } else { &field }
        )?;
        count += 1;
    }
    Ok(count)
}
/// Rows of tests/data/modes.tsv (no error column, no f32 file): the results come from the native call.
fn replay_modes<T: Float>(text: &str, writer: &mut impl Write) -> Result<usize, Failure> {
    let mut count = 0;
    for (line_number, line) in text.lines().enumerate() {
        if line.starts_with('#') || line.is_empty() {
            continue;
        }
        let cells: Vec<_> = line.split('\t').collect();
        let function_name = *cells.first().ok_or("missing function")?;
        let function = u32::try_from(
            FUNCTION_NAMES
                .iter()
                .position(|n| n.to_bytes() == function_name.as_bytes())
                .ok_or_else(|| format!("unknown function {function_name}"))?,
        )?;
        let args = numbers(cells.get(1).ok_or("missing arguments")?)?;
        let mut out = Vec::new();
        call::<T>(function, &args, &mut out)
            .map_err(|fault| format!("modes:{} {fault:?}", line_number + 1))?;
        writeln!(
            writer,
            "R\t{}\t{function}\tmodes:{}\t{}\t{}\t0\t-",
            if T::MANTISSA_DIGITS == 53 {
                "f64"
            } else {
                "f32"
            },
            line_number + 1,
            bits(&args),
            bits(&out)
        )?;
        count += 1;
    }
    Ok(count)
}
fn main() -> Result<(), Failure> {
    let mut writer = io::BufWriter::new(io::stdout().lock());
    let mut count = 0;
    macro_rules! files {
        ($dir:literal; $($name:literal),* $(,)?) => {$(
            count += replay::<f64>($name, include_str!(concat!("../../tests/", $dir, "/", $name, ".tsv")), &mut writer)?;
            count += replay::<f32>($name, include_str!(concat!("../../tests/", $dir, "/", $name, "_f32.tsv")), &mut writer)?;
        )*};
    }
    files!("fixtures"; "values");
    files!("data"; "chromatic", "grin_power", "m2_beam", "mode_matching", "real_ray",
        "round_trip", "system_image", "system_seidel", "thin_lens_seidel");
<<<<<<< HEAD
    // The mode file has one table for both widths: the module is compared with the native call.
    // Only the WebAssembly and Excel replays ask for it (`--modes`): the C library has no mode functions yet.
    if std::env::args().any(|a| a == "--modes") {
        let modes = include_str!("../../tests/data/modes.tsv");
        count += replay::<f64>("modes", modes, &mut writer)?;
        count += replay::<f32>("modes", modes, &mut writer)?;
    }
=======
    let modes = include_str!("../../tests/data/modes.tsv");
    count += replay_modes::<f64>(modes, &mut writer)?;
    count += replay_modes::<f32>(modes, &mut writer)?;
>>>>>>> c65baffb694e322a7e9d6bed750dd267b46d8b97
    writeln!(writer, "END {count}")?;
    writer.flush()?;
    Ok(())
}
