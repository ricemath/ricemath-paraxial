"""Float mirror of the methods of ricemath-paraxial, in numpy float64 and float32.

Each function repeats the method that the crate (seed functions) or the stub module doc (row
functions) states, operation by operation, in the type of the fixture file. The generator
measures the error of the mirror against the oracle and sets the tolerance factor k of each
row from it. The mirror is not code under test and no fixture value comes from it.
"""

import math
from collections.abc import Callable

import numpy as np

Scalar = np.floating
Method = Callable[[type, str, list[Scalar]], Scalar]


def _pick(v: str, fields: dict[str, Scalar]) -> Scalar:
    return fields[v]


def _abcd(a: Scalar, b: Scalar, c: Scalar, d: Scalar) -> dict[str, Scalar]:
    return {"a": a, "b": b, "c": c, "d": d}


# ---- matrix (seed) -------------------------------------------------------------------------------


def _propagation(d: type, v: str, a: list[Scalar]) -> Scalar:
    return _pick(v, _abcd(d(1), a[0], d(0), d(1)))


def _thin_lens(d: type, v: str, a: list[Scalar]) -> Scalar:
    return _pick(v, _abcd(d(1), d(0), -(d(1) / a[0]), d(1)))


def _curved_mirror(d: type, v: str, a: list[Scalar]) -> Scalar:
    return _pick(v, _abcd(d(1), d(0), -(a[0] * d(2)), d(1)))


def _curved_interface(d: type, v: str, a: list[Scalar]) -> Scalar:
    c, n1, n2 = a
    return _pick(v, _abcd(d(1), d(0), ((n1 - n2) * c) / n2, n1 / n2))


def compose(s: list[Scalar], f: list[Scalar]) -> list[Scalar]:
    """Return second * first by the order of the crate."""
    return [s[0] * f[0] + s[1] * f[2], s[0] * f[1] + s[1] * f[3],
            s[2] * f[0] + s[3] * f[2], s[2] * f[1] + s[3] * f[3]]


def _compose(_d: type, v: str, a: list[Scalar]) -> Scalar:
    return _pick(v, _abcd(*compose(a[0:4], a[4:8])))


def _system(d: type, v: str, a: list[Scalar]) -> Scalar:
    m = [d(1), d(0), d(0), d(1)]
    for i in range(0, len(a), 4):
        m = compose(a[i:i + 4], m)
    return _pick(v, _abcd(*m))


def _trace(_d: type, v: str, a: list[Scalar]) -> Scalar:
    ma, mb, mc, md, y, u = a
    return _pick(v, {"height": ma * y + mb * u, "slope": mc * y + md * u})


def _det(_d: type, _v: str, a: list[Scalar]) -> Scalar:
    return a[0] * a[3] - a[1] * a[2]


# ---- gaussian ------------------------------------------------------------------------------------


def _rayleigh(d: type, w0: Scalar, lam: Scalar, n: Scalar) -> Scalar:
    return ((d(math.pi) * n) * w0) * (w0 / lam)


def _rayleigh_range(d: type, _v: str, a: list[Scalar]) -> Scalar:
    return _rayleigh(d, *a)


def _beam_radius(d: type, _v: str, a: list[Scalar]) -> Scalar:
    w0, zr, z = a
    return w0 * np.hypot(d(1), z / zr)


def _curvature(_d: type, _v: str, a: list[Scalar]) -> Scalar:
    zr, z = a
    h = np.hypot(z, zr)
    return (z / h) / h


def _gouy(_d: type, _v: str, a: list[Scalar]) -> Scalar:
    zr, z = a
    return np.arctan2(z, zr)


def _divergence(d: type, _v: str, a: list[Scalar]) -> Scalar:
    w0, lam, n = a
    return lam / ((d(math.pi) * n) * w0)


