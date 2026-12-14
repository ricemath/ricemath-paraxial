// Shared runtime entry: load the wasm module, set the engine, and associate every custom function.
import { load } from "../../wasm/js/paraxial.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import type { ExcelErrorCode } from "./engine.ts";
import * as functions from "./functions.ts";

// Ambient declarations for the few Office.js names used here (no typings package).
declare const Office: { onReady(callback: () => void): unknown };
declare const CustomFunctions: {
  associate(id: string, implementation: (...args: never[]) => unknown): void;
  Error: new (code: string, message?: string) => unknown;
  ErrorCode: Record<"invalidNumber" | "notAvailable" | "invalidValue", string>;
};

type Implementation = (...args: never[]) => unknown;

/** Custom function id (as in functions.json) to implementation: the one map. */
export const bindings: Readonly<Record<string, Implementation>> = Object.fromEntries(
  Object.entries(functions).map(([name, fn]): [string, Implementation] => [
    name.toUpperCase(),
    fn as Implementation,
  ]),
);

export async function start(): Promise<void> {
  const codes: Record<ExcelErrorCode, string> = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  const response = await fetch(new URL("ricemath_paraxial_wasm.wasm", import.meta.url));
  setEngine(await load(await response.arrayBuffer()));
  setErrorFactory((code: ExcelErrorCode, message: string): unknown => {
    return new CustomFunctions.Error(codes[code], message);
  });
  for (const [id, implementation] of Object.entries(bindings)) {
    CustomFunctions.associate(id, implementation);
  }
}

// Outside Excel (Node tests) Office does not exist: only the map is used.
if (typeof Office !== "undefined") {
  Office.onReady(() => {
    void start();
  });
}
