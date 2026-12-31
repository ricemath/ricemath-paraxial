"""Given a package, check its assistant resource and the documented examples."""

import importlib.resources
import importlib.util
import json
import unittest
from pathlib import Path

import pyrmathparaxial as rp

ROOT = Path(__file__).resolve().parents[2]


class AssistantResourceTests(unittest.TestCase):
    """Check the same resource in the source package and the installed wheel."""

    def test_resource_matches_documentation(self) -> None:
        """Given an installed package, reading its resource gives the documented catalog."""
        resource = importlib.resources.files("pyrmathparaxial").joinpath("assistant.json")
        assert resource.read_bytes() == (ROOT / "docs/assistant/functions.json").read_bytes()

    def test_checker_detects_broken_catalog(self) -> None:
        """Given absent entries, wrong examples or nonsense questions, the checker names them."""
        spec = importlib.util.spec_from_file_location(
            "check_assistant", ROOT / "tools/check_assistant.py"
        )
        assert spec is not None
        assert spec.loader is not None
        checker = importlib.util.module_from_spec(spec)
        spec.loader.exec_module(checker)
        data = json.loads((ROOT / checker.DATA).read_text(encoding="utf-8"))
        questions = [
            line.split("\t")
            for line in (ROOT / checker.QUESTIONS).read_text(encoding="utf-8").splitlines()
            if line
        ]
        functions = checker.public(rp)
        assert not checker.check(data, questions, functions)
        assert not checker.self_test(data, questions, functions)

    def test_records_are_objects(self) -> None:
        """Given record examples, their results have named fields rather than repr strings."""
        resource = importlib.resources.files("pyrmathparaxial").joinpath("assistant.json")
        data = json.loads(resource.read_text(encoding="utf-8"))
        entries = {e["function"]: e for e in data["functions"]}
        assert set(entries["thin_lens"]["example"]["result"]) == {"a", "b", "c", "d"}
        assert set(entries["thin_lens_image"]["example"]["result"]) == {"distance", "magnification"}
        assert set(entries["transform_q"]["example"]["result"]) == {"re", "im"}
        for entry in data["functions"]:
            assert callable(getattr(rp, entry["function"]))
            for form in entry["forms"]:
                assert callable(getattr(rp, form))


if __name__ == "__main__":
    unittest.main()
