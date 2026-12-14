// Add-in tooling: functions.json from the JSDoc, manifest check, and the add-in build. Standard library only.
import { execFileSync } from "node:child_process";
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

const here = dirname(fileURLToPath(import.meta.url));
const defaultRoot = resolve(here, "..");
const WASM_NAME = "ricemath_paraxial_wasm.wasm";
// Files the build writes, relative to the build output; every manifest URL must name one of them.
const BUILD_FILES = [
  "excel/src/functions.html",
  "excel/src/register.js",
  "excel/src/" + WASM_NAME,
  "excel/generated/functions.json",
];

function dimension(type) {
  return type === "number" ? "scalar" : "matrix";
}

function parseFunctions(root) {
  const dir = join(root, "src");
  const out = [];
  const files = readdirSync(dir).filter((f) => f.endsWith(".ts") && !f.endsWith(".d.ts"));
  for (const file of files.sort()) {
    const source = readFileSync(join(dir, file), "utf8");
    const re = /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\(([\s\S]*?)\)\s*:\s*([^{=]+?)\s*\{/g;
    for (const m of source.matchAll(re)) {
      if (!m[1].includes("@customfunction")) continue;
      const lines = m[1].split("\n").map((l) => l.replace(/^\s*\*?\s?/, ""));
      const parts = lines.join(" ").split(/(?:^|\s)@(customfunction|param|returns)\s/);
      const description = parts[0].replace(/\s+/g, " ").trim();
      const tags = [];
      for (let i = 1; i < parts.length; i += 2) {
        tags.push([parts[i], (parts[i + 1] ?? "").replace(/\s+/g, " ").trim()]);
      }
      const id = tags.find((t) => t[0] === "customfunction")?.[1].split(" ")[0];
      const fail = (why) => {
        throw new Error(`${id ?? m[2]}: ${why}`);
      };
      if (!id) fail("no function name after @customfunction");
      if (!description) fail("no description");
      const signature = [...m[3].matchAll(/(\w+)\s*:\s*(number(?:\[\])*)/g)];
      const docs = tags.filter((t) => t[0] === "param");
      if (docs.length !== signature.length) fail("@param count differs from the signature");
      const parameters = signature.map((s, i) => {
        const [name, ...rest] = docs[i][1].split(" ");
        if (name !== s[1]) fail(`@param ${name} differs from parameter ${s[1]}`);
        if (rest.length === 0) fail(`@param ${name} has no text`);
        const text = rest.join(" ");
        return { name, description: text, type: "number", dimensionality: dimension(s[2]) };
      });
      const returns = tags.find((t) => t[0] === "returns");
      if (!returns || !returns[1]) fail("no @returns text");
      const result = { type: "number", dimensionality: dimension(m[4]) };
      out.push({ id, name: id, description, parameters, result });
    }
  }
  return out;
}

function functionsJson(root, check) {
  const text = JSON.stringify({ functions: parseFunctions(root) }, null, 2) + "\n";
  const target = join(root, "generated", "functions.json");
  if (!check) {
    mkdirSync(dirname(target), { recursive: true });
    writeFileSync(target, text);
    return;
  }
  const have = existsSync(target) ? readFileSync(target, "utf8").split("\n") : [];
  const want = text.split("\n");
  for (let i = 0; i < Math.max(have.length, want.length); i += 1) {
    if (have[i] === want[i]) continue;
    let owner = "(none)";
    for (let j = Math.min(i, want.length - 1); j >= 0; j -= 1) {
      const hit = /"id": "(\w+)"/.exec(want[j]);
      if (hit) {
        owner = hit[1];
        break;
      }
    }
    const seen = `have ${JSON.stringify(have[i])}, want ${JSON.stringify(want[i])}`;
    throw new Error(`functions.json differs at line ${i + 1} (function ${owner}): ${seen}`);
  }
}

function checkManifest(root) {
  const xml = readFileSync(join(root, "manifest.xml"), "utf8").replace(/<!--[\s\S]*?-->/g, "");
  const stack = [];
  const tags = /<(\/?)([\w:]+)((?:\s+[\w:.-]+="[^"<>]*")*\s*)(\/?)>/g;
  const remainder = xml.replace(/<\?xml[^?]*\?>/, "").replace(tags, "");
  if (/[<>]/.test(remainder)) throw new Error("manifest.xml: malformed XML");
  let roots = 0;
  for (const t of xml.matchAll(tags)) {
    if (!t[1] && stack.length === 0) roots += 1;
    if (t[4]) continue;
    if (!t[1]) stack.push(t[2]);
    else if (stack.pop() !== t[2]) throw new Error(`manifest.xml: unbalanced tag ${t[2]}`);
  }
  if (roots !== 1) throw new Error("manifest.xml: expected one root element");
  if (stack.length) throw new Error(`manifest.xml: unclosed tag ${stack.pop()}`);
  const id = /<Id>([^<]*)<\/Id>/.exec(xml)?.[1] ?? "";
  if (!/^[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}$/i.test(id)) {
    throw new Error("manifest.xml: Id is not a GUID");
  }
  if (!/<bt:String id="Functions\.Namespace"[^>]*DefaultValue="PARAXIAL"/.test(xml)) {
    throw new Error("manifest.xml: namespace is not PARAXIAL");
  }
  const version = JSON.parse(readFileSync(join(root, "package.json"), "utf8")).version;
  if (/<Version>([^<]*)<\/Version>/.exec(xml)?.[1] !== version + ".0") {
    throw new Error(`manifest.xml: Version is not ${version}.0`);
  }
  const ids = new Set([...xml.matchAll(/\bid="([^"]+)"/g)].map((m) => m[1]));
  for (const ref of xml.matchAll(/\bresid="([^"]+)"/g)) {
    if (!ids.has(ref[1])) throw new Error(`manifest.xml: missing resource ${ref[1]}`);
  }
  for (const url of xml.matchAll(/<bt:Url\b[^>]*>/g)) {
    const value = /DefaultValue="([^"]+)"/.exec(url[0])?.[1];
    if (!value) throw new Error("manifest.xml: missing resource URL");
  }
  for (const u of xml.matchAll(/(?:DefaultValue|Url)="(https?:\/\/[^"]*)"/g)) {
    const path = new URL(u[1]).pathname.slice(1);
    if (!BUILD_FILES.includes(path)) {
      throw new Error(`manifest.xml: ${u[1]} is not a file the build writes`);
    }
  }
}

