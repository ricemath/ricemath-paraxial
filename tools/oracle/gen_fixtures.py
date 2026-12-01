"""Write the fixtures of ricemath-paraxial and their MANIFEST.

Run from the repository root with a Python that has mpmath and numpy (about one minute):

    nice -n 10 <python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD

Writes tests/fixtures/values.tsv, tests/fixtures/values_f32.tsv and tests/fixtures/MANIFEST.
Stops (exit 1) when routes O and S differ, when the float mirror of a stated method gives no
finite value where the oracle has one, or when an exact row of the mirror differs.
"""

import argparse
import hashlib
import importlib.util
import math
import pathlib
import platform
import types
from collections.abc import Callable
from dataclasses import dataclass, field

import mpmath as mp
import numpy as np

HERE = pathlib.Path(__file__).resolve().parent
ROOT = HERE.parent.parent
FIX = ROOT / "tests" / "fixtures"
VERSION = "1.0"
DIGITS = 60
SOURCES = ["tools/oracle/formulas.py", "tools/oracle/mirror.py", "tools/oracle/gen_fixtures.py"]
COLUMNS = ["function", "variant", "args", "error", "o", "o_dec", "scale", "k", "x"]
NAN, INF = float("nan"), float("inf")


def _load(name: str) -> types.ModuleType:
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    if spec is None or spec.loader is None:
        msg = f"cannot load {name}.py"
        raise SystemExit(msg)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


mp.mp.dps = DIGITS
F = _load("formulas")
M = _load("mirror")
S_TOL = mp.mpf(10) ** -35

Args = list[float]
Oracle = Callable[[list[mp.mpf]], dict[str, mp.mpf] | mp.mpf]
Check = Callable[[Args], str | None]


# ---- input rules -----------------------------------------------------------------------------


def finite(v: float) -> bool:
    """Return True for a finite value."""
    return math.isfinite(v)


def positive(v: float) -> bool:
    """Return True for a finite value above 0."""
    return finite(v) and v > 0


def non_negative(v: float) -> bool:
    """Return True for a finite value at least 0."""
    return finite(v) and v >= 0


def non_zero(v: float) -> bool:
    """Return True for a finite value other than 0."""
    return finite(v) and v != 0


def all_finite(vs: Args) -> bool:
    """Return True when every value is finite."""
    return all(finite(v) for v in vs)


def first_bad(pairs: list[tuple[str, bool]]) -> str | None:
    """Return the name of the first argument whose rule fails."""
    return next((name for name, ok in pairs if not ok), None)


def rules(*named: tuple[str, Callable[[float], bool]]) -> Check:
    """Return the check of one argument per rule, in the order of the signature."""
    return lambda a: first_bad([(n, rule(x)) for (n, rule), x in zip(named, a, strict=True)])


POS, NONNEG, FIN = positive, non_negative, finite


def _check_matrix_then(name: str, rest: list[tuple[str, Callable[[float], bool]]]) -> Check:
    def check(a: Args) -> str | None:
        pairs = [(name, all_finite(a[0:4]))]
        pairs += [(n, rule(x)) for (n, rule), x in zip(rest, a[4:], strict=True)]
        return first_bad(pairs)

    return check


def _check_trace(a: Args) -> str | None:
    return first_bad([("m", all_finite(a[0:4])), ("ray", all_finite(a[4:6]))])


def _check_q(a: Args) -> str | None:
    return first_bad([("m", all_finite(a[0:4])), ("q", all_finite(a[4:6]) and a[5] > 0)])


def _check_waist_after(a: Args) -> str | None:
    return first_bad([("m", all_finite(a[0:4])), ("waist", positive(a[4]) and finite(a[5])),
                      ("wavelength", positive(a[6])), ("index_in", positive(a[7])),
                      ("index_out", positive(a[8]))])


def _check_seidel(a: Args) -> str | None:
    return first_bad([("curvature", finite(a[0])), ("index_before", positive(a[1])),
                      ("index_after", positive(a[2])), ("marginal", all_finite(a[3:5])),
                      ("chief", all_finite(a[5:7]))])


# ---- the functions ---------------------------------------------------------------------------


@dataclass
class Spec:
    """One function of the plan: its oracle routes, input rule, result fields and scale kind."""

    o: Oracle
    s: Oracle
    check: Check
    variants: list[str] = field(default_factory=lambda: ["-"])
    scale: str = "mixed"
    xtol: float = 1e-6


