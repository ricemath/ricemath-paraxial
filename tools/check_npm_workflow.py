"""Check .github/workflows/npm.yml: only a tag publishes; a manual run is a dry run.

Standard library only. Usage: python3 -I tools/check_npm_workflow.py FILE | --self-test
Each failure prints the file, the line and the rule. Exit 0 when the file passes.
"""

import re
import sys
from pathlib import Path

PIN = re.compile(r"uses:\s*\S+@[0-9a-f]{40}(\s|$)")
PUBLISH = re.compile(r"\bnpm publish\b")
DRY_RUN = re.compile(r"\bnpm publish\b.*--dry-run\b")
TAG_IF = "github.ref_type == 'tag'"
NPM_TAG_IF = "startsWith(github.ref_name, 'npm-v')"
ENVIRONMENT = re.compile(r"^    environment:\s*npm\s*$", re.MULTILINE)


def split_jobs(lines: list[str]) -> dict[str, list[int]]:
    """Return {job name: [line indexes of the job body]}."""
    jobs: dict[str, list[int]] = {}
    in_jobs = False
    name = None
    for index, line in enumerate(lines):
        if line == "jobs:":
            in_jobs = True
        elif not in_jobs:
            continue
        elif re.match(r"^  [A-Za-z0-9_-]+:\s*$", line):
            name = line.strip()[:-1]
            jobs[name] = []
        elif name is not None:
            jobs[name].append(index)
    return jobs


def split_steps(lines: list[str], body: list[int]) -> list[list[int]]:
    """Group the body line indexes of one job into steps."""
    steps: list[list[int]] = []
    for index in body:
        if re.match(r"^      - ", lines[index]):
            steps.append([index])
        elif steps:
            steps[-1].append(index)
    return steps


def tag_errors(lines: list[str]) -> list[tuple[int, str]]:
    """Check the tag trigger patterns and the pins of every uses: line."""
    errors: list[tuple[int, str]] = []
    for index, line in enumerate(lines):
        if re.match(r"^\s*tags:\s*\[", line):
            patterns = re.findall(r"'([^']*)'|\"([^\"]*)\"", line.split("tags:", 1)[1])
            values = [a or b for a, b in patterns]
            if values != ["npm-v*"]:
                errors.append((index + 1, f"tag pattern must be exactly npm-v*, found {values}"))
        if "uses:" in line and not PIN.search(line):
            errors.append((index + 1, "action is not pinned by a 40-character commit sha"))
    return errors


def publish_errors(lines: list[str], name: str, body: list[int]) -> list[tuple[int, str]]:
    """Check each real publish step of one job."""
    errors: list[tuple[int, str]] = []
    job_text = "\n".join(lines[i] for i in body)
    job_if = next((lines[i] for i in body if lines[i].startswith("    if:")), "")
    for step in split_steps(lines, body):
        step_text = "\n".join(lines[i] for i in step)
        if not PUBLISH.search(step_text) or DRY_RUN.search(step_text):
            continue
        where = step[0] + 1
        if TAG_IF not in job_if or NPM_TAG_IF not in job_if:
            errors.append((where, f"npm publish in job {name} can run on workflow_dispatch: "
                           + "its job if: must require a tag npm-v*"))
        if not ENVIRONMENT.search(job_text):
            errors.append((where, f"npm publish in job {name} has no environment: npm"))
        if "package.json" not in job_text or (
                "GITHUB_REF_NAME" not in job_text and "github.ref_name" not in job_text):
            errors.append((where, f"npm publish in job {name} has no tag/version check "
                           + "against package.json"))
    return errors


def check(text: str) -> list[tuple[int, str]]:
    """Return a list of (line number, message). Line 0 is the whole file."""
    lines = text.splitlines()
    errors = tag_errors(lines)
    dry_run_found = False
    for name, body in split_jobs(lines).items():
        errors.extend(publish_errors(lines, name, body))
        dry_run_found = dry_run_found or any(
            DRY_RUN.search(lines[i]) for i in body)
    if not dry_run_found:
        errors.append((0, "no npm publish --dry-run step for a manual run"))
    return errors


GOOD = """name: npm
on:
  push:
    tags: ['npm-v*']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  build:
    runs-on: ubuntu-24.04
    steps:
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Dry run
        if: github.event_name == 'workflow_dispatch'
        working-directory: wasm/js
        run: npm publish --dry-run --access public
  publish:
    needs: build
    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')
    runs-on: ubuntu-24.04
    environment: npm
    permissions:
      contents: read
      id-token: write
    steps:
      - name: Check the tag against wasm/js/package.json
        run: |
          expected="npm-v$(node -p "require('./wasm/js/package.json').version")"
          test "$GITHUB_REF_NAME" = "$expected"
      - uses: actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2
      - name: Publish
        working-directory: wasm/js
        run: npm publish --provenance --access public
"""

BAD_DISPATCH = GOOD.replace(
    "    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n", ""
).replace("npm publish --provenance --access public", "npm publish --access public")


def self_test() -> int:
    """Run each failure case and the good file. Return 0 when all cases pass."""
    failures: list[str] = []

    def expect(label: str, text: str, needle: str | None) -> None:
        found = check(text)
        if needle is None and found:
            failures.append(f"{label}: expected no error, got {found}")
        if needle is not None and not any(needle in message for _, message in found):
            failures.append(f"{label}: expected {needle!r}, got {found}")

    expect("good file", GOOD, None)
    expect("publish without dry run on dispatch", BAD_DISPATCH, "can run on workflow_dispatch")
    expect("publish without environment npm",
           GOOD.replace("    environment: npm\n", ""), "has no environment: npm")
    expect("tag pattern not npm-v*",
           GOOD.replace("tags: ['npm-v*']", "tags: ['v*']"), "tag pattern must be exactly npm-v*")
    no_version_check = "\n".join(
        line for line in GOOD.splitlines()
        if "package.json" not in line and "$expected" not in line and "GITHUB_REF_NAME" not in line
    ) + "\n"
    expect("tag version check missing", no_version_check, "no tag/version check")
    expect("action not pinned by sha",
           GOOD.replace("actions/checkout@11bd71901bbe5b1630ceea73d27597364c9af683 # v4.2.2",
                        "actions/checkout@v4"), "40-character commit sha")
    if failures:
        for failure in failures:
            print(f"check_npm_workflow: self-test FAILED: {failure}", file=sys.stderr)
        return 1
    print("check_npm_workflow: self-test passed")
    return 0


def main(argv: list[str]) -> int:
    """Check one workflow file, or run the self-test."""
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    path = argv[0]
    text = Path(path).read_text(encoding="utf-8")
    errors = check(text)
    for line, message in errors:
        print(f"{path}:{line}: {message}", file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
