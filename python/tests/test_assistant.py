"""Given a package, check its assistant resource and the documented examples."""

import importlib.resources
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
        self.assertEqual(
            resource.read_bytes(), (ROOT / "docs/assistant/functions.json").read_bytes()
        )

    def test_records_are_objects(self) -> None:
        """Given record examples, their results have named fields rather than repr strings."""
        resource = importlib.resources.files("pyrmathparaxial").joinpath("assistant.json")
        data = json.loads(resource.read_text(encoding="utf-8"))
        entries = {e["function"]: e for e in data["functions"]}
        self.assertEqual(set(entries["thin_lens"]["example"]["result"]), {"a", "b", "c", "d"})
        self.assertEqual(
            set(entries["thin_lens_image"]["example"]["result"]), {"distance", "magnification"}
        )
        self.assertEqual(set(entries["transform_q"]["example"]["result"]), {"re", "im"})
        for entry in data["functions"]:
            self.assertTrue(callable(getattr(rp, entry["function"])))
            for form in entry["forms"]:
                self.assertTrue(callable(getattr(rp, form)))


if __name__ == "__main__":
    unittest.main()