LENS = rules(("curvature_1", FIN), ("curvature_2", FIN), ("thickness", NONNEG),
             ("lens_index", POS), ("medium_index", POS))
CAVITY = rules(("length", POS), ("curvature_1", FIN), ("curvature_2", FIN),
               ("wavelength", POS))


def build_specs() -> dict[str, Spec]:
    """Return the specs of every function of the plan, in the order of the modules."""
    return {
        "propagation": Spec(F.propagation_o, F.propagation_s, rules(("distance", FIN)), F.MAT),
        "thin_lens": Spec(F.thin_lens_o, F.thin_lens_s, rules(("focal_length", non_zero)),
                          F.MAT),
        "curved_mirror": Spec(F.curved_mirror_o, F.curved_mirror_s, rules(("curvature", FIN)),
                              F.MAT),
        "curved_interface": Spec(F.curved_interface_o, F.curved_interface_s, rules(
            ("curvature", FIN), ("index_before", POS), ("index_after", POS)), F.MAT),
        "compose": Spec(F.compose_o, F.compose_s, lambda a: first_bad(
            [("second", all_finite(a[0:4])), ("first", all_finite(a[4:8]))]), F.MAT),
        "system_matrix": Spec(F.system_o, F.system_s,
                              lambda a: first_bad([("elements", all_finite(a))]), F.MAT),
        "trace_ray": Spec(F.trace_o, F.trace_s, _check_trace, F.RAY),
        "determinant": Spec(F.det_o, F.det_s, lambda a: first_bad([("m", all_finite(a))])),
        "rayleigh_range": Spec(F.rayleigh_o, F.rayleigh_s, rules(
            ("waist_radius", POS), ("wavelength", POS), ("index", POS))),
        "beam_radius": Spec(F.beam_radius_o, F.beam_radius_s, rules(
            ("waist_radius", POS), ("rayleigh_range", POS), ("z", FIN))),
        "wavefront_curvature": Spec(F.curvature_o, F.curvature_s, rules(
            ("rayleigh_range", POS), ("z", FIN))),
        "gouy_phase": Spec(F.gouy_o, F.gouy_s, rules(("rayleigh_range", POS), ("z", FIN))),
        "divergence_half_angle": Spec(F.divergence_o, F.divergence_s, rules(
            ("waist_radius", POS), ("wavelength", POS), ("index", POS))),
        "waist_from_beam": Spec(F.waist_from_beam_o, F.waist_from_beam_s, rules(
            ("beam_radius", POS), ("curvature", FIN), ("wavelength", POS), ("index", POS)),
            F.WAIST),
        "transform_q": Spec(F.transform_q_o, F.transform_q_s, _check_q, F.CPLX, "complex"),
        "waist_after_system": Spec(F.waist_after_o, F.waist_after_s, _check_waist_after,
                                   F.WAIST),
        "g_parameter": Spec(F.g_o, F.g_s, rules(("length", POS), ("curvature", FIN))),
        "cavity_waist": Spec(F.cavity_waist_o, F.cavity_waist_s, CAVITY, F.WAIST),
        "mirror_spot_radii": Spec(F.spots_o, F.spots_s, CAVITY, F.SPOTS),
        "gouy_phase_one_pass": Spec(F.gouy_pass_o, F.gouy_pass_s, rules(
            ("length", POS), ("curvature_1", FIN), ("curvature_2", FIN))),
        "thick_lens_matrix": Spec(F.thick_matrix_o, F.thick_matrix_s, LENS, F.MAT),
        "thick_lens_focal_length": Spec(F.thick_focal_o, F.thick_focal_s, LENS),
        "thin_lens_image": Spec(F.image_o, F.image_s, rules(
            ("focal_length", non_zero), ("object_distance", FIN)), F.IMAGE),
        "cardinal_points": Spec(F.cardinal_o, F.cardinal_s, _check_matrix_then(
            "m", [("index_in", POS), ("index_out", POS)]), F.CARD),
        "surface_seidel": Spec(F.seidel_o, F.seidel_s, _check_seidel, F.SEIDEL),
    }


# ---- the grids -------------------------------------------------------------------------------

BAD_POS = [0.0, -1.0, NAN, INF]
BAD_FIN = [NAN, INF]
BAD_MAT = [[NAN, 0.0, 0.0, 1.0], [1.0, INF, 0.0, 1.0], [1.0, 0.0, -INF, 1.0],
           [1.0, 0.0, 0.0, NAN]]


