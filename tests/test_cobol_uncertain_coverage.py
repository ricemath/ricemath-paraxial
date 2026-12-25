# Copyright (c) 2026 Kevin J. Rice
"""The COBOL coverage tool without pytest-bdd (same checks as the feature file)."""

import importlib
import pathlib
import shutil
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "tools"))
_cov = importlib.import_module("cobol_uncertain_coverage")


def test_real_tree_is_complete() -> None:
    """Nothing is missing and every exempt reason is real."""
    total, lacking = _cov.missing(ROOT / "capi" / "include", ROOT / "cobol")
    assert total
    assert not lacking, lacking
    for name, reason in _cov.NO_COBOL_FORM.items():
        assert reason.strip(), name
        assert "not written yet" not in reason.lower(), name


def test_removed_form_is_reported(tmp_path: pathlib.Path) -> None:
    """A copy of cobol/ without one -U form fails and names that function."""
    copy = tmp_path / "cobol"
    shutil.copytree(ROOT / "cobol", copy)
    (copy / "copybooks" / "RMPURAYLEIGHRANGE.cpy").unlink()
    _, lacking = _cov.missing(ROOT / "capi" / "include", copy)
    assert lacking == ["rayleigh_range"], lacking
