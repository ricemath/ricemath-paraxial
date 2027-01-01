set -euo pipefail

bin="$PWD/target/language-gate-tools/bin"
mkdir -p "$bin"
for name in bash dirname readlink; do
  ln -sf "$(command -v "$name")" "$bin/$name"
done
path="$bin"

failed=0
for entry in "kotlin kotlinc" "php php" "swift swift" "vb dotnet"; do
  read -r folder tool <<<"$entry"
  output="$PWD/target/language-gate-tools/$folder.out"
  set +e
  PATH="$path" bash "$PWD/$folder/gate.sh" >"$output" 2>&1
  status=$?
  set -e
  if [ "$status" -ne 1 ] || ! grep -Fxq "MISSING TOOL: $tool" "$output"; then
    echo "Language gate tool check failed for $folder (status $status)" >&2
    cat "$output" >&2
    failed=1
  fi
done

if grep -nE 'S[K]IPPED' kotlin/gate.sh php/gate.sh swift/gate.sh vb/gate.sh; then
  echo "Language gate scripts contain skipped-check wording" >&2
  failed=1
fi

if [ "$failed" -ne 0 ]; then
  exit 1
fi
echo "Language gate scripts fail clearly when their required tool is missing"