def _mf(m: dict[str, mp.mpf]) -> Args:
    return [float(m[k]) for k in F.MAT]


def _lens(f: float) -> Args:
    return [1.0, 0.0, -1.0 / f, 1.0]


def _space(d: float) -> Args:
    return [1.0, d, 0.0, 1.0]


def _prod(*ms: Args) -> Args:
    """Return the float64 matrix of the product (the first argument is met first)."""
    return _mf(F.system_o([mp.mpf(v) for m in ms for v in m]))


# Matrices of physical systems: (matrix, index_in, index_out).
SYSTEMS: list[tuple[Args, float, float]] = [
    (_lens(0.1), 1.0, 1.0),
    (_prod(_space(0.2), _lens(0.1), _space(0.2)), 1.0, 1.0),
    (_prod(_lens(0.05), _space(0.15), _lens(0.1)), 1.0, 1.0),
    (_prod(_lens(0.25), _space(0.3), _lens(-0.05)), 1.0, 1.0),
    (_mf(F.thick_matrix_o([mp.mpf(v) for v in [0.02, -0.02, 0.005, 1.5168, 1.0]])), 1.0, 1.0),
    (_mf(F.curved_interface_o([mp.mpf(v) for v in [0.02, 1.0, 1.5]])), 1.0, 1.5),
    (_prod(_space(0.01), _mf(F.curved_interface_o([mp.mpf(v) for v in [-0.05, 1.333, 1.0]]))),
     1.333, 1.0),
    ([1.5, 0.3, -2.0, 0.26666666666666666], 1.0, 1.0),
    ([1e10, 1e-5, -1e5, 1e-10], 1.0, 1.0),
]
MATS = [s[0] for s in SYSTEMS] + [[1.0, 0.0, 0.0, 1.0], [0.0, 1.0, -1.0, 0.0],
                                  [2.0, 3.0, 4.0, 6.0]]


def _bad(base: Args, values: dict[int, list[float]]) -> list[Args]:
    out = []
    for i, vals in values.items():
        for v in vals:
            a = list(base)
            a[i] = v
            out.append(a)
    return out


def _bad_mat(rest: Args, slot: int = 0) -> list[Args]:
    return [[*rest[:slot], *m, *rest[slot:]] for m in BAD_MAT[:2]]


def matrix_rows() -> dict[str, list[Args]]:
    """Return the rows of the matrix module (seed)."""
    r: dict[str, list[Args]] = {}
    r["propagation"] = [[d] for d in [0.0, 1.0, -2.5, 0.123, 1e-30, 1e30, *BAD_FIN, -INF]]
    r["thin_lens"] = [[f] for f in [1.0, -1.0, 0.05, 3.0, -250.0, 1e3, 1e-30, 1e30, 1e-40,
                                    1e-310, 0.0, *BAD_FIN]]
    r["curved_mirror"] = [[c] for c in [0.0, 0.5, -0.5, -3.0, 1e-9, 1e30, 1e308, *BAD_FIN]]
    ci = [[c, n1, n2] for c in [0.0, 0.02, -0.05, 1e-9]
          for n1, n2 in [(1.0, 1.5), (1.5, 1.0), (1.333, 1.0), (1.5168, 1.5168), (1.0, 4.0)]]
    ci += _bad([0.02, 1.0, 1.5], {0: BAD_FIN, 1: [0.0, -1.0, NAN], 2: [0.0, INF]})
    r["curved_interface"] = ci
    pairs = [(MATS[i], MATS[j]) for i, j in [(0, 1), (1, 0), (0, 0), (2, 3), (4, 5), (5, 6),
                                             (7, 8), (8, 7), (9, 4), (10, 10), (11, 2), (3, 8)]]
    co = [[*s, *f] for s, f in pairs]
    co += [[*m, *MATS[0]] for m in BAD_MAT[:2]] + [[*MATS[0], *m] for m in BAD_MAT[2:]]
    r["compose"] = co
    guide = [v for _ in range(10) for v in [*_space(0.5), *_lens(0.3)]]
    chain = [v for _ in range(20) for v in [*_space(0.1), *_lens(0.5)]]
    r["system_matrix"] = [
        [], _lens(0.1), [*_space(0.2), *_lens(0.1), *_space(0.2)],
        [*_lens(0.2), *_space(0.25), *_lens(0.05)], guide, chain,
        [*MATS[8], *MATS[7], *MATS[4]], [*_space(1e20), *_lens(1e-20)],
        [*_lens(0.1), *BAD_MAT[0]], [*BAD_MAT[1]]]
    tr = [[*m, *ray] for m in MATS[:9] for ray in [(1.0, 0.0), (1e-3, -2e-4)]]
    tr += [[*MATS[2], 5.0, 0.1], [*MATS[1], 0.0, 1.0], [*MATS[8], 1e-10, 1e5]]
    tr += [[*m, 1.0, 0.0] for m in BAD_MAT[:2]] + [[*MATS[0], NAN, 0.0], [*MATS[0], 0.0, INF]]
    r["trace_ray"] = tr
    r["determinant"] = [list(m) for m in MATS] + [list(m) for m in BAD_MAT]
    return r


