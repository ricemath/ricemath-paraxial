// Ada gate regressions use isolated tool stubs and finish in seconds.
import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { mkdtempSync, readdirSync, readFileSync, rmSync, symlinkSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join, resolve } from 'node:path';
import test from 'node:test';

const helper = resolve('ada/check.sh');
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
    const script = readFileSync(helper, 'utf8').replace('"$ADA_BUILD_ROOT/bin/check_api"', 'echo AUnit-ran');
    return spawnSync('/bin/bash', ['-c', script], {
      env: { PATH: dir }, encoding: 'utf8', timeout: 5000,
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
