// Shared code of the _U functions: values and standard deviations from cells, one row per output.
import { engine, errorOf } from "./engine.ts";

// A row is value, std_dev, note. An unavailable output has #N/A in the first two cells. The
// metadata tool knows only number grids, and Excel takes text cells in such a grid.
type MeasuredRow = (number | string)[];

function cells(value: number | number[][]): number[] {
  // An empty cell can arrive as text: it is kept as it is, and read by the deviation check.
  return Array.isArray(value) ? value.flat() : [value];
}

function deviation(cell: unknown): number {
  if (cell === "" || cell === undefined || cell === null) return 0;
  const sd = typeof cell === "number" ? cell : Number(cell);
  if (!Number.isFinite(sd) || sd < 0) {
    throw errorOf("#NUM!", "std_dev: must be finite and not negative");
  }
  return sd;
}

/** Run the function `name` on nominal inputs and standard deviations of the same shape. */
export function measuredRows(
  name: string,
  inputs: (number | number[][])[],
  deviations: (number | number[][])[],
  integers = 0,
): number[][] {
  const values = inputs.flatMap(cells);
  const sds = deviations.flatMap(cells).map(deviation);
  if (values.length !== sds.length) {
    throw errorOf("#VALUE!", "std_dev: one standard deviation is needed for each input");
  }
  for (let k = values.length - integers; k < values.length; k += 1) {
    if (sds[k] !== 0) throw errorOf("#NUM!", "std_dev: an integer argument is exact");
  }
  let outputs;
  try {
    outputs = engine().f64.callMeasured(name, values, sds).outputs;
  } catch (error: unknown) {
    throw errorOf("#NUM!", error instanceof Error ? error.message : String(error));
  }
  const rows = outputs.map((o): MeasuredRow => {
    const [tag, ...rest] = o.note.split(":");
    const detail = rest.join(":");
    if (tag === "unavailable") return ["#N/A", "#N/A", detail];
    return [o.value, o.stdDev, tag === "near_limit" ? `near_limit: ${detail}` : ""];
  });
  if (rows.every((r) => r[0] === "#N/A")) throw errorOf("#NUM!", String(rows[0]?.[2]));
  return rows as unknown as number[][];
}
