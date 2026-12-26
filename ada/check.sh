#!/usr/bin/env bash
set -euo pipefail
node --input-type=module <<'ADA_GATE_TESTS'
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdtempSync, readdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import test from 'node:test';
const helper = readFileSync('ada/check.sh', 'utf8').split('# ADA_CHECKS_BEGIN\n')[1].split('# ADA_CHECKS_END')[0];
const tools = ['gprbuild', 'gnatformat', 'gnatcheck', 'gnatprove', 'gprls'];
function run(missing, failure = false) {
  const dir = mkdtempSync(join(tmpdir(), 'ada-gate-'));
  try {
    symlinkSync('/usr/bin/nice', join(dir, 'nice'));
    for (const tool of tools) {
      if (tool === missing) continue;
      writeFileSync(join(dir, tool), `#!/bin/bash\necho '${tool}' "$@"\nexit ${failure ? 9 : 0}\n`, { mode: 0o755 });
    }
    const script = "step() { :; };\n" + helper.replace('"$ADA_BUILD_ROOT/bin/check_api"', 'echo AUnit-ran').replace('"$ADA_BUILD_ROOT/bin/uncertain_check"', 'echo uncertain-ran');
    return spawnSync('/bin/bash', ['-euo', 'pipefail', '-c', script], {
      env: { PATH: dir, ADA_BUILD_ROOT: dir }, encoding: 'utf8', timeout: 5000,
    });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
const tree = (path) => readdirSync(path, { withFileTypes: true }).flatMap((entry) =>
  entry.isDirectory() ? tree(join(path, entry.name)) : [[join(path, entry.name),
    createHash('sha256').update(readFileSync(join(path, entry.name))).digest('hex')]]);
test('Given no gprbuild, when Ada checks run, then all five steps skip and leave ada/ unchanged', () => {
  const before = tree('ada');
  const result = run('gprbuild');
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  assert.deepEqual(result.stdout.match(/^SKIPPED: .+$/gm),
    ['gprbuild', 'gnatformat', 'gnatcheck', 'gnatprove', 'AUnit'].map((tool) => `SKIPPED: ${tool}`));
  assert.deepEqual(tree('ada'), before);
});
test('Given all tools, when checks run, then the configured commands and AUnit run', () => {
  const result = run();
  assert.equal(result.status, 0, result.stderr);
  assert.doesNotMatch(result.stdout, /SKIPPED/);
  assert.match(result.stdout, /gnatformat --check/);
  assert.match(result.stdout, /gnatcheck -P ada\/ricemath_paraxial.gpr/);
  assert.match(result.stdout, /--level=2 --mode=prove --checks-as-errors=on/);
  assert.match(result.stdout, /AUnit-ran/);
});
test('Given a failed Ada build, when checks run, then the gate fails', () => {
  assert.equal(run(undefined, true).status, 9);
});
ADA_GATE_TESTS
# ADA_CHECKS_BEGIN
step() { printf "== %s\n" "$*"; }
export ADA_BUILD_ROOT="${ADA_BUILD_ROOT:-$PWD/target/ada}"
ada_available() { command -v gprbuild >/dev/null 2>&1 && command -v "$1" >/dev/null 2>&1; }
skip() { printf 'SKIPPED: %s\n' "$1"; }
ada_run() {
  if ada_available "$1"; then nice -n 10 "$@"; else skip "$1"; fi
}
step "Ada: build with warnings as errors"
ada_run gprbuild -p -j2 -P ada/ricemath_paraxial.gpr
step "Ada: gnatformat --check"
(shopt -s nullglob; ada_run gnatformat --check ada/{src,tests}/*.{ads,adb})
step "Ada: gnatcheck"
gnatcheck_run() {
  local rc=0 msg f
  msg=$(nice -n 10 gnatcheck -P ada/ricemath_paraxial.gpr -U -o="$ADA_BUILD_ROOT/gnatcheck.out" -rules -from="$PWD/ada/gnatcheck.rules" 2>&1) || rc=$?
  if [ "$rc" -ne 0 ]; then
    echo "gnatcheck failed with exit code $rc"
    for f in "$ADA_BUILD_ROOT/gnatcheck.out" "$ADA_BUILD_ROOT"/obj/gnatcheck.out; do
      if [ -s "$f" ]; then cat "$f"; break; fi
    done
    printf '%s\n' "$msg"
    return "$rc"
  fi
  printf '%s\n' "$msg"
}
if ada_available gnatcheck; then gnatcheck_run; else skip gnatcheck; fi
step "Ada: SPARK silver (absence of runtime errors), level 2"
ada_run gnatprove -P ada/ricemath_paraxial.gpr -j2 --level=2 --mode=prove --checks-as-errors=on --warnings=error
step "Ada: AUnit tests for Float and Long_Float"
if ada_available gprls \
  && gprls -aP/usr/share/gpr -P aunit >/dev/null 2>&1; then
  printf '%s\n' 'with "aunit";' "with \"$PWD/ada/ricemath_paraxial.gpr\";" \
    'project Tests is' \
    "   for Source_Dirs use (\"$PWD/ada/tests\", \"$PWD/ada/examples\");" \
    '   for Object_Dir use "tests";' '   for Exec_Dir use "bin";' \
    '   for Main use ("check_api.adb", "paraxial_demo.adb", "uncertain_check.adb");' \
    '   package Compiler renames Ricemath_Paraxial.Compiler;' \
    'end Tests;' > "$ADA_BUILD_ROOT/tests.gpr"
  nice -n 10 gprbuild -p -j2 -P "$ADA_BUILD_ROOT/tests.gpr"
  "$ADA_BUILD_ROOT/bin/check_api"
  "$ADA_BUILD_ROOT/bin/uncertain_check"
else
  skip AUnit
fi
# ADA_CHECKS_END
