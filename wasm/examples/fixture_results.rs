//! Check whether the numbered ABI can represent generated slice-length errors.
use ricemath_paraxial_wasm::call;

fn main() {
    let fixture = include_str!("../../tests/data/system_seidel.tsv");
    let row = fixture.lines().find(|line| line.contains("\tindices\t"))
        .unwrap_or_default();
    let cells: Vec<_> = row.split('\t').collect();
    let input = cells.get(2).copied().unwrap_or_default();
    let groups: Vec<_> = input.split(';').collect();
    let surfaces = groups.first().copied().unwrap_or_default().split(',')
        .filter(|v| !v.is_empty()).count();
    let mut arguments = vec![f64::from(u32::try_from(surfaces).unwrap_or_default())];
    arguments.extend(input.split([';', ',']).filter(|v| !v.is_empty())
        .filter_map(|v| v.parse::<f64>().ok()));
    let mut output = Vec::new();
    let result = call::<f64>(45, &arguments, &mut output);
    assert!(result.is_ok(), "expected fixture indices error, got {result:?}");
}