LAMS = [633e-9, 1064e-9, 10.6e-6]


def gaussian_rows() -> dict[str, list[Args]]:
    """Return the rows of the gaussian module."""
    r: dict[str, list[Args]] = {}
    rr = [[w0, lam, n] for w0 in [1e-6, 0.5e-3, 1e-3, 2e-2] for lam in LAMS for n in [1.0, 1.5]]
    rr += [[1e-20, 1e-6, 1.0], [1e20, 1e-6, 1.0]]
    rr += _bad([1e-3, 1064e-9, 1.0], {0: BAD_POS, 1: BAD_POS, 2: BAD_POS})
    r["rayleigh_range"] = rr
    r["divergence_half_angle"] = [list(a) for a in rr]
    br = [[1e-3, zr, z] for zr in [1.0, 0.01, 1e3] for z in [0.0, 0.5, -2.0, 1e3, 1e-9]]
    br += [[1e-3, 1e-17, 1e3], [1e-3, 1e17, 1e-3], [2e-5, 1e-20, -1e15]]
    br += _bad([1e-3, 1.0, 0.5], {0: BAD_POS, 1: BAD_POS, 2: BAD_FIN})
    r["beam_radius"] = br
    cu = [[zr, z] for zr in [1.0, 0.01, 1e3] for z in [0.0, 0.5, -2.0, 1e3, 1e-9, -1e-9]]
    cu += [[1.0, 1e25], [1e-25, 1e-25], [1e-20, 3e-20], [1e25, -1.0], [1e30, 1e-30]]
    cu += _bad([1.0, 0.5], {0: BAD_POS, 1: BAD_FIN})
    r["wavefront_curvature"] = cu
    r["gouy_phase"] = [list(a) for a in cu]
    wb = [[w, k, lam, n] for w in [1e-3, 2e-3, 0.5] for k in [0.0, 0.1, -0.1, 2.0, -50.0]
          for lam in LAMS[:2] for n in [1.0, 1.5]]
    wb += [[1e-20, 1e33, 1e-6, 1.0], [1e-150, 1e293, 1e-6, 1.0]]
    wb += _bad([1e-3, 0.1, 1064e-9, 1.0], {0: BAD_POS, 1: BAD_FIN, 2: BAD_POS, 3: BAD_POS})
    r["waist_from_beam"] = wb
    return r


def beam_rows() -> dict[str, list[Args]]:
    """Return the rows of the beam (q law) module."""
    r: dict[str, list[Args]] = {}
    qs = [(0.0, 1.0), (-0.5, 0.2), (2.0, 1e-3), (0.1, 3.3)]
    tq = [[*m, *q] for m in MATS[:9] for q in qs]
    tq += [[*_lens(0.1), 1e20, 1e20], [*_space(1e20), 1e20, 1e20], [*MATS[8], 1e-3, 1e-3]]
    tq += [[1.0, 1.0, 0.0, 0.0, 0.0, 1.0]]
    tq += [*_bad_mat([0.0, 1.0]), [*MATS[0], 0.0, 0.0], [*MATS[0], 1.0, -1.0],
           [*MATS[0], NAN, 1.0], [*MATS[0], 0.0, INF]]
    r["transform_q"] = tq
    wa = [[*m, w0, pos, 1064e-9, n1, n2] for m, n1, n2 in SYSTEMS[:7]
          for w0, pos in [(1e-3, 0.0), (0.5e-3, -0.2), (2e-3, 1.0)]]
    wa += [[*MATS[0], 1e-3, 0.0, 633e-9, 1.0, 1.0],
           [1.0, 0.0, 0.0, -1.0, 1e-3, 0.0, 1e-6, 1.0, 1.0]]
    base = [*MATS[0], 1e-3, 0.0, 1064e-9, 1.0, 1.0]
    wa += _bad_mat(base[4:]) + _bad(base, {4: [0.0, NAN], 5: [INF], 6: BAD_POS, 7: [0.0],
                                            8: [-1.0, NAN]})
    r["waist_after_system"] = wa
    return r


