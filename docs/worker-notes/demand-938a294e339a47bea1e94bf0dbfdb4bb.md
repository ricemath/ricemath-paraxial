# demand-938a294e: npm package @ricemath/paraxial

Plan: make wasm/js an installable npm package (package.json files/version/publishConfig), load() with no argument reads paraxial.wasm next to paraxial.js,
wasm/build-npm.sh builds and copies the .wasm and licence files (git-ignored), README, npm.yml with OIDC trusted publishing,
and wasm/tests/package.mjs that packs, installs offline and calls load().

- package.json, .gitignore, build-npm.sh written (heredoc in Bash was denied; used Write). Next: load() with no argument.
