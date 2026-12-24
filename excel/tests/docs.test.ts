// Keep the Excel user's reference and executable example in agreement.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import "../examples/example.ts";
import { load } from "../../wasm/js/paraxial.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const documentUrl = new URL("../../docs/excel.md", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";

function block(document: string, language: string): string {
  const example = document.split(marker)[1];
  assert.ok(example, "Excel example output marker exists");
  const content = example.split("```" + language + "\n")[1]?.split("\n```")[0];
  assert.ok(content, `${language} block follows the example marker`);
  return content + "\n";
}

function compareLines(expected: string, actual: string): void {
  const wanted = expected.split("\n");
  const got = actual.split("\n");
  for (let i = 0; i < Math.max(wanted.length, got.length); i++) {
    assert.equal(got[i], wanted[i], `Excel example output line ${String(i + 1)}`);
  }
}

await test("Given the document, when the example runs, then every output line agrees", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  const module = process.env.RICEMATH_PARAXIAL_WASM;
  assert.ok(module, "RICEMATH_PARAXIAL_WASM must name the wasm module");
  const run = spawnSync(
    process.execPath,
    [
      "--experimental-strip-types",
      fileURLToPath(new URL("../examples/example.ts", import.meta.url)),
      module,
    ],
    { encoding: "utf8", timeout: 15000 },
  );
  assert.equal(run.status, 0, run.stderr);
  const expected = block(document, "text");
  compareLines(expected, run.stdout);
  const changed = expected.split("\n");
  changed[1] = `${changed[1] ?? ""} changed`;
  assert.throws((): void => {
    compareLines(changed.join("\n"), run.stdout);
  }, /output line 2/);
});

await test("Given the example source, when documented, then its source block is exact", (): void => {
  assert.equal(
    block(readFileSync(documentUrl, "utf8"), "ts"),
    readFileSync(new URL("../examples/example.ts", import.meta.url), "utf8"),
  );
});

interface Metadata {
  functions: { id: string; parameters: { name: string; dimensionality: string }[] }[];
}

type Callable = (...args: (number | number[][])[]) => number | number[][];

const FIELDS = [
  "In plain words",
  "Call",
  "Inputs",
  "Result",
  "Errors",
  "Example",
  "Method",
] as const;

function allMetadata(): Metadata {
  return JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as Metadata;
}

// The plain functions have a section each; the _U functions share the Uncertainty section.
function metadata(): Metadata {
  return { functions: allMetadata().functions.filter((fn) => !fn.id.endsWith("_U")) };
}

function sectionOf(document: string, id: string): string {
  const part = document.split(`\n### \`${id}\`\n`)[1];
  assert.ok(part, `${id} has its own section`);
  return part.split(/\n#{1,3} /)[0] ?? "";
}

function splitArguments(text: string): string[] {
  const found: string[] = [];
  let depth = 0;
  let current = "";
  for (const ch of text) {
    if (ch === "{") depth++;
    if (ch === "}") depth--;
    if (ch === "," && depth === 0) {
      found.push(current);
      current = "";
    } else current += ch;
  }
  if (current !== "") found.push(current);
  return found;
}

function parseArgument(text: string): number | number[][] {
  if (!text.startsWith("{")) return Number(text);
  return text
    .slice(1, -1)
    .split(";")
    .map((row: string): number[] => row.split(",").map(Number));
}

function format(result: number | number[][]): string {
  if (typeof result === "number") return result.toPrecision(12);
  return result
    .map((row: number[]): string => row.map((n: number): string => n.toPrecision(12)).join(", "))
    .join("; ");
}

await test("Given the page, when read, then it has the user-page layout and no internal text", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  assert.ok(document.startsWith("# ricemath-paraxial for Excel\n"), "page starts with its title");
  assert.match(
    document.split("\n")[2] ?? "",
    /\[Excel\]\(https:\/\/github\.com\/ricemath\/ricemath-paraxial\/blob\/main\/docs\/excel\.md\)/,
    "the language bar links Excel to this page",
  );
  const order = [
    "# ",
    "**Languages:**",
    "## About",
    "## Install",
    "## Quick start",
    "## Functions",
    "## Errors",
    "## Number types",
    "## Accuracy",
    "## Release notes",
    "## Help",
    "## Technical notes",
  ];
  let at = -1;
  for (const part of order) {
    const next = document.indexOf(part, at + 1);
    assert.ok(next > at, `${part} is present in order`);
    at = next;
  }
  for (const section of [
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ])
    assert.ok(document.includes(`\n## ${section}\n`), `${section} exists`);
  assert.ok(document.includes("<!-- user-page -->"), "page marker exists");
  assert.ok(document.trimEnd().endsWith("<!-- user-page -->"), "the page marker is the last line");
  assert.ok(document.includes("**[justanyone.com](https://justanyone.com)**"), "footer exists");
  for (const banned of [
    "## Status",
    "## Why this route",
    "Lint and tests",
    "PLAN.md",
    "dev-0",
    "mutants",
    "fixture",
    "route O",
    "route X",
    "names no overlap",
  ])
    assert.ok(!document.includes(banned), `banned text ${banned} is absent`);
  assert.doesNotMatch(document, /TODO/);
});

