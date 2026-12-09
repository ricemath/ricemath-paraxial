#!/usr/bin/env python3
"""Check the action pins of the workflow files (standard library only, no network).

A workflow line `uses: owner/repo@<sha>` must pin a 40-character lowercase hex commit.
The publish action pin that has no commit in pypa/gh-action-pypi-publish is refused.

Usage:
  check_action_pins.py [DIR]     check every *.yml file in DIR (default .github/workflows)
  check_action_pins.py --self-test
"""

import pathlib
import re
import sys
import tempfile

# The pin of pypa/gh-action-pypi-publish that names no commit of that repository.
BAD_PYPI_PIN = "pypa/gh-action-pypi-publish@aef6c9b6e301dc803e1bc9133e9ce67ae9b0906b"
USES = re.compile(r"^\s*(?:-\s+)?uses:\s*(\S+)")
FULL_SHA = re.compile(r"^[0-9a-f]{40}$")


def check_text(name, text):
    """Return a list of error strings for one workflow file's text."""
    errors = []
    for number, line in enumerate(text.splitlines(), 1):
        match = USES.match(line)
        if not match:
            continue
        action = match.group(1)
        if action.startswith("./") or action.startswith("docker://") or "@" not in action:
            continue
        ref = action.split("@", 1)[1]
        if action == BAD_PYPI_PIN:
            errors.append("%s:%d: pypa/gh-action-pypi-publish is pinned to a commit that does not exist; "
                          "use 7245906fb61fa33a13554f9d5fb856fe61758086 # v1.14.3" % (name, number))
        elif not FULL_SHA.match(ref):
            errors.append("%s:%d: action %s is not pinned by a 40-character lowercase commit hash"
                          % (name, number, action))
    return errors


def check_dir(directory):
    errors = []
    for path in sorted(pathlib.Path(directory).glob("*.yml")):
        errors.extend(check_text(str(path), path.read_text(encoding="utf-8")))
    return errors


def self_test():
    good_sha = "7245906fb61fa33a13554f9d5fb856fe61758086"
    cases = [
        ("bad pin", "      - uses: " + BAD_PYPI_PIN + " # v1.14.3\n", True),
        ("short sha", "      - uses: actions/checkout@3d3c42e # v7\n", True),
        ("correct file", "      - uses: pypa/gh-action-pypi-publish@" + good_sha + " # v1.14.3\n"
         "      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1\n", False),
    ]
    failures = []
    with tempfile.TemporaryDirectory() as tmp:
        for label, body, expect_fail in cases:
            path = pathlib.Path(tmp) / ("case-%s.yml" % label.replace(" ", "-"))
            path.write_text("jobs:\n  x:\n    steps:\n" + body, encoding="utf-8")
            errors = check_text(path.name, path.read_text(encoding="utf-8"))
            if bool(errors) != expect_fail:
                failures.append("%s: expected %s, got %r" % (label, "failure" if expect_fail else "pass", errors))
    for failure in failures:
        print("check_action_pins: self-test: " + failure, file=sys.stderr)
    return 1 if failures else 0


def main(argv):
    if argv[1:2] == ["--self-test"]:
        return self_test()
    directory = argv[1] if len(argv) > 1 else ".github/workflows"
    errors = check_dir(directory)
    for error in errors:
        print("check_action_pins: ERROR: " + error, file=sys.stderr)
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
