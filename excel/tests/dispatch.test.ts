// Dispatch and Excel error contracts, without an Excel host.
import assert from "node:assert/strict";
import { mkdtempSync, mkdirSync, writeFileSync, rmSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { spawnSync } from "node:child_process";
import type { SpawnSyncReturns } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load, ParaxialError, STATUS } from "../../wasm/js/paraxial.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import {
  transform_q,
  waist_after_system,
  mode_overlap,
  mode_matching_distances,
} from "../src/functions.ts";

await test("Given no engine, when engine is read, then initialization fails", (): void => {
  assert.throws((): unknown => engine(), /engine.*initialized/i);
});

const path = process.env.RICEMATH_PARAXIAL_WASM;
assert.ok(path, "RICEMATH_PARAXIAL_WASM must name the wasm module");
const native = await load(await readFile(path));
setEngine(native);

await test("Given f64 inputs, when the four functions run, then wrapper bits match", (): void => {
  for (const z of [0, -0, 0.25, -1e20]) {
    const m = [[1, 0.5, 0, 1]];
    const q = [[z, 1]];
    const waist = [[0.001, z]];
    const transformed = native.f64.transformQ(m.flat(), q.flat());
    assert.deepEqual(transform_q(m, q), [[transformed.re, transformed.im]]);
    const out = native.f64.waistAfterSystem(m.flat(), waist.flat(), 1e-6, 1, 1.5);
    assert.deepEqual(waist_after_system(m, waist, 1e-6, 1, 1.5), [[out.radius, out.position]]);
    assert.ok(Object.is(mode_overlap(q, [[0, 2]]), native.f64.modeOverlap(q.flat(), [0, 2])));
  }
  const args = [0.001, 0.002, 10, 1e-6, 1] as const;
  assert.deepEqual(
    mode_matching_distances(...args),
    native.f64.modeMatchingDistances(...args).map((value: number): number[] => [value]),
  );
});

await test("Given invalid inputs, when called, then NUM names the input", (): void => {
  assert.throws((): unknown => mode_overlap([[0, 0]], [[0, 1]]), {
    code: "#NUM!",
    message: /q1/,
  });
  assert.throws((): unknown => mode_matching_distances(1, 1, 1, 0, 1), {
    code: "#NUM!",
    message: /wavelength/,
  });
});

await test("Given wrapper failures, when mapped, then kinds and factory are preserved", (): void => {
  const sentinel = new Error("unrelated");
  assert.throws(
    (): unknown =>
      call((): never => {
        throw sentinel;
      }),
    (e: unknown): boolean => e === sentinel,
  );
  for (const status of [
    STATUS.INVALID_INPUT,
    STATUS.NO_VALUE,
    STATUS.PANIC,
    STATUS.BAD_CALL,
    0x101,
    0x202,
  ]) {
    const expected = (status & 0xff) <= STATUS.NO_VALUE ? "#NUM!" : "#VALUE!";
    assert.throws(
      (): unknown =>
        call((): never => {
          throw new ParaxialError(status, "kind", "q", "reason");
        }),
      { code: expected, message: /q.*reason/ },
    );
  }
  setErrorFactory((code: string, message: string): object => ({ code, message, custom: true }));
  assert.throws((): unknown => mode_overlap([[0, -1]], [[0, 1]]), {
    code: "#NUM!",
    custom: true,
  });
});

await test("Given malformed lint exceptions, when the gate checks, then file and line are named", async (): Promise<void> => {
  const gate = await readFile(new URL("../../tools/gate.sh", import.meta.url), "utf8");
  const guard = gate.split("<<'JS_EXCEL'\n")[1]?.split("\nJS_EXCEL")[0];
  assert.ok(guard);
  const dir = mkdtempSync(join(tmpdir(), "paraxial-excel-"));
  try {
    mkdirSync(join(dir, "excel"));
    for (const comment of [
      "// eslint-disable",
      "// eslint-disable-next-line rule",
      "// eslint-disable-next-line -- reason",
    ]) {
      writeFileSync(join(dir, "excel/bad.ts"), `\n${comment}\n`);
      const result: SpawnSyncReturns<string> = spawnSync(
        process.execPath,
        ["--input-type=module", "-e", guard],
        {
          cwd: dir,
          encoding: "utf8",
        },
      );
      assert.equal(result.status, 1);
      assert.match(result.stderr, /excel\/bad.ts:2: eslint-disable requires/);
    }
    writeFileSync(join(dir, "excel/bad.ts"), "// eslint-disable-next-line rule -- justified\n");
    assert.equal(
      spawnSync(process.execPath, ["--input-type=module", "-e", guard], { cwd: dir }).status,
      0,
    );
  } finally {
    rmSync(dir, { recursive: true });
  }
});
