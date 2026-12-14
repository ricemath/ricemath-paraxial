// Given lens, matrix and Seidel inputs, prove parity with the f64 wrapper without Excel.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/paraxial.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { bits } from "./lib/fixtures.ts";
type Argument = number | number[][];
type Binding = (...args: Argument[]) => number | number[][];
const bindings = functions as unknown as Record<string, Binding>;
const m = [
  [1, 0.5],
  [-0.25, 1],
];
const ray = [[1], [0.1]];
const two = (first: Argument[], second: Argument[]): Argument[][] => [first, second];
const cases: Record<string, Argument[][]> = {
  abbe_number: two([1.5, 1.6, 1.4], [1, 1.4, 1.6]),
  partial_dispersion: two([1.7, 1.5, 1.6, 1.4], [1.5, 1.5, 1.4, 1.6]),
  axial_colour: two([100, 50], [-100, -50]),
  achromat_powers: two([1, 60, 30], [-1, 30, 60]),
  secondary_spectrum: two([100, 0.7, 60, 0.3, 30], [-100, 0.3, 30, 0.3, 60]),
  propagation: two([-0], [-2]),
  thin_lens: two([2], [-2]),
  curved_mirror: two([0], [-0.5]),
  curved_interface: two([0.1, 1, 1.5], [-0.2, 1.5, 1]),
  compose: two([m, [[1, 2, 0, 1]]], [[[1, 2, 0, 1]], m]),
  grin_medium: two([0, 0], [2, 0.1]),
  matrix_power: two([m, 0], [m, 3]),
  system_matrix: two(
    [[]],
    [
      [
        [1, 0.5, 0, 1],
        [1, 0, -0.5, 1],
      ],
    ],
  ),
  trace_ray: two([m, ray], [m, [[-1, -0.1]]]),
  real_refract: two([0, 1, 1.5, ray], [0.01, 1.5, 1, [[0.1, 0.01]]]),
  real_transfer: two([2, ray], [-2, [[-1, -0.1]]]),
  determinant: two([m], [[[1, 0, 0, 1]]]),
  surface_seidel: two([0.02, 1, 1.5, ray, [[0, 0.1]]], [-0.02, 1.5, 1, ray, [[0.2, 0]]]),
  system_seidel: two(
    [[], [[1]], [], ray, [[0, 0.1]]],
    [[[0.02, -0.02]], [[1], [1.5], [1]], [[0.1]], ray, [[0, 0.1]]],
  ),
  stop_shift_seidel: two([[[1, 2, 3, 4, 5]], 0], [[[1], [2], [3], [4], [5]], -0.5]),
  thin_lens_seidel: two([1, 1.5, 0, 0, 1, 1], [-1, 1.6, 1, -1, 0.5, 0.1]),
  best_form_shape: two([1.5, 0], [1.6, -1]),
};
await test("Given part 3, when inspected, then all 22 custom functions exist", () => {
  assert.equal(Object.keys(cases).length, 22);
  for (const name of Object.keys(cases)) assert.equal(typeof bindings[name], "function", name);
});
const path = process.env.RICEMATH_PARAXIAL_WASM;
assert.ok(path, "RICEMATH_PARAXIAL_WASM must name the wasm module");
const native = await load(readFileSync(path));
setEngine(native);
for (const [name, inputs] of Object.entries(cases)) {
  await test(`Given two valid inputs, when ${name} runs, then wrapper bits and shape match`, () => {
    const member = name.replace(/_([a-z0-9])/g, (_, letter: string): string =>
      letter.toUpperCase(),
    );
    const wrapper = (
      native.f64 as unknown as Record<
        string,
        (...args: (number | number[])[]) => number | Record<string, number> | readonly number[]
      >
    )[member];
    const fn = bindings[name];
    assert.ok(fn && wrapper, name);
    for (const args of inputs) {
      const expected: number | Record<string, number> | readonly number[] = wrapper(
        ...args.map((arg) => (Array.isArray(arg) ? arg.flat() : arg)),
      );
      const values: number[] =
        typeof expected === "number" ? [expected] : Object.values<number>(expected);
      const out: number | number[][] = fn(...args);
      assert.deepEqual([out].flat(2).map(bits), values.map(bits), name);
      if (typeof expected !== "number")
        assert.deepEqual(out, name === "achromat_powers" ? values.map((v) => [v]) : [values]);
    }
  });
}
await test("Given invalid module inputs, when called, then Excel returns NUM", () => {
  for (const [name, args] of [
    ["abbe_number", [1.5, 1, 1]],
    ["thin_lens", [0]],
    ["best_form_shape", [1, 0]],
  ] as const) {
    const fn = bindings[name];
    assert.ok(fn);
    assert.throws(() => fn(...args), { code: "#NUM!" }, name);
  }
});
await test("Given invalid matrix counts, when powered, then Excel returns VALUE", () => {
  const fn = bindings.matrix_power;
  assert.ok(fn);
  for (const n of [NaN, Infinity, -1, 0.5, 4294967296])
    assert.throws(() => fn(m, n), { code: "#VALUE!" });
});
