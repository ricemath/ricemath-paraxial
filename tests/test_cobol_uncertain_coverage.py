# Copyright (c) 2026 Kevin J. Rice
"""The COBOL coverage tool without pytest-bdd (same checks as the feature file)."""

import importlib.util
import pathlib
import shutil
from types import ModuleType

ROOT = pathlib.Path(__file__).resolve().parents[1]
TOOL = ROOT / "tools" / "cobol_uncertain_coverage.py"


def _tool() -> ModuleType:
    """Load the coverage tool by path."""
    spec = importlib.util.spec_from_file_location("cobol_uncertain_coverage", TOOL)
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def test_real_tree_is_complete() -> None:
    """Nothing is missing and every exempt reason is real."""
    total, lacking = _tool().missing(ROOT / "capi" / "include", ROOT / "cobol")
    assert total
    assert not lacking, lacking
    for name, reason in _tool().NO_COBOL_FORM.items():
        assert reason.strip(), name
        assert "not written yet" not in reason.lower(), name


def test_removed_form_is_reported(tmp_path: pathlib.Path) -> None:
    """A copy of cobol/ without one -U form fails and names that function."""
    copy = tmp_path / "cobol"
    shutil.copytree(ROOT / "cobol", copy)
    (copy / "copybooks" / "RMPURAYLEIGHRANGE.cpy").unlink()
    _, lacking = _tool().missing(ROOT / "capi" / "include", copy)
    assert lacking == ["rayleigh_range"], lacking
