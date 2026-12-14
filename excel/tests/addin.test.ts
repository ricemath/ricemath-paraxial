// Given the add-in files, prove metadata, manifest and function map agree, without Excel.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
import { bindings } from "../src/register.ts";

const excel = join(import.meta.dirname, "..");
const tool = join(excel, "tools", "addin.mjs");

function run(...args: string[]): { status: number | null; stderr: string } {
  const result = spawnSync(process.execPath, [tool, ...args], { encoding: "utf8" });
  return { status: result.status, stderr: result.stderr };
}

function copy(): string {
  const dir = mkdtempSync(join(tmpdir(), "addin-"));
  for (const name of ["src", "generated", "manifest.xml", "package.json"] as const) {
    cpSync(join(excel, name), join(dir, name), { recursive: true });
  }
  return dir;
}

await test("functions.json is current and holds 49 functions", () => {
  assert.equal(run("functions-json", "--check").status, 0);
  const text = readFileSync(join(excel, "generated", "functions.json"), "utf8");
  assert.equal((JSON.parse(text) as { functions: unknown[] }).functions.length, 49);
});

await test("one changed @param makes --check fail and name the function", () => {
  const dir = copy();
  const file = join(dir, "src", "functions.ts");
  const source = readFileSync(file, "utf8");
  const marker = "@param waist Input";
  assert.ok(source.includes(marker));
  writeFileSync(file, source.replace(marker, "@param waist Changed input"));
  const result = run("functions-json", "--check", "--root", dir);
  assert.equal(result.status, 1);
  assert.match(result.stderr, /WAIST_AFTER_SYSTEM/);
});

await test("a @param without text fails and names the function", () => {
  const dir = copy();
  const file = join(dir, "src", "functions.ts");
  const source = readFileSync(file, "utf8");
  writeFileSync(file, source.replace(/@param q Beam [^\n]*/, "@param q"));
  const result = run("functions-json", "--root", dir);
  assert.equal(result.status, 1);
  assert.match(result.stderr, /TRANSFORM_Q/);
});

await test("the manifest passes, and a wrong namespace or a missing resource fails", () => {
  assert.equal(run("check-manifest").status, 0);
  const manifest = readFileSync(join(excel, "manifest.xml"), "utf8");
  const dir = copy();
  writeFileSync(
    join(dir, "manifest.xml"),
    manifest.replace('DefaultValue="PARAXIAL"', 'DefaultValue="OTHER"'),
  );
  assert.equal(run("check-manifest", "--root", dir).status, 1);
  writeFileSync(join(dir, "manifest.xml"), manifest.replace("src/register.js", "src/missing.js"));
  const missing = run("check-manifest", "--root", dir);
  assert.equal(missing.status, 1);
  assert.match(missing.stderr, /missing\.js/);
});

await test("the register map holds every id of functions.json and no other", () => {
  const text = readFileSync(join(excel, "generated", "functions.json"), "utf8");
  const parsed = JSON.parse(text) as { functions: { id: string }[] };
  const ids = parsed.functions.map((f): string => f.id).sort();
  assert.deepEqual(Object.keys(bindings).sort(), ids);
});

for (const [label, before, after] of [
  ["unquoted attribute", 'lifetime="long"', "lifetime=long"],
  ["unresolved resource", 'resid="Functions.Script.Url"', 'resid="Absent.Url"'],
  [
    "empty resource URL",
    'DefaultValue="https://localhost:3000/excel/src/register.js"',
    'DefaultValue=""',
  ],
] as const) {
  await test(`manifest rejects ${label}`, () => {
    const dir = copy();
    const path = join(dir, "manifest.xml");
    writeFileSync(path, readFileSync(path, "utf8").replace(before, after));
    assert.equal(run("check-manifest", "--root", dir).status, 1);
  });
}

await test("metadata rejects a function with no description", () => {
  const dir = copy();
  const file = join(dir, "src", "functions.ts");
  writeFileSync(
    file,
    readFileSync(file, "utf8").replace(
      "Transform the Gaussian beam parameter through a ray transfer matrix.",
      "",
    ),
  );
  const result = run("functions-json", "--root", dir);
  assert.equal(result.status, 1);
  assert.match(result.stderr, /TRANSFORM_Q.*no description/);
});
