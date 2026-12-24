// Shared runtime start: load the wasm module, set the engine and error mapping, bind every id.
import { load } from "../../wasm/js/paraxial.js";
import type { ExcelErrorCode } from "./engine.ts";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";
import * as measured from "./functions_u.ts";

// Ambient declarations for the few Office.js members used here (no typings package).
type Handler = (...args: never[]) => unknown;
declare const Office:
  { onReady(callback: () => void | Promise<void>): Promise<unknown> } | undefined;
declare const CustomFunctions:
  | {
      associate(id: string, handler: Handler): void;
      Error: new (code: string, message?: string) => unknown;
      ErrorCode: Record<"invalidNumber" | "notAvailable" | "invalidValue", string>;
    }
  | undefined;

const CODES = {
  "#NUM!": "invalidNumber",
  "#N/A": "notAvailable",
  "#VALUE!": "invalidValue",
} as const satisfies Record<ExcelErrorCode, string>;

/** The one map from custom function id to implementation: every export, id in upper case. */
export const registrations: Record<string, Handler> = Object.fromEntries(
  Object.entries({ ...functions, ...measured }).map(([name, handler]): [string, Handler] => [
    name.toUpperCase(),
    handler,
  ]),
);

async function start(): Promise<void> {
  if (!CustomFunctions) throw new Error("CustomFunctions is not available");
  const custom = CustomFunctions;
  const response = await fetch("ricemath_paraxial_wasm.wasm");
  setEngine(await load(await response.arrayBuffer()));
  setErrorFactory((code, message) => new custom.Error(custom.ErrorCode[CODES[code]], message));
  for (const [id, handler] of Object.entries(registrations)) custom.associate(id, handler);
}

if (typeof Office !== "undefined") void Office.onReady(start);