CAVITIES = [(1.0, 0.5, 0.5), (1.0, 0.0, 0.5), (1.0, 1e-9, 1e-9), (2.0, 1e-12, 1e-12),
            (1.0, 0.9, 0.9), (1.0, 1.9, 1.9), (0.3, 2.0, 0.0), (1.0, -0.2, 0.6), (1.0, 1.0, 1.0),
            (1.0, 0.0, 0.0), (1.0, 3.0, 0.2), (1e-6, 5e5, 5e5), (0.25, 1.0, 2.0), (1.0, 0.0, 1.0),
            (2.0, 0.5, 0.5), (3.0, 1.0 / 3.0, 1.0 / 3.0)]


def cavity_rows() -> dict[str, list[Args]]:
    """Return the rows of the cavity module."""
    r: dict[str, list[Args]] = {}
    g = [[length, c] for length in [0.1, 1.0, 2.5] for c in [0.0, 0.5, -0.5, 1e-9, 2.0, 0.4]]
    r["g_parameter"] = g + _bad([1.0, 0.5], {0: BAD_POS, 1: BAD_FIN})
    cw = [[*cv, lam] for cv in CAVITIES for lam in [1064e-9, 633e-9]]
    cw += _bad([1.0, 0.5, 0.5, 1064e-9], {0: BAD_POS, 1: BAD_FIN, 2: [NAN], 3: [0.0, NAN]})
    r["cavity_waist"] = cw
    r["mirror_spot_radii"] = [list(a) for a in cw]
    gp = [list(cv) for cv in CAVITIES]
    r["gouy_phase_one_pass"] = gp + _bad([1.0, 0.5, 0.5], {0: BAD_POS, 1: BAD_FIN, 2: [INF]})
    return r


def lens_rows() -> dict[str, list[Args]]:
    """Return the rows of the lens and cardinal modules."""
    r: dict[str, list[Args]] = {}
    tl = [[0.02, -0.02, 0.005, 1.5168, 1.0], [0.05, 0.0, 0.004, 1.5, 1.0],
          [0.05, 0.04, 0.01, 1.6, 1.0], [2.0, -2.0, 1.0, 1.5, 1.0],
          [0.02, -0.02, 0.005, 1.5, 1.333],
          [0.05, 0.05, 0.0, 1.5, 1.0], [0.0, 0.0, 0.01, 1.5, 1.0], [-0.03, 0.01, 0.002, 1.7, 1.0],
          [1e-9, -1e-9, 0.01, 1.5, 1.0], [100.0, -100.0, 0.001, 1.8, 1.0]]
    tl += _bad([0.02, -0.02, 0.005, 1.5, 1.0], {0: BAD_FIN, 1: [NAN], 2: [-1e-3, INF],
                                                 3: [0.0, NAN], 4: [-1.0]})
    r["thick_lens_matrix"] = tl
    r["thick_lens_focal_length"] = [list(a) for a in tl]
    im = [[f, s] for f in [0.1, -0.05, 2.0] for s in [0.3, 0.05, -0.2, 1.0, 0.0, 1e30, 1e-30]]
    im += [[0.1, 0.1], [1e10, 1e30], [1e-10, 1e-30], [2.0, 2.0000001]]
    im += _bad([0.1, 0.3], {0: [0.0, NAN, INF], 1: BAD_FIN})
    r["thin_lens_image"] = im
    cp = [[*m, n1, n2] for m, n1, n2 in SYSTEMS]
    cp += [[1.0, 0.0, 0.0, 1.0, 1.0, 1.0], [1.0, 2.0, 1e-12, 1.0, 1.0, 1.0]]
    cp += _bad_mat([1.0, 1.0]) + _bad([*_lens(0.1), 1.0, 1.0], {4: BAD_POS, 5: [0.0, NAN]})
    r["cardinal_points"] = cp
    return r