def _waist_from_beam(d: type, v: str, a: list[Scalar]) -> Scalar:
    w, kappa, lam, n = a
    k = d(math.pi) * n
    b = (lam / (k * w)) / w
    h = np.hypot(kappa, b)
    z = (kappa / h) / h
    zr = (b / h) / h
    return _pick(v, {"radius": np.sqrt(lam / k) * np.sqrt(zr), "position": -z})


# ---- beam (q law) --------------------------------------------------------------------------------


def smith(nr: Scalar, ni: Scalar, dr: Scalar, di: Scalar) -> tuple[Scalar, Scalar]:
    """Return (nr + i ni) / (dr + i di) by Smith's division."""
    if abs(dr) >= abs(di):
        r = di / dr
        t = dr + di * r
        return (nr + ni * r) / t, (ni - nr * r) / t
    r = dr / di
    t = dr * r + di
    return (nr * r + ni) / t, (ni * r - nr) / t


def apply(m: list[Scalar], qr: Scalar, qi: Scalar) -> tuple[Scalar, Scalar]:
    """Return (A q + B) / (C q + D) by the order of the stub doc."""
    return smith(m[0] * qr + m[1], m[0] * qi, m[2] * qr + m[3], m[2] * qi)


def _transform_q(_d: type, v: str, a: list[Scalar]) -> Scalar:
    re, im = apply(a[0:4], a[4], a[5])
    return re if v == "re" else im


def _waist_after(d: type, v: str, a: list[Scalar]) -> Scalar:
    w0, pos, lam, n1, n2 = a[4:9]
    zr = _rayleigh(d, w0, lam, n1)
    re, im = apply(a[0:4], -pos, zr)
    return _pick(v, {"radius": np.sqrt(lam / (d(math.pi) * n2)) * np.sqrt(im),
                     "position": -re})


# ---- cavity --------------------------------------------------------------------------------------


def _g(d: type, _v: str, a: list[Scalar]) -> Scalar:
    return d(1) - a[0] * a[1]


def _cavity_parts(d: type, a: list[Scalar]) -> tuple[Scalar, ...]:
    length, c1, c2 = a[0], a[1], a[2]
    u1, u2 = length * c1, length * c2
    g1, g2 = d(1) - u1, d(1) - u2
    p = g1 * g2
    s = u1 + u2
    m = u1 * u2
    q = s - m
    den = s - (m + m)
    return u1, g1, g2, p, q, den


def _cavity_waist(d: type, v: str, a: list[Scalar]) -> Scalar:
    length, lam = a[0], a[3]
    u1, g1, g2, p, q, den = _cavity_parts(d, a)
    if g1 == d(0) and g2 == d(0):
        return _pick(v, {"radius": np.sqrt(((lam * length) / d(math.pi)) * d(0.5)),
                         "position": length * d(0.5)})
    radius = np.sqrt(((lam * length) / d(math.pi)) * ((np.sqrt(p) * np.sqrt(q)) / abs(den)))
    return _pick(v, {"radius": radius, "position": (length * (g2 * u1)) / den})


def _spots(d: type, v: str, a: list[Scalar]) -> Scalar:
    length, lam = a[0], a[3]
    _u1, g1, g2, _p, q, _den = _cavity_parts(d, a)
    k = (lam * length) / d(math.pi)
    if g1 == d(0) and g2 == d(0):
        return _pick(v, {"mirror_1": np.sqrt(k), "mirror_2": np.sqrt(k)})
    return _pick(v, {"mirror_1": np.sqrt(k * np.sqrt(g2 / (g1 * q))),
                     "mirror_2": np.sqrt(k * np.sqrt(g1 / (g2 * q)))})


def _gouy_pass(d: type, _v: str, a: list[Scalar]) -> Scalar:
    _u1, g1, _g2, p, q, _den = _cavity_parts(d, a)
    s = np.sqrt(p)
    if g1 < d(0):
        s = -s
    return np.arctan2(np.sqrt(q), s)