await test("Given every public function, when documented, then it has all seven fields", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  for (const fn of metadata().functions) {
    const section = sectionOf(document, fn.id);
    for (const field of FIELDS)
      assert.ok(section.includes(`**${field}:**`), `${fn.id} has ${field}`);
    assert.ok(section.includes("| Name | Type | Unit | Meaning | Limits |"), `${fn.id} table`);
    assert.ok(section.includes(`=PARAXIAL.${fn.id}(`), `${fn.id} Call`);
    assert.doesNotMatch(section, /The result is a list of numbers/, `${fn.id} names its fields`);
    if (fn.parameters.some((parameter): boolean => parameter.dimensionality === "matrix"))
      assert.ok(section.includes("#VALUE!"), `${fn.id} explains a wrong-size range`);
    for (const parameter of fn.parameters)
      assert.ok(section.includes(`| \`${parameter.name}\` |`), `${fn.id}.${parameter.name}`);
    assert.ok(document.includes(`](#${fn.id.toLowerCase()})`), `${fn.id} is in the index`);
  }
});

await test("Given each Example, when the formula runs, then the printed output agrees", async (): Promise<void> => {
  const document = readFileSync(documentUrl, "utf8");
  const module = process.env.RICEMATH_PARAXIAL_WASM;
  assert.ok(module, "RICEMATH_PARAXIAL_WASM must name the wasm module");
  setEngine(await load(await readFile(module)));
  const table = functions as unknown as Record<string, Callable>;
  for (const fn of metadata().functions) {
    const section = sectionOf(document, fn.id);
    const code = section.split("**Example:**")[1]?.split("```text\n")[1]?.split("\n```")[0];
    assert.ok(code, `${fn.id} has an example block`);
    const [formula, printed] = code.split("\n");
    const match = /^=PARAXIAL\.([A-Z0-9_]+)\((.*)\)$/.exec(formula ?? "");
    assert.ok(match, `${fn.id} example is a formula`);
    assert.equal(match[1], fn.id, `${fn.id} example calls its own function`);
    const call = table[fn.id.toLowerCase()];
    assert.ok(call, `${fn.id} is exported`);
    const result = call(...splitArguments(match[2] ?? "").map(parseArgument));
    assert.equal(printed, format(result), `${fn.id} printed output`);
  }
});

await test("Given Quick start, when its calls run, then its values and error agree", async (): Promise<void> => {
  const document = readFileSync(documentUrl, "utf8");
  const quick = document.split("## Quick start\n")[1]?.split("\n## Functions")[0];
  assert.ok(quick, "Quick start exists");
  const module = process.env.RICEMATH_PARAXIAL_WASM;
  assert.ok(module, "RICEMATH_PARAXIAL_WASM must name the wasm module");
  setEngine(await load(await readFile(module)));
  const table = functions as unknown as Record<string, Callable>;
  const formulas = [...quick.matchAll(/^A([12]): =PARAXIAL\.([A-Z0-9_]+)\((.*)\)$/gm)];
  assert.equal(formulas.length, 2, "both worksheet formulas exist");
  for (const match of formulas) {
    const call = table[(match[2] ?? "").toLowerCase()];
    assert.ok(call, "Quick start calls an exported function");
    const result = call(...splitArguments(match[3] ?? "").map(parseArgument));
    const printed = format(result).replace(", ", "   B2: ");
    assert.ok(quick.includes(`A${match[1] ?? ""}: ${printed}`), "Quick start output agrees");
  }
  assert.ok(quick.includes('=IFERROR(PARAXIAL.THIN_LENS(0), "focal length must not be 0")'));
  assert.throws(
    (): number[][] => functions.thin_lens(0),
    (error: unknown): boolean => {
      assert.ok(error instanceof Error && "code" in error);
      assert.ok(quick.includes(String(error.code)) && quick.includes(error.message));
      return true;
    },
    "the error example has the documented cell code and message",
  );
});

await test("Given the Uncertainty section, when read, then it names every _U function and the plain call comes first", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  const part = document.split("\n## Uncertainty\n")[1]?.split("\n## ")[0];
  assert.ok(part, "Uncertainty section exists");
  assert.ok(document.indexOf("\n## Functions\n") < document.indexOf("\n## Uncertainty\n"));
  assert.ok(
    !document.split("\n## Uncertainty\n")[0]?.match(/uncertain|std_dev|standard deviation/i),
  );
  assert.ok(part.includes("Existing formulas do not change."));
  assert.ok(part.includes("cell holds one number"));
  for (const fn of allMetadata().functions.filter((f) => f.id.endsWith("_U")))
    assert.ok(part.includes(`\`${fn.id}\``), `${fn.id} is listed`);
});
