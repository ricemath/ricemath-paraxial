# demand-938a294e: npm package @ricemath/paraxial

Plan: make wasm/js an installable npm package (package.json files/version/publishConfig), load() with no argument reads paraxial.wasm next to paraxial.js,
wasm/build-npm.sh builds and copies the .wasm and licence files (git-ignored), README, npm.yml with OIDC trusted publishing,
and wasm/tests/package.mjs that packs, installs offline and calls load().

- package.json, .gitignore, build-npm.sh written (heredoc in Bash was denied; used Write). Next: load() with no argument.
- load() no-arg (file: URL -> node:fs/promises, else fetch; module names in variables so tsc without Node types passes), README, npm.yml, package.mjs written.
- node --test wasm/tests/package.mjs: 2 pass in 1.5 s; tsc lint OK. Next: full tools/gate.sh.
- Gate failed at wasm/tests/check-types.mjs (asserted "private": true); changed it to assert no private key and public access. Gate: GATE GREEN.
- Replay with the packaged wasm/js/paraxial.wasm (the npm.yml step) passes; copied files are git-ignored. Done.
- 2026-12-07T23:09:06Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-938a294e339a47bea1e94bf0dbfdb4bb.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/package.json, wasm/js/paraxial.d.ts, wasm/js/paraxial.js, wasm/tests/package.mjs.
- 2026-12-07T23:11:07Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-938a294e339a47bea1e94bf0dbfdb4bb.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/package.json, wasm/js/paraxial.d.ts, wasm/js/paraxial.js, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
- 2026-12-07T23:12:08Z launcher: no commit for 60 s; 362 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-938a294e339a47bea1e94bf0dbfdb4bb.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/package.json, wasm/js/paraxial.d.ts, wasm/js/paraxial.js, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
- 2026-12-07T23:13:08Z launcher: no commit for 60 s; 422 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-938a294e339a47bea1e94bf0dbfdb4bb.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/package.json, wasm/js/paraxial.d.ts, wasm/js/paraxial.js, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
- 2026-12-07T23:14:09Z launcher: no commit for 60 s; 483 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-938a294e339a47bea1e94bf0dbfdb4bb.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/package.json, wasm/js/paraxial.d.ts, wasm/js/paraxial.js, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
- 2026-12-07T23:15:09Z launcher: no commit for 60 s; 543 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-938a294e339a47bea1e94bf0dbfdb4bb.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/package.json, wasm/js/paraxial.d.ts, wasm/js/paraxial.js, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
- 2026-12-07T23:16:09Z launcher: no commit for 60 s; 604 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-938a294e339a47bea1e94bf0dbfdb4bb.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/package.json, wasm/js/paraxial.d.ts, wasm/js/paraxial.js, wasm/tests/check-types.mjs, wasm/tests/package.mjs.
