#!/usr/bin/env python3
"""Check .github/workflows/npm.yml: only a tag publishes; a manual run is a dry run.

Standard library only. Usage: check_npm_workflow.py FILE | --self-test
Each failure prints the file, the line and the rule. Exit 0 when the file passes.
"""

import re
import sys

PIN = re.compile(r"uses:\s*\S+@[0-9a-f]{40}(\s|$)")
PUBLISH = re.compile(r"\bnpm publish\b")
DRY_RUN = re.compile(r"\bnpm publish\b.*--dry-run\b")
TAG_IF = "github.ref_type == 'tag'"
NPM_TAG_IF = "startsWith(github.ref_name, 'npm-v')"


def split_jobs(lines):
    """Return {job name: (job line index, [line indexes of the job body])}."""
    jobs = {}
    in_jobs = False
    name = None
    for index, line in enumerate(lines):
        if line == "jobs:":
            in_jobs = True
        elif not in_jobs:
            continue
        elif re.match(r"^  [A-Za-z0-9_-]+:\s*$", line):
            name = line.strip()[:-1]
            jobs[name] = (index, [])
        elif name is not None:
            jobs[name][1].append(index)
    return jobs


def split_steps(lines, body):
    """Group the body line indexes of one job into steps (lists of line indexes)."""
    steps = []
    for index in body:
        if re.match(r"^      - ", lines[index]):
            steps.append([index])
        elif steps:
            steps[-1].append(index)
    return steps


def check(text):
    """Return a list of (line number, message). Line 0 is the whole file."""
    lines = text.splitlines()
    errors = []

    for index, line in enumerate(lines):
        if re.match(r"^\s*tags:\s*\[", line):
            patterns = re.findall(r"'([^']*)'|\"([^\"]*)\"", line.split("tags:", 1)[1])
            values = [a or b for a, b in patterns]
            if values != ["npm-v*"]:
                errors.append((index + 1, "tag pattern must be exactly npm-v*, found %s" % values))
        if "uses:" in line and not PIN.search(line):
            errors.append((index + 1, "action is not pinned by a 40-character commit sha"))

    jobs = split_jobs(lines)
    dry_run_found = False
    for name, (job_line, body) in jobs.items():
        job_text = "\n".join(lines[i] for i in body)
        job_if = [lines[i] for i in body if re.match(r"^    if:", lines[i])]
        job_if_text = job_if[0] if job_if else ""
        for step in split_steps(lines, body):
            step_text = "\n".join(lines[i] for i in step)
            if not PUBLISH.search(step_text):
                continue
            if DRY_RUN.search(step_text):
                dry_run_found = True
                continue
            where = step[0] + 1
            if TAG_IF not in job_if_text or NPM_TAG_IF not in job_if_text:
                errors.append((where, "npm publish in job %s can run on workflow_dispatch: "
                                      "its job if: must require a tag npm-v*" % name))
            if not re.search(r"^    environment:\s*npm\s*$", job_text, re.M):
                errors.append((where, "npm publish in job %s has no environment: npm" % name))
            if "package.json" not in job_text or ("GITHUB_REF_NAME" not in job_text
                                                  and "github.ref_name" not in job_text):
                errors.append((where, "npm publish in job %s has no tag/version check "
                                      "against package.json" % name))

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
    "  publish:\n    needs: build\n    if: github.ref_type == 'tag' && startsWith(github.ref_name, 'npm-v')\n"
    "    runs-on: ubuntu-24.04\n    environment: npm\n",
    "  publish:\n    needs: build\n    runs-on: ubuntu-24.04\n    environment: npm\n",
).replace("npm publish --provenance --access public", "npm publish --access public")


def self_test():
    failures = []

    def expect(label, text, needle):
        found = check(text)
        if needle is None and found:
            failures.append("%s: expected no error, got %s" % (label, found))
        if needle is not None and not any(needle in message for _, message in found):
            failures.append("%s: expected %r, got %s" % (label, needle, found))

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
            print("check_npm_workflow: self-test FAILED: " + failure, file=sys.stderr)
        return 1
    print("check_npm_workflow: self-test passed")
    return 0


def main(argv):
    if argv == ["--self-test"]:
        return self_test()
    if len(argv) != 1:
        print("usage: check_npm_workflow.py FILE | --self-test", file=sys.stderr)
        return 2
    path = argv[0]
    with open(path, encoding="utf-8") as handle:
        text = handle.read()
    errors = check(text)
    for line, message in errors:
        print("%s:%d: %s" % (path, line, message), file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
