"""Write tests/sverif/generated/fresh_points.tsv: oracle points that are not in tests/fixtures/.

The inputs come from the fixture inputs by a fixed perturbation (inside the main range, near
the range ends the fixtures hold) plus explicit inputs on each side of the regime changes
(cavity stability, thin lens at infinity). The oracle values come from tools/oracle (route O,
mpmath); the column `x` is the route X value (numpy), or `-`. No reference value is typed.
Run: python3 tools/sverif/fresh_points.py --date YYYY-MM-DD [--upstream-src PATH]
"""

import argparse
import importlib.util
import pathlib
import sys
from types import ModuleType

import mpmath as mp
import numpy as np

ROOT = pathlib.Path(__file__).resolve().parent.parent.parent
ORACLE = ROOT / "tools" / "oracle"
PER_FUNCTION = 5


def load(name: str) -> ModuleType:
    """Load a module of tools/oracle by path."""
    sys.path.insert(0, str(ORACLE))
    spec = importlib.util.spec_from_file_location(name, ORACLE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


def fixture_inputs(name: str) -> tuple[dict[str, list[list[float]]], set[tuple[str, tuple]]]:
    """Return the valid input rows per function and the set of all fixture inputs."""
    valid: dict[str, list[list[float]]] = {}
    seen: set[tuple[str, tuple]] = set()
    path = ROOT / "tests" / "fixtures" / name
    for line in path.read_text(encoding="utf-8").splitlines():
        if line.startswith(("#", "function\t")):
            continue
        f = line.split("\t")
        a = [float(v) for v in f[2].split(";")] if f[2] != "-" else []
        seen.add((f[0], tuple(a)))
        if f[3] == "-" and a and a not in valid.setdefault(f[0], []):
            valid[f[0]].append(a)
    return valid, seen


def extra_rows() -> dict[str, list[list[float]]]:
    """Return inputs on each side of a regime change, never reference results."""
    rows: dict[str, list[list[float]]] = {}
    for g in (1 - 3e-6, 1 + 3e-6, 3e-6, -3e-6):  # edges of the stable region, g1 = g2 = g
        c = (1 - g) / 1.3
        for name in ("cavity_waist", "mirror_spot_radii"):
            rows.setdefault(name, []).append([1.3, c, c, 1.064e-6])
        rows.setdefault("gouy_phase_one_pass", []).append([1.3, c, c])
        rows.setdefault("g_parameter", []).append([1.3, c])
    for f in (1e5, -1e5, 3e-3, -3e-3):  # thin lens: far image and near focus
        for d in (f * 1.0000003, f * 0.9999997):
            rows.setdefault("thin_lens_image", []).append([f, d])
    return rows


def main() -> None:
    """Write the file."""
    p = argparse.ArgumentParser()
    p.add_argument("--date", required=True)
    p.add_argument("--upstream-src", default=None)
    opt = p.parse_args()
    upstream = "none"
    if opt.upstream_src:
        sys.path.insert(0, opt.upstream_src)
    gf = load("gen_fixtures")
    upstream = np.__version__ if opt.upstream_src else "none"
    specs = gf.build_specs()
    out = []
    for typ, fname in ((gf.Typ(np.float64), "values.tsv"), (gf.Typ(np.float32), "values_f32.tsv")):
        valid, seen = fixture_inputs(fname)
        seen_r = {(n, tuple(typ.r(v) for v in a)) for n, a in seen}
        extra = extra_rows()
        gen = gf.Gen(typ)
        rng = np.random.default_rng(20261206)
        for name, spec in specs.items():
            base = valid.get(name, [])
            cands = []
            for a in base:
                u = [rng.uniform(0.55, 1.8) for _ in a]
                cands.append([
                    v * k if v != 0 else rng.choice([-1, 1]) * 1e-3
                    for v, k in zip(a, u, strict=True)
                ])
            rng.shuffle(cands)
            cands = extra.get(name, [])[:4] + cands
            chosen = []
            for a in cands:
                ar = [typ.r(v) for v in a]
                key = (name, tuple(ar))
                if key in seen_r or ar in chosen or spec.check(ar) is not None:
                    continue
                chosen.append(ar)
                if len(chosen) == PER_FUNCTION + (1 if name in extra else 0):
                    break
            for ar in chosen:
                gen.add(name, spec, ar)
        for row in gen.rows:
            row.k = 16 if row.o is None else max(16, 2 ** int(np.ceil(np.log2(
                max(1.0, 4 * gen.mirror_err[row.function])))))
            o = "-" if row.o is None else mp.nstr(row.o, 17)
            out.append("\t".join([
                "f32" if typ.is_f32 else "f64", row.function, row.variant,
                ";".join(repr(float(v)) for v in row.args), row.error, o,
                "-" if row.o is None else repr(float(row.scale)),
                "-" if row.o is None else str(row.k),
                "-" if row.x is None else repr(float(row.x))]))
    head = (f"# generator: tools/sverif/fresh_points.py {opt.date} mpmath {mp.__version__}"
            f" upstream {upstream}")
    cols = "type\tfunction\tvariant\targs\terror\to\tscale\tk\tx"
    dest = ROOT / "tests" / "sverif" / "generated"
    dest.mkdir(parents=True, exist_ok=True)
    (dest / "fresh_points.tsv").write_text("\n".join([head, cols, *out]) + "\n", encoding="utf-8")
    print(f"{len(out)} rows")


if __name__ == "__main__":
    main()
