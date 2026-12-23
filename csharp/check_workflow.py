"""Check .github/workflows/nuget.yml: only a v* tag publishes, actions are pinned, no foreign workflow.

Usage: check_workflow.py <nuget.yml>
"""

import re
import sys


def main(path: str) -> int:
    text = open(path, encoding="utf-8").read()
    errors: list[str] = []
    uses = re.findall(r"^\s*-?\s*uses:\s*(\S+)", text, re.MULTILINE)
    if not uses:
        errors.append("no uses: line found")
    for ref in uses:
        if not re.fullmatch(r"[\w.-]+/[\w./-]+@[0-9a-f]{40}", ref):
            errors.append(f"action is not pinned to a full commit id: {ref}")
        if ref.lower().startswith("ricemath/"):
            errors.append(f"uses: names a workflow of another repository: {ref}")
    if not re.search(r"on:\n  push:\n    tags: \['v\*'\]\n  workflow_dispatch:", text):
        errors.append("the triggers are not exactly a v* tag and a manual start")
    publish = text.partition("\n  publish:")[2]
    if not publish:
        errors.append("no publish job")
    else:
        if "github.event_name == 'push' && startsWith(github.ref, 'refs/tags/v')" not in publish:
            errors.append("the publish job does not need a v* tag push")
        if "environment: nuget" not in publish:
            errors.append("the publish job does not use the environment nuget")
        if "NUGET_API_KEY is not set" not in publish:
            errors.append("the publish job has no clear message for a missing secret")
        if "already on NuGet" not in publish:
            errors.append("the publish job does not skip a version that is on NuGet")
    if text.count("dotnet nuget push") != 1 or "dotnet nuget push" not in publish:
        errors.append("dotnet nuget push must appear once, in the publish job")
    for error in errors:
        print(f"{path}: {error}")
    return 1 if errors else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1]))