def seidel_rows() -> dict[str, list[Args]]:
    """Return the rows of the seidel module."""
    sd = []
    for c, n1, n2 in [(0.02, 1.0, 1.5168), (-0.03, 1.5168, 1.0), (0.05, 1.0, 1.62),
                      (0.0, 1.0, 1.5), (-0.01, 1.62, 1.0)]:
        for h, u in [(1.0, 0.0), (2.0, -0.05), (0.5, 0.1)]:
            for hb, ub in [(0.0, 0.1), (-0.3, 0.2)]:
                sd.append([c, n1, n2, h, u, hb, ub])
    sd += [[0.02, 1.0, 1.5, 1.0, -0.02, 0.0, 0.1], [0.02, 1.0, 1.5, 1.0, -0.02, 0.4, -0.1],
           [0.02, 1.5, 1.5, 1.0, 0.1, 0.5, 0.1], [0.02, 1.0, 1.5, 0.0, 0.1, 0.5, 0.1],
           [0.04, 1.0, 1.5, 2.5, 0.0, 0.0, 0.05]]
    sd += _bad([0.02, 1.0, 1.5, 1.0, 0.0, 0.0, 0.1],
               {0: BAD_FIN, 1: [0.0, NAN], 2: [-1.5], 3: [NAN], 4: [INF], 5: [NAN], 6: [-INF]})
    return {"surface_seidel": sd}


def value_rows() -> dict[str, list[Args]]:
    """Return the argument rows of every function, in the order of the signature."""
    r: dict[str, list[Args]] = {}
    for part in [matrix_rows, gaussian_rows, beam_rows, cavity_rows, lens_rows, seidel_rows]:
        r.update(part())
    return r


# ---- the generator ---------------------------------------------------------------------------


@dataclass
class Typ:
    """A fixture type: numpy float64 or float32."""

    d: type
    eps: float = field(init=False)
    max: float = field(init=False)
    tiny: float = field(init=False)

    def __post_init__(self) -> None:
        """Set the constants of the type."""
        info = np.finfo(self.d)
        self.eps, self.max, self.tiny = float(info.eps), float(info.max), float(info.tiny)

    def r(self, v: float) -> float:
        """Return v rounded to the type, as an exact float64."""
        with np.errstate(over="ignore"):
            return float(self.d(v))

    @property
    def is_f32(self) -> bool:
        """Return True for float32."""
        return self.d is np.float32


@dataclass
class Row:
    """One fixture row."""

    function: str
    variant: str
    args: Args
    error: str = "-"
    o: mp.mpf | None = None
    scale: mp.mpf | None = None
    k: int | None = None
    x: float | None = None


def pick(spec: Spec, variant: str, am: list[mp.mpf]) -> mp.mpf:
    """Return one field of the route O result."""
    v = spec.o(am)
    return v if variant == "-" else v[variant]


def _derivative(fn: Callable[[mp.mpf], mp.mpf], at: mp.mpf) -> mp.mpf:
    try:
        return mp.diff(fn, at)
    except F.NoValueError:
        return mp.mpf(0)


