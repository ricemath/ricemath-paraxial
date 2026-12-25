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
export function fixtures(rows: string[][]): Map<string, string[]> {
  const source = new Map<string, string[]>();
  const names = new Set(rows.map((row) => `${row[1] ?? ""}:${(row[3] ?? "").split(":")[0] ?? ""}`));
  for (const key of names) {
    const [precision, stem] = key.split(":");
<<<<<<< HEAD
    // The mode reference file is shared by f64 and f32; it has no _f32 twin.
=======
    // The modes file has one table for both precisions (no modes_f32.tsv).
>>>>>>> c65baffb694e322a7e9d6bed750dd267b46d8b97
    const name = `${stem ?? ""}${precision === "f32" && stem !== "modes" ? "_f32" : ""}`;
    assert.match(name, /^[a-z0-9_]+$/);
    const folder = name.startsWith("values") ? "fixtures" : "data";
    const url = new URL(`../../../tests/${folder}/${name}.tsv`, import.meta.url);
    const lines = readFileSync(url, "utf8").split("\n");
    lines.forEach((line, index) => {
      if (line && !line.startsWith("#") && !line.startsWith("function\t"))
        source.set(`${precision ?? ""}:${stem ?? ""}:${String(index + 1)}`, line.split("\t"));
    });
  }
  return source;
}
export function results(): string[][] {
  const path = process.env.RICEMATH_PARAXIAL_RESULTS;
  assert.ok(path, "RICEMATH_PARAXIAL_RESULTS must name the native results file");
  const lines = readFileSync(path, "utf8").trimEnd().split("\n");
  const end = lines.pop();
  assert.match(end ?? "", /^END [1-9][0-9]*$/);
  assert.equal(lines.length, Number(end?.slice(4)));
  return lines.map((line) => {
    const cells = line.split("\t");
    assert.match(line, /^R	f(?:64|32)	[^	]+	[^	]+	[^	]+	[^	]+	[0-9]+	[^	]+$/);
    return cells;
  });
}
