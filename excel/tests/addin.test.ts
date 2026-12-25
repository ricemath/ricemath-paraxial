// Given the add-in sources, prove metadata, manifest and registration checks without Excel.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { registrations } from "../src/register.ts";

const excel = fileURLToPath(new URL("..", import.meta.url));
const tool = join(excel, "tools/addin.mjs");
interface Metadata {
  functions: { id: string }[];
}

function copy(): string {
  const dir = mkdtempSync(join(tmpdir(), "addin-"));
  cpSync(excel, dir, { recursive: true, filter: (path) => !path.includes("node_modules") });
  return dir;
}

function addin(root: string, ...args: string[]): { status: number | null; text: string } {
  const run = spawnSync(process.execPath, [tool, ...args, "--root", root], { encoding: "utf8" });
  return { status: run.status, text: run.stdout + run.stderr };
}

function edit(root: string, file: string, from: string, to: string): void {
  const path = join(root, file);
  const text = readFileSync(path, "utf8");
  assert.ok(text.includes(from), `${from} is in ${file}`);
  writeFileSync(path, text.replace(from, to));
}

await test("functions.json matches the JSDoc and holds 54 plain and 47 _U functions", () => {
  const run = addin(excel, "functions-json", "--check");
  assert.equal(run.status, 0, run.text);
  const metadata = JSON.parse(
    readFileSync(join(excel, "generated/functions.json"), "utf8"),
  ) as Metadata;
  assert.equal(metadata.functions.length, 101);
});

await test("one changed @param makes --check fail and name the function", () => {
  const root = copy();
  try {
    edit(
      root,
      "src/functions.ts",
      "@param q Beam [re,im] in the same",
      "@param q Changed text in the same",
    );
    const run = addin(root, "functions-json", "--check");
    assert.notEqual(run.status, 0);
    assert.match(run.text, /differs at line/);
    assert.match(run.text, /TRANSFORM_Q|Changed text/);
  } finally {
    rmSync(root, { recursive: true });
  }
});

await test("a @param without text fails and names the function", () => {
  const root = copy();
  try {
    edit(
      root,
      "src/functions.ts",
      "@param q Beam [re,im] in the same length unit; finite parts, im positive.",
      "@param q",
    );
    const run = addin(root, "functions-json");
    assert.notEqual(run.status, 0);
    assert.match(run.text, /TRANSFORM_Q: @param q has no text/);
  } finally {
    rmSync(root, { recursive: true });
  }
});

await test("the manifest passes, and a wrong namespace or missing resource fails", () => {
  assert.equal(addin(excel, "check-manifest").status, 0);
  const wrong = copy();
  const missing = copy();
  try {
    edit(
      wrong,
      "manifest.xml",
      'id="Functions.Namespace" DefaultValue="PARAXIAL"',
      'id="Functions.Namespace" DefaultValue="OTHER"',
    );
    const first = addin(wrong, "check-manifest");
    assert.notEqual(first.status, 0);
    assert.match(first.text, /namespace/);
    edit(missing, "manifest.xml", "generated/functions.json", "generated/absent.json");
    const second = addin(missing, "check-manifest");
    assert.notEqual(second.status, 0);
    assert.match(second.text, /absent\.json/);
  } finally {
    rmSync(wrong, { recursive: true });
    rmSync(missing, { recursive: true });
  }
});

await test("the map of register.ts holds every id of functions.json and no other", () => {
  const metadata = JSON.parse(
    readFileSync(join(excel, "generated/functions.json"), "utf8"),
  ) as Metadata;
  assert.deepEqual(Object.keys(registrations).sort(), metadata.functions.map((f) => f.id).sort());
});
