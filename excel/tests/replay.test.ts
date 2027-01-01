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
  "cardinal_points system_image matrix_from_cardinal g_parameter cavity_waist mirror_spot_radii gouy_phase_one_pass round_trip_stability round_trip_q round_trip_gouy rayleigh_range beam_radius wavefront_curvature gouy_phase divergence_half_angle waist_from_beam rayleigh_range_m2 divergence_half_angle_m2 gouy_phase_hermite_gauss gouy_phase_laguerre_gauss thick_lens_matrix thick_lens_focal_length thin_lens_image hermite_gauss_amplitude hermite_gauss_intensity laguerre_gauss_amplitude laguerre_gauss_intensity elliptical_gauss_amplitude";
await test("Given part 2, when exports are inspected, then all 28 functions exist", () => {
  for (const name of required.split(" ")) assert.equal(typeof bindings[name], "function", name);
});
await test("Given an absent result field, when decoded, then it is empty rather than hexadecimal", () => {
  assert.deepEqual(decode("-"), []);
});
const rows = results();
const path = process.env.RICEMATH_PARAXIAL_WASM;
assert.ok(path, "RICEMATH_PARAXIAL_WASM must name the wasm module");
const native = await load(readFileSync(path));
setEngine(native);
const declarations = readFileSync(new URL("../src/functions.ts", import.meta.url), "utf8");
function checkBindings(available: Record<string, Binding>): void {
  for (const member of Object.keys(native.f64)) {
    if (member === "call") continue;
    // Worksheet cells carry numbers, not bigint ratios; suffix forms have no custom function.
    if (/(F32|Ratio|I64)$/.test(member)) continue;
    const name = member.replace(/[A-Z]/g, (letter): string => `_${letter.toLowerCase()}`);
    assert.equal(typeof available[name], "function", `missing custom function for ${member}`);
    assert.equal(
      declarations.split(`@customfunction ${name.toUpperCase()}\n`).length - 1,
      1,
      member,
    );
  }
}
await test("Given wrapper members, when inspected, then each has exactly one custom function", () => {
  checkBindings(bindings);
  const available = Object.fromEntries(
    Object.entries(bindings).filter(([key]) => key !== "propagation"),
  );
  assert.throws(() => {
    checkBindings(available);
  }, /missing custom function for propagation/);
});
const source = fixtures(rows);
assert.equal(source.size, rows.length, "fixture coverage");
function argumentsFor(name: string, values: number[]): Argument[] {
  if (name === "mode_overlap") return [[values.slice(0, 2)], [values.slice(2)]];
  if (name === "transform_q") return [[values.slice(0, 4)], [values.slice(4)]];
  if (name === "waist_after_system")
    return [[values.slice(0, 4)], [values.slice(4, 6)], ...values.slice(6)];
  if (/^(cardinal_points|system_image|round_trip_(stability|q|gouy))$/.test(name))
    return [[values.slice(0, 2), values.slice(2, 4)], ...values.slice(4)];
  if (["compose", "trace_ray"].includes(name)) return [[values.slice(0, 4)], [values.slice(4)]];
  if (["determinant", "matrix_power"].includes(name))
    return [[values.slice(0, 4)], ...values.slice(4)];
  if (name === "system_matrix") return [[values]];
  if (name === "real_transfer") return [Number(values[0]), [values.slice(1)]];
  if (name === "real_refract") return [...values.slice(0, 3), [values.slice(3)]];
  if (name === "surface_seidel")
    return [...values.slice(0, 3), [values.slice(3, 5)], [values.slice(5)]];
  if (name === "stop_shift_seidel") return [[values.slice(0, 5)], ...values.slice(5)];
  if (name === "system_seidel") {
    const nc = Number(values[1]),
      nn = Number(values[2]),
      ng = Number(values[3]);
    assert.equal(values[0], -1, "extended Seidel stream");
    return [
      [values.slice(4, 4 + nc)],
      [values.slice(4 + nc, 4 + nc + nn)],
      [values.slice(4 + nc + nn, 4 + nc + nn + ng)],
      [values.slice(-4, -2)],
      [values.slice(-2)],
    ];
  }
  return values;
}
await test("Given results, when bound functions run, then bits or mapped errors match", () => {
  const counts = new Map<string, number>();
  for (const cells of rows) {
    if (cells[1] !== "f64") continue;
    const [, , id, label, args, expected, status] = cells;
    assert.ok(id && label && args && expected && status);
    const name = native.functionNames[Number(id)];
    assert.ok(name);
    assert.equal(source.get(`f64:${label}`)?.[0], name, label);
    const fn = bindings[name];
    assert.ok(fn, `missing custom function for ${name}`);
    const input = argumentsFor(name, decode(args));
    if (Number(status) === 0) {
      const out = fn(...input);
      if (Array.isArray(out))
        assert.deepEqual(
          out.map((r) => r.length),
          ["mirror_spot_radii", "mode_matching_distances", "achromat_powers"].includes(name)
            ? decode(expected).map(() => 1)
            : [decode(expected).length],
        );
      assert.deepEqual([out].flat(2).map(bits), decode(expected).map(bits), `${name} ${label}`);
    } else {
      const kind = Number(status) & 255;
      assert.throws(
        () => fn(...input),
        { code: kind === 1 || kind === 2 ? "#NUM!" : "#VALUE!" },
        `${name} ${label}`,
      );
    }
    counts.set(name, (counts.get(name) ?? 0) + 1);
  }
  for (const name of Object.keys(functions)) assert.ok(counts.get(name), `no replay for ${name}`);
  console.log(
    `Excel replay: ${String([...counts.values()].reduce((a, b) => a + b, 0))} bound f64 rows with equal bits or mapped errors`,
  );
});
await test("Given mode orders outside integer ranges, when called, then VALUE is returned", () => {
  for (const value of [NaN, Infinity, 0.5, -1, 4294967296]) {
    for (const fn of [functions.gouy_phase_hermite_gauss, functions.gouy_phase_laguerre_gauss])
      assert.throws(() => fn(1, 1, value, 0), { code: "#VALUE!" });
    assert.throws(() => functions.gouy_phase_hermite_gauss(1, 1, 0, value), { code: "#VALUE!" });
  }
  for (const value of [NaN, Infinity, 0.5, -2147483649, 2147483648])
    assert.throws(() => functions.gouy_phase_laguerre_gauss(1, 1, 0, value), {
      code: "#VALUE!",
    });
});
await test("Given a mode order out of range, when a mode function is called, then VALUE is returned", () => {
  assert.throws(() => functions.hermite_gauss_intensity(-1, 0, 0, 0, 0, 1e-3, 1e-6, 1), {
    code: "#VALUE!",
  });
  assert.throws(() => functions.laguerre_gauss_amplitude(0, 0.5, 0, 0, 0, 1e-3, 1e-6, 1), {
    code: "#VALUE!",
  });
});
