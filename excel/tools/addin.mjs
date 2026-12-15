// Add-in tool (Node standard library only): functions-json [--check], check-manifest, build <out>.
// Option --root <dir> points the tool at another copy of the excel folder (the tests use it).
import { spawnSync } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  writeFileSync,
} from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const SCALAR = { number: "scalar", "number[][]": "matrix" };
const ORIGIN = "https://localhost:3000/excel/";
// Files below the excel folder that the build writes and that the manifest may name.
const BUILT = ["src/functions.html", "src/register.js", "generated/functions.json"];

function fail(message) {
  throw new Error(message);
}

function shape(type, where) {
  return SCALAR[type] ?? fail(`${where}: unsupported type ${type}`);
}

function parseBlock(block, signature, file) {
  const flat = block
    .split("\n")
    .map((line) => line.replace(/^\s*\*\s?/, "").trim())
    .join(" ");
  const [first, ...rest] = flat.split(/(?:^|\s)@(?=\w)/);
  const prose = first.trim() ? [first.trim()] : [];
  const tags = rest.map((part) =>
    /^(\w+)\s*([\s\S]*)$/
      .exec(part)
      .slice(1, 3)
      .map((s) => s.trim()),
  );
  const id = tags.find(([name]) => name === "customfunction")?.[1].trim();
  if (!id) return undefined;
  if (block.includes("Reserved ABI member")) return undefined;
  const [, fn, rawParams, rawResult] = signature;
  if (fn.toUpperCase() !== id) fail(`${id}: function ${fn} in ${file} does not match the id`);
  if (prose.length === 0) fail(`${id}: the JSDoc block has no description`);
  const docs = new Map(
    tags
      .filter(([name]) => name === "param")
      .map(([, text]) => /^(\w+)\s*(.*)$/.exec(text)?.slice(1)),
  );
  const parameters = rawParams
    .split(",")
    .map((part) => part.trim())
    .filter(Boolean)
    .map((part) => {
      const [name, type] = part.split(":").map((piece) => piece.trim());
      if (!docs.get(name)) fail(`${id}: @param ${name} has no text`);
      return {
        name,
        description: docs.get(name),
        type: "number",
        dimensionality: shape(type, `${id}.${name}`),
      };
    });
  const result = { type: "number", dimensionality: shape(rawResult.trim(), `${id} result`) };
  return { id, name: id, description: prose.join(" "), parameters, result };
}

