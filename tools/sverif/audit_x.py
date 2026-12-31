"""Audit base-fixture and fresh-point X omissions without calling the library.

Run with a Python providing mpmath and numpy. This does not regenerate fixtures.
The optional upstream package remains unavailable; X here means the documented
numpy textbook route, not a comparison against an upstream optics package.
"""

import importlib.util
import math
import pathlib
import sys
from types import ModuleType

ROOT = pathlib.Path(__file__).resolve().parents[2]


def load_generator() -> ModuleType:
    """Load the authorized generator, including its independent X definitions."""
    path = ROOT / "tools/oracle/gen_fixtures.py"
    spec = importlib.util.spec_from_file_location("sverif_x_generator", path)
    if spec is None or spec.loader is None:
        msg = "cannot load oracle generator tools/oracle/gen_fixtures.py"
        raise ImportError(msg)
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    return module


def check_decision(gen: ModuleType, specs: dict, row: list[str], *, fresh: bool) -> str | None:
    """Recompute one X value and require the documented accept/drop decision."""
    name, variant, raw = row[1:4] if fresh else row[:3]
    error, oracle, scale, stored = (row[4], row[5], row[6], row[8]) if fresh else (
        row[3], row[4], row[6], row[8])
    if name not in specs or error != "-":
        return None
    args = [] if raw == "-" else list(map(float, raw.split(";")))
    oracle, scale = float(oracle), float(scale)
    assert math.isfinite(oracle), row
    assert math.isfinite(scale), row
    assert scale >= 0, row
    # The threshold is a coarse diagnostic of textbook cancellation/overflow.
    # It does not replace k*eps*scale for the library's mandatory O assertion.
    assert abs(specs[name].xtol - 1e-6) <= 0, name
    available = name in gen.F.ROUTE_X
    try:
        x = gen.F.x_value(name, variant, args) if available else None
    except (ValueError, ZeroDivisionError, OverflowError, KeyError):
        x = None
    keep = x is not None and math.isfinite(x) and abs(x - oracle) <= 1e-6 * max(scale, 1)
    assert (stored != "-") == keep, (name, variant, raw, stored, x)
    if keep:
        assert x is not None
        assert float(stored).hex() == float(x).hex(), (name, stored, x)
    return "kept" if keep else "dropped" if available else "unavailable"


def check_threshold_edges(gen: ModuleType, specs: dict) -> None:
    """Exercise the generator's inclusive threshold, invalid X and absent routes."""
    original = gen.F.x_value
    probe = gen.Gen(gen.Typ(gen.np.float64))
    spec = specs["compose"]
    try:
        # With o=0, scale=1, the subtraction is exact. Check adjacent f64s
        # so replacing <= with <, widening, or accepting nonfinite X fails.
        for x, keep in ((0.0, True), (1e-6, True), (-1e-6, True),
                        (math.nextafter(1e-6, math.inf), False),
                        (math.nextafter(-1e-6, -math.inf), False),
                        (math.inf, False), (-math.inf, False), (math.nan, False)):
            gen.F.x_value = lambda *_args, x=x: x
            result = probe.route_x("compose", spec, "a", [0.0], (gen.mp.mpf(0), gen.mp.mpf(1)))
            assert (result is not None) == keep, (x, result)
        for error in (ValueError, ZeroDivisionError, OverflowError, KeyError):
            def raises(*_args: object, error: type[Exception] = error) -> None:
                raise error
            gen.F.x_value = raises
            assert probe.route_x("compose", spec, "a", [0.0], (0, 1)) is None
        assert probe.route_x("no_route", spec, "a", [], (0, 1)) is None
        assert probe.x_dropped == 9, probe.x_dropped
    finally:
        gen.F.x_value = original


def main() -> None:
    """Audit every stored base X decision in both fixture types and fresh rows."""
    gen = load_generator()
    specs = gen.build_specs()
    check_threshold_edges(gen, specs)
    counts = {"kept": 0, "dropped": 0, "unavailable": 0}
    for relative, fresh in (
        ("tests/fixtures/values.tsv", False),
        ("tests/fixtures/values_f32.tsv", False),
        ("tests/sverif/generated/fresh_points.tsv", True),
    ):
        for line in (ROOT / relative).read_text(encoding="utf-8").splitlines():
            if line.startswith(("#", "function\t", "type\t")):
                continue
            result = check_decision(gen, specs, line.split("\t"), fresh=fresh)
            if result is not None:
                counts[result] += 1
    assert counts["kept"] > 0, counts
    assert counts["dropped"] > 0, counts
    print("X omission audit: ok", counts)


if __name__ == "__main__":
    main()
