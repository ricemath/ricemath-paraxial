#!/usr/bin/env bash
# Keep generated projects and build products under target/ada.
set -euo pipefail
node --input-type=module <<'ADA_GATE_TESTS'
// Ada gate regressions use isolated tool stubs and finish in seconds.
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
    // The stub builder must not run a real executable.
    const script = helper.replace('"$ADA_BUILD_ROOT/bin/check_api"', 'echo AUnit-ran');
    return spawnSync('/bin/bash', ['-euo', 'pipefail', '-c', script], {
      env: { PATH: dir, ADA_BUILD_ROOT: dir }, encoding: 'utf8', timeout: 5000,
    });
  } finally {
    rmSync(dir, { recursive: true, force: true });
  }
}
function tree(path) {
  return readdirSync(path, { withFileTypes: true }).flatMap((entry) => {
    const full = join(path, entry.name);
    return entry.isDirectory() ? tree(full)
      : [[full, createHash('sha256').update(readFileSync(full)).digest('hex')]];
  });
}
test('Given no gprbuild, when Ada checks run, then all five steps skip and leave ada/ unchanged', () => {
  const before = tree('ada');
  const result = run('gprbuild');
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  assert.deepEqual(result.stdout.match(/^SKIPPED: .+$/gm),
    ['gprbuild', 'gnatformat', 'gnatcheck', 'gnatprove', 'AUnit'].map((tool) => `SKIPPED: ${tool}`));
  assert.deepEqual(tree('ada'), before);
});
for (const tool of tools.filter((name) => name !== 'gprbuild')) {
  test(`Given no ${tool}, when Ada checks run, then its step skips`, () => {
    const result = run(tool);
    assert.equal(result.status, 0, result.stderr);
    assert.match(result.stdout, new RegExp(`^SKIPPED: ${tool === 'gprls' ? 'AUnit' : tool}$`, 'm'));
  });
}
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
  const result = run(undefined, true);
  assert.equal(result.status, 9);
});
ADA_GATE_TESTS

# ADA_CHECKS_BEGIN
export ADA_BUILD_ROOT="${ADA_BUILD_ROOT:-$PWD/target/ada}"
skip() { printf 'SKIPPED: %s\n' "$1"; }

printf '\n== Ada: build with warnings as errors\n'
if command -v gprbuild >/dev/null 2>&1; then
  nice -n 10 gprbuild -p -j2 -P ada/ricemath_paraxial.gpr
else
  skip gprbuild
fi

printf '\n== Ada: gnatformat --check\n'
if command -v gprbuild >/dev/null 2>&1 && command -v gnatformat >/dev/null 2>&1; then
  nice -n 10 gnatformat --check ada/src/*.ads ada/src/*.adb ada/tests/*.ads ada/tests/*.adb
else
  skip gnatformat
fi

printf '\n== Ada: gnatcheck\n'
if command -v gprbuild >/dev/null 2>&1 && command -v gnatcheck >/dev/null 2>&1; then
  nice -n 10 gnatcheck -P ada/ricemath_paraxial.gpr \
    -U -o="$ADA_BUILD_ROOT/gnatcheck.out" -rules -from=ada/gnatcheck.rules
else
  skip gnatcheck
fi

printf '\n== Ada: SPARK silver (absence of runtime errors), level 2\n'
if command -v gprbuild >/dev/null 2>&1 && command -v gnatprove >/dev/null 2>&1; then
  nice -n 10 gnatprove -P ada/ricemath_paraxial.gpr -j2 \
    --level=2 --mode=prove --checks-as-errors=on --warnings=error
else
  skip gnatprove
fi

printf '\n== Ada: AUnit tests for Float and Long_Float\n'
if command -v gprbuild >/dev/null 2>&1 && command -v gprls >/dev/null 2>&1 \
  && gprls -aP/usr/share/gpr -P aunit >/dev/null 2>&1; then
  # The test project is generated beside its build products.
  printf '%s\n' 'with "aunit";' "with \"$PWD/ada/ricemath_paraxial.gpr\";" \
    'project Tests is' \
    "   for Source_Dirs use (\"$PWD/ada/tests\");" \
    '   for Object_Dir use "tests";' '   for Exec_Dir use "bin";' \
    '   for Main use ("check_api.adb");' \
    '   package Compiler renames Ricemath_Paraxial.Compiler;' \
    'end Tests;' > "$ADA_BUILD_ROOT/tests.gpr"
  # The package body runs the suite during elaboration; there is no main procedure.
  nice -n 10 gprbuild -p -j2 -P "$ADA_BUILD_ROOT/tests.gpr" -bargs -z
  "$ADA_BUILD_ROOT/bin/check_api"
else
  skip AUnit
fi
# ADA_CHECKS_END
