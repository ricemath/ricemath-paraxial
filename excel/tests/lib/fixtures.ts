import assert from "node:assert/strict";
import { readFileSync } from "node:fs";

const view = new DataView(new ArrayBuffer(8));
export function bits(value: number): string {
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}
export function decode(text: string): number[] {
  if (text === "-") return [];
  return text.split(";").map((hex: string): number => {
    assert.match(hex, /^[0-9a-f]{16}$/);
    view.setBigUint64(0, BigInt(`0x${hex}`));
    return view.getFloat64(0);
  });
}
export function fixtures(): Map<string, string[]> {
  const rows = new Map<string, string[]>();
  for (const stem of [
    "values",
    "chromatic",
    "grin_power",
    "m2_beam",
    "mode_matching",
    "real_ray",
    "round_trip",
    "system_image",
    "system_seidel",
    "thin_lens_seidel",
  ]) {
    for (const suffix of ["", "_f32"]) {
      const name = `${stem}${suffix}`;
      const folder = stem === "values" ? "fixtures" : "data";
      const lines = readFileSync(
        new URL(`../../../tests/${folder}/${name}.tsv`, import.meta.url),
        "utf8",
      )
        .trimEnd()
        .split("\n");
      lines.forEach((line: string, index: number): void => {
        if (line && !line.startsWith("#") && !line.startsWith("function\t"))
          rows.set(`${name}:${index + 1}`, line.split("\t"));
      });
    }
  }
  return rows;
}
export function results(): string[][] {
  const path = process.env.RICEMATH_PARAXIAL_RESULTS;
  assert.ok(path, "RICEMATH_PARAXIAL_RESULTS must name the native results file");
  const lines = readFileSync(path, "utf8").trimEnd().split("\n");
  const end = lines.pop();
  assert.match(end ?? "", /^END [1-9][0-9]*$/);
  assert.equal(lines.length, Number(end?.slice(4)));
  return lines.map((line: string): string[] => {
    const cells = line.split("\t");
    assert.equal(cells.length, 8);
    assert.equal(cells[0], "R");
    assert.ok(cells[1] === "f64" || cells[1] === "f32");
    return cells;
  });
}
