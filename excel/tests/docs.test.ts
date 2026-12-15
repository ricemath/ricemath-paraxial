// Keep the Excel user's reference and executable example in agreement.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import "../examples/example.ts";

const documentUrl = new URL("../../docs/excel.md", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";

function block(document: string, language: string): string {
  const example = document.split(marker)[1];
  assert.ok(example, "Excel example output marker exists");
  const content = example
    .split(`\u0060\u0060\u0060${language}\n`)[1]
    ?.split("\n\u0060\u0060\u0060")[0];
  assert.ok(content, `${language} block follows the example marker`);
  return content + "\n";
}

function compareLines(expected: string, actual: string): void {
  const wanted = expected.trimEnd().split("\n");
  const got = actual.trimEnd().split("\n");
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
    { encoding: "utf8" },
  );
  assert.equal(run.status, 0, run.stderr);
  const expected = block(document, "text");
  compareLines(expected, run.stdout);
  const changed = expected.split("\n");
  changed[1] = `${changed[1] ?? ""} changed`;
  assert.throws((): void => compareLines(changed.join("\n"), run.stdout), /output line 2/);
});

await test("Given the example source, when documented, then its source block is exact", (): void => {
  assert.equal(
    block(readFileSync(documentUrl, "utf8"), "ts"),
    readFileSync(new URL("../examples/example.ts", import.meta.url), "utf8"),
  );
});

await test("Given the metadata, when the reference is read, then every id and section exists", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  const metadata = JSON.parse(
    readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8"),
  ) as { functions: { id: string; parameters: { name: string }[] }[] };
  for (const fn of metadata.functions) {
    const line = document
      .split("\n")
      .find((row: string): boolean => row.startsWith(`| \u0060PARAXIAL.${fn.id}\u0060 |`));
    assert.ok(line, `${fn.id} is documented`);
    for (const parameter of fn.parameters)
      assert.ok(
        line.includes(`\u0060${parameter.name}\u0060`),
        `${fn.id}.${parameter.name} is documented`,
      );
    assert.ok(
      line.includes(`\u0060${fn.id.toLowerCase()}\u0060`),
      `${fn.id} names its Rust function`,
    );
  }
  for (const section of [
    "Status",
    "Functions",
    "Errors",
    "How it works",
    "Build and sideload",
    "Lint and tests",
    "Example",
  ]) {
    assert.ok(document.includes(`## ${section}\n`), `${section} exists`);
  }
  assert.match(document, /owner steps/i);
  assert.doesNotMatch(document, /TODO/);
});