@dataclass
class Gen:
    """The rows of one fixture file and the counts of its header."""

    typ: Typ
    rows: list[Row] = field(default_factory=list)
    s_diff: mp.mpf = field(default_factory=lambda: mp.mpf(0))
    s_rows: int = 0
    mirror_err: dict[str, float] = field(default_factory=dict)
    dropped: int = 0
    x_dropped: int = 0

    def scale(self, spec: Spec, variant: str, am: list[mp.mpf]) -> mp.mpf:
        """Return the scale of a value row (the kinds of the file header)."""
        variants = spec.variants if spec.scale == "complex" else [variant]
        values = [pick(spec, v, am) for v in variants]
        sc = mp.sqrt(mp.fsum(v * v for v in values))
        for i, ai in enumerate(am):
            if ai == 0:
                continue
            ds = []
            for v in variants:

                def fi(t: mp.mpf, i: int = i, v: str = v) -> mp.mpf:
                    aa = list(am)
                    aa[i] = t
                    return pick(spec, v, aa)

                ds.append(_derivative(fi, ai))
            sc += abs(ai) * mp.sqrt(mp.fsum(dv * dv for dv in ds))
        return sc

    def oracle(self, spec: Spec, am: list[mp.mpf]) -> dict[str, mp.mpf] | None:
        """Return every field of route O, or None when the result has no value in the type."""
        try:
            v = spec.o(am)
        except F.NoValueError:
            return None
        fields = {"-": v} if spec.variants == ["-"] else v
        if any(not mp.isfinite(o) or abs(o) > self.typ.max for o in fields.values()):
            return None
        return fields

    def add(self, fname: str, spec: Spec, ar: Args) -> None:
        """Compute and add the rows of the rounded inputs ar (one per field, or one error)."""
        bad = spec.check(ar)
        if bad is not None:
            self.rows.append(Row(fname, "-", ar, f"InvalidInput:{bad}"))
            return
        am = [mp.mpf(v) for v in ar]
        fields = self.oracle(spec, am)
        if fields is None:
            self.rows.append(Row(fname, "-", ar, "NoValue"))
            return
        s_fields = spec.s(am)
        s_fields = {"-": s_fields} if spec.variants == ["-"] else s_fields
        for variant, o in fields.items():
            if 0 < abs(o) < self.typ.tiny:
                self.dropped += 1
                continue
            sc = self.scale(spec, variant, am)
            self.route_s(f"{fname} {variant} {ar}", o, s_fields[variant], sc)
            self.measure_mirror(fname, variant, ar, o, sc)
            self.rows.append(Row(fname, variant, ar, o=o, scale=sc,
                                 x=self.route_x(fname, spec, variant, ar, (o, sc))))

    def route_s(self, where: str, o: mp.mpf, s: mp.mpf, sc: mp.mpf) -> None:
        """Stop when route S differs from route O."""
        d = abs(o - s) / max(abs(o), abs(sc), mp.mpf(10) ** -300)
        if d > S_TOL:
            msg = f"{where}: routes O and S differ: {o} {s}"
            raise SystemExit(msg)
        self.s_diff = max(self.s_diff, d)
        self.s_rows += 1

    def measure_mirror(self, fname: str, variant: str, ar: Args, o: mp.mpf, sc: mp.mpf) -> None:
        """Record the error of the float mirror in units of eps * scale."""
        mv = M.mirror(fname, self.typ.d, variant, ar)
        if not math.isfinite(mv):
            msg = f"{fname} {variant} {ar}: the mirror gives {mv}, the oracle {o}"
            raise SystemExit(msg)
        unit_err = self.typ.eps * float(sc)
        diff = abs(float(mp.mpf(mv) - o))
        if unit_err > 0:
            e = diff / unit_err
        elif diff == 0:
            e = 0.0
        else:
            msg = f"{fname} {variant} {ar}: exact row, the mirror gives {mv}, the oracle {o}"
            raise SystemExit(msg)
        self.mirror_err[fname] = max(self.mirror_err.get(fname, 0.0), e)

    def route_x(self, fname: str, spec: Spec, variant: str, ar: Args,
                oracle: tuple[mp.mpf, mp.mpf]) -> float | None:
        """Return the route X value, or None (no route X, or dropped)."""
        if fname not in F.ROUTE_X:
            return None
        o, sc = oracle
        try:
            xv = F.x_value(fname, variant, ar)
        except (ValueError, ZeroDivisionError, OverflowError, KeyError):
            xv = None
        if xv is not None and math.isfinite(xv) and abs(xv - float(o)) <= spec.xtol * max(
                float(sc), 1.0):
            return xv
        self.x_dropped += 1
        return None

    def run(self, specs: dict[str, Spec], rows: dict[str, list[Args]]) -> None:
        """Compute every row, then set the tolerance factors."""
        for fname, spec in specs.items():
            for args in rows[fname]:
                self.add(fname, spec, [self.typ.r(v) for v in args])
        for row in self.rows:
            if row.o is None:
                continue
            k = 16
            while k < 4 * self.mirror_err[row.function]:
                k *= 2
            row.k = k


def text(v: float | None) -> str:
    """Return the shortest round-trip text of a float, or '-' for None."""
    return "-" if v is None else repr(float(v))