function readFunctions(root) {
  const dir = join(root, "src");
  const found = [];
  const pattern =
    /\/\*\*((?:(?!\*\/)[\s\S])*)\*\/\s*export function (\w+)\(([\s\S]*?)\):\s*([^{]+?)\s*\{/g;
  for (const file of readdirSync(dir)
    .filter((name) => name.endsWith(".ts"))
    .sort()) {
    const text = readFileSync(join(dir, file), "utf8");
    for (const match of text.matchAll(pattern)) {
      const entry = parseBlock(match[1], match.slice(1), file);
      if (entry) found.push(entry);
    }
  }
  return found;
}

function functionsJson(root, check) {
  const text = `${JSON.stringify({ functions: readFunctions(root) }, null, 2)}\n`;
  const path = join(root, "generated", "functions.json");
  if (check) {
    const have = (existsSync(path) ? readFileSync(path, "utf8") : "").split("\n");
    const want = text.split("\n");
    for (let i = 0; i < Math.max(have.length, want.length); i += 1) {
      if (have[i] !== want[i]) {
        fail(`functions.json differs at line ${i + 1}: expected ${want[i]} but found ${have[i]}`);
      }
    }
    console.log(
      `functions.json matches the JSDoc (${JSON.parse(text).functions.length} functions)`,
    );
    return;
  }
  mkdirSync(dirname(path), { recursive: true });
  writeFileSync(path, text);
}

function checkWellFormed(xml) {
  const stack = [];
  const stripped = xml.replace(/<!--[\s\S]*?-->/g, "").replace(/<\?[\s\S]*?\?>/g, "");
  for (const [tag, closing, name, selfClosing] of [
    ...stripped.matchAll(/<(\/?)([\w:.-]+)[^>]*?(\/?)>/g),
  ].map((m) => [m[0], m[1], m[2], m[3]])) {
    if (selfClosing) continue;
    if (!closing) stack.push(name);
    else if (stack.pop() !== name) fail(`manifest is not well formed near ${tag}`);
  }
  if (stack.length > 0) fail(`manifest is not well formed: ${stack.pop()} is not closed`);
}

function checkManifest(root) {
  const xml = readFileSync(join(root, "manifest.xml"), "utf8");
  checkWellFormed(xml);
  const id = /<Id>([^<]*)<\/Id>/.exec(xml)?.[1] ?? "";
  if (!/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(id)) {
    fail(`manifest Id is not a GUID: ${id}`);
  }
  const version = /<Version>([^<]*)<\/Version>/.exec(xml)?.[1];
  const wanted = `${JSON.parse(readFileSync(join(root, "package.json"), "utf8")).version}.0`;
  if (version !== wanted) fail(`manifest Version ${version} is not ${wanted}`);
  const namespace = /id="Functions\.Namespace"[^>]*DefaultValue="([^"]*)"/.exec(xml)?.[1];
  if (namespace !== "PARAXIAL") fail(`manifest namespace is ${namespace}, not PARAXIAL`);
  if (!/<Runtime [^>]*lifetime="long"/.test(xml))
    fail("manifest has no Runtime with lifetime long");
  for (const [, url] of xml.matchAll(/DefaultValue="(https?:\/\/[^"]*)"/g)) {
    const relative = url.startsWith(ORIGIN) ? url.slice(ORIGIN.length) : "";
    if (!BUILT.includes(relative)) fail(`manifest URL ${url} is not a file the build writes`);
  }
  console.log("manifest ok");
}

function run(command, args) {
  const result = spawnSync(command, args, { stdio: "inherit" });
  if (result.status !== 0) fail(`${command} failed`);
}

function build(root, out) {
  const repo = resolve(root, "..");
  checkManifest(root);
  functionsJson(root, true);
  run("tsc", [
    "-p",
    join(root, "tsconfig.json"),
    "--outDir",
    out,
    "--rootDir",
    repo,
    "--noEmit",
    "false",
  ]);
  const copies = [
    [join(repo, "wasm/js/paraxial.js"), join(out, "wasm/js/paraxial.js")],
    [join(root, "src/functions.html"), join(out, "excel/src/functions.html")],
    [join(root, "generated/functions.json"), join(out, "excel/generated/functions.json")],
    [join(root, "manifest.xml"), join(out, "excel/manifest.xml")],
  ];
  const wasm = join(repo, "target/wasm/ricemath_paraxial_wasm.wasm");
  if (existsSync(wasm)) copies.push([wasm, join(out, "excel/src/ricemath_paraxial_wasm.wasm")]);
  else console.log("SKIPPED: ricemath_paraxial_wasm.wasm is not built, the module is not copied");
  for (const [from, to] of copies) {
    mkdirSync(dirname(to), { recursive: true });
    copyFileSync(from, to);
  }
  for (const relative of ["manifest.xml", ...BUILT]) {
    if (!existsSync(join(out, "excel", relative))) fail(`build output is missing ${relative}`);
  }
  console.log(`built ${out}`);
}

function main(argv) {
  const args = [...argv];
  let root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
  const at = args.indexOf("--root");
  if (at >= 0) root = resolve(args.splice(at, 2)[1]);
  const [command, option] = args;
  if (command === "functions-json") functionsJson(root, option === "--check");
  else if (command === "check-manifest") checkManifest(root);
  else if (command === "build" && option) build(root, resolve(option));
  else
    fail("usage: addin.mjs functions-json [--check] | check-manifest | build <out> [--root <dir>]");
}

try {
  main(process.argv.slice(2));
} catch (error) {
  console.error(`addin: ${error.message}`);
  process.exitCode = 1;
}
