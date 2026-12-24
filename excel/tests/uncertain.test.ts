// Given the reference table, when the _U functions run, then value and std_dev agree with it.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/paraxial.js";
import { setEngine, setErrorFactory } from "../src/engine.ts";
import * as plain from "../src/functions.ts";
import * as measured from "../src/functions_u.ts";

type Argument = number | number[][];
type Binding = (...args: Argument[]) => (number | string)[][] | number | number[][];
const path = process.env.RICEMATH_PARAXIAL_WASM;
assert.ok(path, "RICEMATH_PARAXIAL_WASM must name the wasm module");
setEngine(await load(readFileSync(path)));
setErrorFactory((code, message) => new Error(`${code} ${message}`));
const bindings = measured as unknown as Record<string, Binding>;
const plainBindings = plain as unknown as Record<string, Binding>;

// Sizes of the arguments of each function; a size above 1 is one cell range.
const SHAPES: Record<string, number[]> = {
  mode_overlap: [2, 2],
  transform_q: [4, 2],
  waist_after_system: [4, 2, 1, 1, 1],
  cardinal_points: [4, 1, 1],
  system_image: [4, 1],
  round_trip_stability: [4],
  round_trip_q: [4],
  round_trip_gouy: [4],
  compose: [4, 4],
  trace_ray: [4, 2],
  determinant: [4],
  matrix_power: [4, 1],
};
const OUTPUTS: Record<string, string[]> = {
  transform_q: ["re", "im"],
  round_trip_q: ["re", "im"],
  waist_after_system: ["radius", "position"],
  cavity_waist: ["radius", "position"],
  mirror_spot_radii: ["spot_1", "spot_2"],
  mode_matching_distances: ["distance_in", "distance_out"],
  system_image: ["distance", "magnification"],
  trace_ray: ["height", "slope"],
  compose: ["a", "b", "c", "d"],
  matrix_power: ["a", "b", "c", "d"],
  matrix_from_cardinal: ["a", "b", "c", "d"],
  cardinal_points: [
    "power",
    "front_focal_point",
    "back_focal_point",
    "front_principal_point",
    "back_principal_point",
    "front_nodal_point",
    "back_nodal_point",
  ],
};

function split(name: string, values: number[]): Argument[] {
  const sizes = SHAPES[name] ?? values.map(() => 1);
  const out: Argument[] = [];
  let at = 0;
  for (const size of sizes) {
    out.push(size === 1 ? Number(values[at]) : [values.slice(at, at + size)]);
    at += size;
  }
  return out;
}

const lines = readFileSync(
  new URL("../../tests/data/uncertain_reference.tsv", import.meta.url),
  "utf8",
)
  .split("\n")
  .filter(Boolean);

await test("Given the reference table, when _U runs, then std_dev agrees with the gradient", () => {
  let checked = 0;
  for (const line of lines) {
    const [name = "", output = "", inputs = "", gradient = ""] = line.split("\t");
    const x = inputs.split(";").map(Number);
    const g = gradient.split(";").map(Number);
    const u = x.map((v) => 1e-8 * (Math.abs(v) + 1e-3));
    const call = bindings[`${name}_u`];
    assert.equal(typeof call, "function", name);
    const extra = name === "matrix_power" ? [3] : [];
    const rows = call?.(
      ...split(name, [...x, ...extra]),
      ...split(name, [...u, ...extra.map(() => 0)]),
    );
    assert.ok(Array.isArray(rows), name);
    const names = OUTPUTS[name] ?? [output];
    const row = (rows as (number | string)[][])[Math.max(0, names.indexOf(output))];
    assert.equal(row?.length, 3, `${name}.${output} has value, std_dev, note`);
    assert.equal(row[2], "", `${name}.${output}: ${String(row[2])}`);
    const want = Math.sqrt(g.reduce((sum, gi, i) => sum + (gi * (u[i] ?? 0)) ** 2, 0));
    assert.ok(
      Math.abs(Number(row[1]) - want) <= 1e-9 * want + 1e-300,
      `${name}.${output}: std_dev ${String(row[1])} is not ${String(want)}`,
    );
    checked += 1;
  }
  assert.equal(checked, lines.length);
});

await test("Given exact inputs, when _U runs, then the value has the bits of the plain call", () => {
  const call = bindings.rayleigh_range_u;
  const rows = call?.(0.001, 1e-6, 1, 0, "" as unknown as number, 0) as (number | string)[][];
  const value = plainBindings.rayleigh_range?.(0.001, 1e-6, 1);
  assert.ok(Object.is(rows[0]?.[0], value));
  assert.equal(rows[0]?.[1], 0);
});

await test("Given a bad std_dev, when _U runs, then the error names std_dev", () => {
  for (const bad of [-1, Number.NaN, Number.POSITIVE_INFINITY]) {
    assert.throws(() => bindings.gouy_phase_u?.(2, 1, 0, bad), /std_dev/);
  }
});
