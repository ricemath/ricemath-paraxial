// Print the same cells as the documented Excel formulas, using the f64 wasm engine.
import { readFile } from "node:fs/promises";
import { resolve } from "node:path";
import { fileURLToPath } from "node:url";
import { load } from "../../wasm/js/paraxial.js";
import { setEngine } from "../src/engine.ts";
import {
  propagation,
  rayleigh_range,
  transform_q,
  cavity_waist,
  thin_lens_image,
  thin_lens,
  gouy_phase_hermite_gauss,
} from "../src/functions.ts";

function cell(formula: string, evaluate: () => number | number[][]): void {
  try {
    const result = evaluate();
    const value =
      typeof result === "number"
        ? result.toPrecision(12)
        : result
            .map((row: number[]): string =>
              row.map((n: number): string => n.toPrecision(12)).join(", "),
            )
            .join("; ");
    console.log(`${formula} | ${value}`);
  } catch (error: unknown) {
    if (!(error instanceof Error) || !("code" in error)) throw error;
    console.log(`${formula} | ${String(error.code)} (${error.message})`);
  }
}

export async function main(module: string): Promise<void> {
  setEngine(await load(await readFile(module)));
  console.log("Formula | Result (12 significant digits; spilled rows separated by ;)");
  cell("=PARAXIAL.PROPAGATION(0.5)", (): number[][] => propagation(0.5));
  cell("=PARAXIAL.RAYLEIGH_RANGE(0.001,0.000001,1)", (): number => rayleigh_range(0.001, 1e-6, 1));
  cell("=PARAXIAL.TRANSFORM_Q({1,0,-2,1},{0,1})", (): number[][] =>
    transform_q([[1, 0, -2, 1]], [[0, 1]]),
  );
  cell("=PARAXIAL.CAVITY_WAIST(0.5,1,1,0.0000006328)", (): number[][] =>
    cavity_waist(0.5, 1, 1, 632.8e-9),
  );
  cell("=PARAXIAL.THIN_LENS_IMAGE(0.5,1.5)", (): number[][] => thin_lens_image(0.5, 1.5));
  cell("=PARAXIAL.THIN_LENS(0)", (): number[][] => thin_lens(0));
  cell("=PARAXIAL.GOUY_PHASE_HERMITE_GAUSS(1,1,0.5,0)", (): number =>
    gouy_phase_hermite_gauss(1, 1, 0.5, 0),
  );
}

if (process.argv[1] && resolve(process.argv[1]) === fileURLToPath(import.meta.url)) {
  const module = process.argv[2];
  if (!module) throw new Error("Usage: node excel/examples/example.ts <wasm module>");
  await main(module);
}