# ---- lens ----------------------------------------------------------------------------------------


def _lens_parts(a: list[Scalar]) -> tuple[Scalar, Scalar, Scalar]:
    c1, c2, t, n, n0 = a
    p1, p2 = (n - n0) * c1, (n0 - n) * c2
    return p1, p2, (p1 + p2) - ((t * p1) * p2) / n


def _thick_matrix(d: type, v: str, a: list[Scalar]) -> Scalar:
    t, n, n0 = a[2], a[3], a[4]
    p1, p2, p = _lens_parts(a)
    return _pick(v, _abcd(d(1) - (t * p1) / n, (t * n0) / n, -(p / n0), d(1) - (t * p2) / n))


def _thick_focal(_d: type, _v: str, a: list[Scalar]) -> Scalar:
    return a[4] / _lens_parts(a)[2]


def _image(d: type, v: str, a: list[Scalar]) -> Scalar:
    f, s = a
    dist = f / (d(1) - f / s) if abs(s) >= abs(f) else s / (s / f - d(1))
    return _pick(v, {"distance": dist, "magnification": f / (f - s)})


def _cardinal(d: type, v: str, a: list[Scalar]) -> Scalar:
    ma, _mb, mc, md, n1, n2 = a
    r = n1 / n2
    one = d(1)
    return _pick(v, {"power": -(n2 * mc), "front_focal_point": md / mc,
                     "back_focal_point": -(ma / mc), "front_principal_point": (md - r) / mc,
                     "back_principal_point": (one - ma) / mc, "front_nodal_point": (md - one) / mc,
                     "back_nodal_point": (r - ma) / mc})


# ---- seidel --------------------------------------------------------------------------------------


def _seidel(_d: type, v: str, a: list[Scalar]) -> Scalar:
    c, n, n2, h, u, hb, ub = a
    big_a = n * (h * c + u)
    big_ab = n * (hb * c + ub)
    nn = n * n2
    dn = (n - n2) / nn
    dn2 = ((n - n2) * (n + n2)) / (nn * nn)
    du = big_a * dn2 - (h * c) * dn
    lag = big_ab * h - big_a * hb
    hab = h * big_ab
    return _pick(v, {
        "spherical": -(big_a * big_a * h * du),
        "coma": -(big_a * big_ab * h * du),
        "astigmatism": -(big_ab * big_ab * h * du),
        "petzval": -(lag * lag * c * dn),
        "distortion": big_ab * hb * c * ((hab + hab) - hb * big_a) * dn
        - big_ab * big_ab * big_ab * h * dn2,
    })


METHODS: dict[str, Method] = {
    "propagation": _propagation,
    "thin_lens": _thin_lens,
    "curved_mirror": _curved_mirror,
    "curved_interface": _curved_interface,
    "compose": _compose,
    "system_matrix": _system,
    "trace_ray": _trace,
    "determinant": _det,
    "rayleigh_range": _rayleigh_range,
    "beam_radius": _beam_radius,
    "wavefront_curvature": _curvature,
    "gouy_phase": _gouy,
    "divergence_half_angle": _divergence,
    "waist_from_beam": _waist_from_beam,
    "transform_q": _transform_q,
    "waist_after_system": _waist_after,
    "g_parameter": _g,
    "cavity_waist": _cavity_waist,
    "mirror_spot_radii": _spots,
    "gouy_phase_one_pass": _gouy_pass,
    "thick_lens_matrix": _thick_matrix,
    "thick_lens_focal_length": _thick_focal,
    "thin_lens_image": _image,
    "cardinal_points": _cardinal,
    "surface_seidel": _seidel,
}


def mirror(fname: str, d: type, variant: str, args: list[float]) -> float:
    """Return the mirror value of one row in the type d, as a float (inf or nan allowed)."""
    with np.errstate(all="ignore"):
        return float(METHODS[fname](d, variant, [d(v) for v in args]))
