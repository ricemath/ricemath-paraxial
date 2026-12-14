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

const helper = readFileSync('ada/check.sh', 'utf8').split('# ADA_CHECKS_BEGIN\n')[1].split('# ADA_CHECKS_END