def header(gen: Gen, n_rows: int, date: str) -> list[str]:
    """Return the header lines of a fixture file."""
    kind = "f32" if gen.typ.is_f32 else "f64"
    return [
        (f"# generator: tools/oracle/gen_fixtures.py {VERSION}; python {platform.python_version()};"
         f" mpmath {mp.__version__}; numpy {np.__version__}; date {date}"),
        f"# file: {kind} values of every function of the plan; {n_rows} rows",
        ("# eps = 2^-52 (f64 file) or 2^-23 (f32 file); every argument of the f32 file is an f32"
         " value and the oracle is computed at these values; an oracle value is the nearest"
         f" binary64 value; route O: mpmath {mp.__version__} at {DIGITS} digits (150 digits"
         " in the round-trip matrix of a cavity and in the exact ray trace)"),
        ("# columns: args are the numeric arguments in the order of the signature, ';' between"
         " them; a matrix is a;b;c;d, a ray height;slope, a complex number re;im, a waist"
         " radius;position, a slice of matrices is spread out; variant: '-' for a scalar result"
         " or an error row, else the field of the result (a, b, c, d; height, slope; re, im;"
         " radius, position; distance, magnification; mirror_1, mirror_2; the cardinal points;"
         " the Seidel sums)"),
        ("# error: '-' (a value), NoValue (Error::NoValue) or InvalidInput:<name>; o: the oracle"
         " value ('-' for an error row); o_dec: 30 digits; a result with one field that is not"
         " a finite value of the type is one NoValue row"),
        ("# route O check: |y - o| <= k * eps * scale. scale: |o| + sum of |a * do/da| over the"
         " numeric arguments a (the rounding of an input); for the complex result of"
         " transform_q |z| + sum of |a| |dz/da|, the same for both parts"),
        ("# k: the smallest power of two >= 4 * (largest error of the float mirror of the stated"
         " method in this type, tools/oracle/mirror.py, in units of eps * scale) per function,"
         " at least 16"),
        ("# x (route X): numpy float64 of the textbook form (no independent paraxial optics"
         " package is installed); '-': none, or dropped (farther than 1e-6 * max(scale, 1)"
         " from o); check |y - x| <= k * eps * scale + |x - o|"),
        (f"# largest relative difference of routes O and S: {mp.nstr(gen.s_diff, 3)} over"
         f" {gen.s_rows} rows"),
        "# largest error of the float mirror per function (units of eps * scale): "
        + ", ".join(f"{n} {e:.1f}" for n, e in sorted(gen.mirror_err.items())),
        (f"# rows not written: value below the smallest normal value of the type: {gen.dropped};"
         f" x values dropped: {gen.x_dropped}"),
    ]


def write(typ: Typ, date: str) -> tuple[str, int]:
    """Write one fixture file and return its name and row count."""
    gen = Gen(typ)
    gen.run(build_specs(), value_rows())
    out = []
    for row in gen.rows:
        o = row.o
        args = ";".join(text(a) for a in row.args) if row.args else "-"
        out.append("\t".join([
            row.function, row.variant, args, row.error,
            "-" if o is None else repr(float(o)), "-" if o is None else mp.nstr(o, 30),
            "-" if o is None else repr(float(row.scale)), "-" if o is None else str(row.k),
            text(row.x)]))
    name = "values_f32.tsv" if typ.is_f32 else "values.tsv"
    lines = [*header(gen, len(out), date), "\t".join(COLUMNS), *out]
    (FIX / name).write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(f"{name}: {len(out)} rows; O-S {mp.nstr(gen.s_diff, 3)}; dropped {gen.dropped};"
          f" x dropped {gen.x_dropped}")
    print("  mirror: " + ", ".join(f"{n} {e:.1f}" for n, e in sorted(gen.mirror_err.items())))
    return name, len(out)


def main() -> None:
    """Write both fixture files and the MANIFEST."""
    p = argparse.ArgumentParser()
    p.add_argument("--date", required=True)
    date = p.parse_args().date
    FIX.mkdir(parents=True, exist_ok=True)
    files = [write(Typ(np.float64), date), write(Typ(np.float32), date)]
    m = [("# sha256 of each fixture file and of the generator sources; rows = data rows (0 for a"
          " source file). Written by tools/oracle/gen_fixtures.py; checked by"
          " tools/check_fixtures.py.")]
    m += [f"{hashlib.sha256((FIX / n).read_bytes()).hexdigest()}  {c}  tests/fixtures/{n}"
          for n, c in files]
    m += [f"{hashlib.sha256((ROOT / s).read_bytes()).hexdigest()}  0  {s}" for s in SOURCES]
    (FIX / "MANIFEST").write_text("\n".join(m) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
