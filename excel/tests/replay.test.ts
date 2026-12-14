// Given native fixture results, replay every bound f64 row through the Excel API.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/paraxial.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits, decode, fixtures, results } from "./lib/fixtures.ts";
type Argument = number | number[][];
type Binding = (...args: Argument[]) => number | number[][];
const bindings = functions as unknown as Record<string, Binding>;
const required =
  "cardinal_points system_image matrix_from_cardinal g_parameter cavity_waist mirror_spot_radii gouy_phase_one_pass round_trip_stability round_trip_q round_trip_gouy rayleigh_range beam_radius wavefront_curvature gouy_phase divergence_half_angle waist_from_beam rayleigh_range_m2 divergence_half_angle_m2 gouy_phase_hermite_gauss gouy_phase_laguerre_gauss thick_lens_matrix thick_lens_focal_length thin_lens_image".split(
    " ",
  );
await test("Given part 2, when exports are inspected, then all 23 functions exist", (): void => {
  for (const name of required) assert.equal(typeof bindings[name], "function", name);
});
const rows = results();
const path = process.env.RICEMATH_PARAXIAL_WASM;
assert.ok(path, "RICEMATH_PARAXIAL_WASM must name the wasm module");
const native = await load(readFileSync(path));
setEngine(native);
const source = fixtures(rows);
assert.equal(source.size, rows.length, "every fixture row has a native result");
function argumentsFor(name: string, values: number[]): Argument[] {
  if (name === "mode_overlap") return [[values.slice(0, 2)], [values.slice(2)]];
  if (name === "transform_q") return [[values.slice(0, 4)], [values.slice(4)]];
  if (name === "waist_after_system")
    return [[values.slice(0, 4)], [values.slice(4, 6)], ...values.slice(6)];
  if (/^(cardinal_points|system_image|round_trip_(stability|q|gouy))$/.test(name))
    return [[values.slice(0, 4)], ...values.slice(4)];
  return values;
}
await test("Given results, when bound functions run, then bits or mapped errors match", (): void => {
  const counts = new Map<string, number>();
  const unbound = new Map<string, number>();
  for (const cells of rows) {
    if (cells[1] !== "f64") continue;
    const [, , id, label, args, expected, status, field] = cells;
    assert.ok(id && label && args && expected && status && field);
    const name = native.functionNames[Number(id)];
    assert.ok(name);
    assert.equal(source.get(`f64:${label}`)?.[0], name, label);
    const fn = bindings[name];
    if (!fn) {
      unbound.set(name, (unbound.get(name) ?? 0) + 1);
      continue;
    }
    const input = argumentsFor(name, decode(args));
    if (Number(status) === 0) {
      const out = fn(...input);
      if (Array.isArray(out))
        assert.deepEqual(
          out.map((r: number[]): number => r.length),
          ["mirror_spot_radii", "mode_matching_distances"].includes(name)
            ? decode(expected).map((): number => 1)
            : [decode(expected).length],
        );
      assert.deepEqual(
        (typeof out === "number" ? [out] : out.flat()).map(bits),
        decode(expected).map(bits),
        `${name} ${label}`,
      );
    } else {
      const kind = Number(status) & 255;
      assert.throws(
        (): unknown => fn(...input),
        {
          code: kind === 1 || kind === 2 ? "#NUM!" : "#VALUE!",
          message: new RegExp(`^${field === "-" ? "" : field + ":"}`),
        },
        `${name} ${label}`,
      );
    }
    counts.set(name, (counts.get(name) ?? 0) + 1);
  }
  for (const name of Object.keys(functions)) assert.ok(counts.get(name), `no replay for ${name}`);
  console.log(
    `Excel replay: ${String([...counts.values()].reduce((a: number, b: number): number => a + b, 0))} bound f64 rows with equal bits or mapped errors; unbound: ${JSON.stringify(Object.fromEntries(unbound))}`,
  );
});

await test("Given mode orders outside integer ranges, when called, then VALUE is returned", (): void => {
  for (const value of [NaN, Infinity, 0.5, -1, 4294967296]) {
    assert.throws((): unknown => functions.gouy_phase_hermite_gauss(1, 1, value, 0), {
      code: "#VALUE!",
    });
    assert.throws((): unknown => functions.gouy_phase_laguerre_gauss(1, 1, value, 0), {
      code: "#VALUE!",
    });
  }
  for (const value of [NaN, Infinity, 0.5, -2147483649, 2147483648])
    assert.throws((): unknown => functions.gouy_phase_laguerre_gauss(1, 1, 0, value), {
      code: "#VALUE!",
    });
});