function build(out) {
  const repo = resolve(defaultRoot, "..");
  const dist = resolve(out);
  checkManifest(defaultRoot);
  functionsJson(defaultRoot, true);
  const tsc = ["-p", join(defaultRoot, "tsconfig.json"), "--outDir", dist, "--rootDir", repo];
  execFileSync("tsc", tsc, { stdio: "inherit" });
  const put = (from, to) => {
    mkdirSync(dirname(join(dist, to)), { recursive: true });
    copyFileSync(from, join(dist, to));
  };
  put(join(repo, "wasm/js/paraxial.js"), "wasm/js/paraxial.js");
  const wasm = join(repo, "target/wasm", WASM_NAME);
  if (existsSync(wasm)) put(wasm, "excel/src/" + WASM_NAME);
  else throw new Error(`required wasm artifact is missing: ${wasm}`);
  put(join(defaultRoot, "src/functions.html"), "excel/src/functions.html");
  put(join(defaultRoot, "generated/functions.json"), "excel/generated/functions.json");
  put(join(defaultRoot, "manifest.xml"), "excel/manifest.xml");
  const need = ["excel/src/functions.js", "wasm/js/paraxial.js", "excel/manifest.xml"];
  for (const f of [...need, ...BUILD_FILES.filter((f) => !f.endsWith(".wasm"))]) {
    if (!existsSync(join(dist, f))) throw new Error(`build: missing ${f}`);
  }
}

const [command, ...args] = process.argv.slice(2);
const at = args.indexOf("--root");
const root = at >= 0 ? resolve(args[at + 1]) : defaultRoot;
try {
  if (command === "functions-json") functionsJson(root, args.includes("--check"));
  else if (command === "check-manifest") checkManifest(root);
  else if (command === "build" && args[0]) build(args[0]);
  else throw new Error("usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(`addin: ${error.message}`);
  process.exit(1);
}
