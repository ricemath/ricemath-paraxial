import { ParaxialError, STATUS } from "../../wasm/js/paraxial.js";
import type { Paraxial } from "../../wasm/js/paraxial.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => unknown;
let instance: Paraxial | undefined;
let errorFactory: ErrorFactory = (code: ExcelErrorCode, message: string): Error =>
  Object.assign(new Error(message), { code });

export function setEngine(value: Paraxial): void {
  instance = value;
}

export function engine(): Paraxial {
  if (!instance) throw new Error("Excel engine is not initialized");
  return instance;
}

export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof ParaxialError)) throw error;
    const kind = error.status & 0xff;
    const code = kind === STATUS.INVALID_INPUT || kind === STATUS.NO_VALUE ? "#NUM!" : "#VALUE!";
    throw errorFactory(code, `${error.input}: ${error.reason}`);
  }
}

/** The error the add-in gives for a refused call, with the reason in its text. */
export function errorOf(code: ExcelErrorCode, message: string): unknown {
  return errorFactory(code, message);
}
