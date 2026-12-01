"""Oracle of ricemath-paraxial: route O, route S and route X of every function.

Route O and route S are mpmath at the precision that gen_fixtures.py sets (60 digits) before it
loads this module. Route O is the closed form of each relation. Route S is a second, independent
mpmath calculation: a product of mpmath matrices, the trace of unit rays, complex arithmetic of
the q parameter, the self-consistent q of the round-trip matrix of a cavity, Newton's form of the
lens equation, and an exact (real) ray trace through a spherical surface for the spherical
aberration. Route X is numpy float64 of the textbook form. No route calls the code under test.

Each oracle function takes the variant text (the field of a structured result) and the
arguments of one fixture row as a list in the order of the Rust signature (a matrix is spread as
a;b;c;d, a ray as height;slope, a complex number as re;im, a waist as radius;position, a slice of
matrices is spread out).
"""

import math
from collections.abc import Callable

import mpmath as mp
import numpy as np


class NoValueError(Exception):
    """The inputs are valid, but the function has no finite value (Error::NoValue)."""


def no_value(reason: str) -> NoValueError:
    """Return the NoValueError with this reason."""
    return NoValueError(reason)


MAT = ["a", "b", "c", "d"]
RAY = ["height", "slope"]
CPLX = ["re", "im"]
WAIST = ["radius", "position"]
IMAGE = ["distance", "magnification"]
SPOTS = ["mirror_1", "mirror_2"]
CARD = ["power", "front_focal_point", "back_focal_point", "front_principal_point",
        "back_principal_point", "front_nodal_point", "back_nodal_point"]
SEIDEL = ["spherical", "coma", "astigmatism", "petzval", "distortion"]

Fields = dict[str, mp.mpf]


def _div(num: mp.mpf, den: mp.mpf) -> mp.mpf:
    if den == 0:
        msg = "division by zero"
        raise no_value(msg)
    return num / den


def _mat(a: list[mp.mpf]) -> mp.matrix:
    return mp.matrix([[a[0], a[1]], [a[2], a[3]]])


def _fields(m: mp.matrix) -> Fields:
    return {"a": m[0, 0], "b": m[0, 1], "c": m[1, 0], "d": m[1, 1]}


def _abcd(a: mp.mpf, b: mp.mpf, c: mp.mpf, d: mp.mpf) -> Fields:
    return {"a": a, "b": b, "c": c, "d": d}


# ---- matrix (seed) -----------------------------------------------------------------------------


def propagation_o(a: list[mp.mpf]) -> Fields:
    """Return [[1, d], [0, 1]] (route O)."""
    return _abcd(mp.mpf(1), a[0], mp.mpf(0), mp.mpf(1))


def _unit_rays(trace: Callable[[mp.mpf, mp.mpf], tuple[mp.mpf, mp.mpf]]) -> Fields:
    y1, u1 = trace(mp.mpf(1), mp.mpf(0))
    y2, u2 = trace(mp.mpf(0), mp.mpf(1))
    return _abcd(y1, y2, u1, u2)


def propagation_s(a: list[mp.mpf]) -> Fields:
    """Return the matrix from the trace of the two unit rays over the distance (route S)."""
    return _unit_rays(lambda y, u: (y + a[0] * u, u))


def thin_lens_o(a: list[mp.mpf]) -> Fields:
    """Return [[1, 0], [-1/f, 1]] (route O)."""
    return _abcd(mp.mpf(1), mp.mpf(0), -1 / a[0], mp.mpf(1))


def _interface(c: mp.mpf, n1: mp.mpf, n2: mp.mpf) -> mp.matrix:
    """Return the interface matrix from the paraxial refraction law on the unit rays."""
    return _mat(list(_unit_rays(lambda y, u: (y, (n1 * u - y * c * (n2 - n1)) / n2)).values()))


def thin_lens_s(a: list[mp.mpf]) -> Fields:
    """Return the lens as two interfaces of a glass of index 3/2 with no thickness (route S)."""
    n = mp.mpf(3) / 2
    c1 = 1 / (a[0] * (n - 1))
    return _fields(_interface(mp.mpf(0), n, mp.mpf(1)) * _interface(c1, mp.mpf(1), n))


def curved_mirror_o(a: list[mp.mpf]) -> Fields:
    """Return [[1, 0], [-2c, 1]] (route O)."""
    return _abcd(mp.mpf(1), mp.mpf(0), -2 * a[0], mp.mpf(1))


def curved_mirror_s(a: list[mp.mpf]) -> Fields:
    """Return the unfolded mirror as a thin lens of focal length 1 / (2c) (route S)."""
    if a[0] == 0:
        return _abcd(mp.mpf(1), mp.mpf(0), mp.mpf(0), mp.mpf(1))
    return thin_lens_s([1 / (2 * a[0])])


def curved_interface_o(a: list[mp.mpf]) -> Fields:
    """Return [[1, 0], [(n1 - n2) c / n2, n1 / n2]] (route O)."""
    c, n1, n2 = a
    return _abcd(mp.mpf(1), mp.mpf(0), (n1 - n2) * c / n2, n1 / n2)


def curved_interface_s(a: list[mp.mpf]) -> Fields:
    """Return the matrix from the refraction law n' u' = n u - y c (n' - n) (route S)."""
    return _fields(_interface(a[0], a[1], a[2]))


def compose_o(a: list[mp.mpf]) -> Fields:
    """Return the product second * first by the explicit sums (route O)."""
    sa, sb, sc, sd, fa, fb, fc, fd = a
    return _abcd(sa * fa + sb * fc, sa * fb + sb * fd, sc * fa + sd * fc, sc * fb + sd * fd)


def compose_s(a: list[mp.mpf]) -> Fields:
    """Return the mpmath matrix product (route S)."""
    return _fields(_mat(a[0:4]) * _mat(a[4:8]))


def system_o(a: list[mp.mpf]) -> Fields:
    """Return E_k ... E_1 by repeated left products from the identity (route O)."""
    m = _abcd(mp.mpf(1), mp.mpf(0), mp.mpf(0), mp.mpf(1))
    for i in range(0, len(a), 4):
        m = compose_o([*a[i:i + 4], m["a"], m["b"], m["c"], m["d"]])
    return m


def system_s(a: list[mp.mpf]) -> Fields:
    """Return the mpmath product from the last element down to the first (route S)."""
    m = mp.eye(2)
    for i in reversed(range(0, len(a), 4)):
        m = m * _mat(a[i:i + 4])
    return _fields(m)


def trace_o(a: list[mp.mpf]) -> Fields:
    """Return (A y + B u, C y + D u) (route O)."""
    ma, mb, mc, md, y, u = a
    return {"height": ma * y + mb * u, "slope": mc * y + md * u}


def trace_s(a: list[mp.mpf]) -> Fields:
    """Return the mpmath product of the matrix and the ray vector (route S)."""
    v = _mat(a[0:4]) * mp.matrix([a[4], a[5]])
    return {"height": v[0], "slope": v[1]}


def det_o(a: list[mp.mpf]) -> mp.mpf:
    """Return A D - B C (route O)."""
    return a[0] * a[3] - a[1] * a[2]


def det_s(a: list[mp.mpf]) -> mp.mpf:
    """Return mpmath det (route S)."""
    return mp.det(_mat(a))


# ---- gaussian ------------------------------------------------------------------------------------


def rayleigh_o(a: list[mp.mpf]) -> mp.mpf:
    """Return zR = pi n w0^2 / lambda0 (route O)."""
    w0, lam, n = a
    return mp.pi * n * w0**2 / lam


def rayleigh_s(a: list[mp.mpf]) -> mp.mpf:
    """Return zR = pi w0^2 / (lambda0 / n), the wavelength in the medium (route S)."""
    w0, lam, n = a
    return mp.pi * w0 * w0 / (lam / n)


def beam_radius_o(a: list[mp.mpf]) -> mp.mpf:
    """Return w = w0 sqrt(1 + (z / zR)^2) (route O)."""
    w0, zr, z = a
    return w0 * mp.sqrt(1 + (z / zr) ** 2)


def beam_radius_s(a: list[mp.mpf]) -> mp.mpf:
    """Return w from -Im(1/q) = lambda / (pi n w^2) with lambda / (pi n) = w0^2 / zR (route S)."""
    w0, zr, z = a
    q = mp.mpc(z, zr)
    return mp.sqrt(w0 * w0 / zr / (-(1 / q).imag))


def curvature_o(a: list[mp.mpf]) -> mp.mpf:
    """Return 1/R = z / (z^2 + zR^2) (route O)."""
    zr, z = a
    return z / (z * z + zr * zr)


def curvature_s(a: list[mp.mpf]) -> mp.mpf:
    """Return Re(1/q), q = z + i zR (route S)."""
    zr, z = a
    return (1 / mp.mpc(z, zr)).real


def gouy_o(a: list[mp.mpf]) -> mp.mpf:
    """Return atan(z / zR) (route O)."""
    zr, z = a
    return mp.atan(z / zr)


def gouy_s(a: list[mp.mpf]) -> mp.mpf:
    """Return asin(z / |q|) (route S)."""
    zr, z = a
    return mp.asin(z / abs(mp.mpc(z, zr)))


def divergence_o(a: list[mp.mpf]) -> mp.mpf:
    """Return lambda0 / (pi n w0) (route O)."""
    w0, lam, n = a
    return lam / (mp.pi * n * w0)


def divergence_s(a: list[mp.mpf]) -> mp.mpf:
    """Return the far-field limit w(z) / z = w0 / zR (route S)."""
    w0, lam, n = a
    return w0 / rayleigh_s([w0, lam, n])


def waist_from_beam_o(a: list[mp.mpf]) -> Fields:
    """Return the waist from 1/q = kappa - i b, b = lambda0 / (pi n w^2) (route O)."""
    w, kappa, lam, n = a
    b = lam / (mp.pi * n * w * w)
    den = kappa * kappa + b * b
    zr = b / den
    return {"radius": mp.sqrt(lam * zr / (mp.pi * n)), "position": -kappa / den}


def waist_from_beam_s(a: list[mp.mpf]) -> Fields:
    """Return the waist from the complex q = 1 / (kappa - i b) (route S)."""
    w, kappa, lam, n = a
    q = 1 / mp.mpc(kappa, -lam / (mp.pi * n * w**2))
    return {"radius": w / mp.sqrt(1 + (q.real / q.imag) ** 2), "position": -q.real}


# ---- beam (q law) ------------------------------------------------------------------------------


def transform_q_o(a: list[mp.mpf]) -> Fields:
    """Return q' = (A q + B) / (C q + D) by the real and imaginary parts (route O)."""
    ma, mb, mc, md, qr, qi = a
    nr, ni, dr, di = ma * qr + mb, ma * qi, mc * qr + md, mc * qi
    den = dr * dr + di * di
    if den == 0:
        msg = "C q + D is zero"
        raise no_value(msg)
    return {"re": (nr * dr + ni * di) / den, "im": (ni * dr - nr * di) / den}


def transform_q_s(a: list[mp.mpf]) -> Fields:
    """Return the mpmath complex quotient (route S)."""
    q = mp.mpc(a[4], a[5])
    den = a[2] * q + a[3]
    if den == 0:
        msg = "C q + D is zero"
        raise no_value(msg)
    r = (a[0] * q + a[1]) / den
    return {"re": r.real, "im": r.imag}


def waist_after_o(a: list[mp.mpf]) -> Fields:
    """Return the output waist from the q law in parts (route O)."""
    ma, mb, mc, md, w0, pos, lam, n1, n2 = a
    zr = mp.pi * n1 * w0**2 / lam
    q = transform_q_o([ma, mb, mc, md, -pos, zr])
    if q["im"] <= 0:
        msg = "the output q has no positive imaginary part"
        raise no_value(msg)
    return {"radius": mp.sqrt(lam * q["im"] / (mp.pi * n2)), "position": -q["re"]}


def waist_after_s(a: list[mp.mpf]) -> Fields:
    """Return the output waist from the beam radius and curvature at the output plane (S)."""
    ma, mb, mc, md, w0, pos, lam, n1, n2 = a
    q1 = mp.mpc(-pos, mp.pi * w0 * w0 / (lam / n1))
    den = mc * q1 + md
    if den == 0:
        msg = "C q + D is zero"
        raise no_value(msg)
    q = (ma * q1 + mb) / den
    if q.imag <= 0:
        msg = "the output q has no positive imaginary part"
        raise no_value(msg)
    inv = 1 / q
    w = mp.sqrt(lam / (mp.pi * n2 * -inv.imag))
    return waist_from_beam_s([w, inv.real, lam, n2])


# ---- cavity --------------------------------------------------------------------------------------


def g_o(a: list[mp.mpf]) -> mp.mpf:
    """Return g = 1 - L c (route O)."""
    return 1 - a[0] * a[1]


def g_s(a: list[mp.mpf]) -> mp.mpf:
    """Return g = (R - L) / R with R = 1 / c, and 1 for a flat mirror (route S)."""
    if a[1] == 0:
        return mp.mpf(1)
    r = 1 / a[1]
    return (r - a[0]) / r


def _gs(a: list[mp.mpf]) -> tuple[mp.mpf, mp.mpf]:
    length, c1, c2 = a[0], a[1], a[2]
    g1, g2 = 1 - length * c1, 1 - length * c2
    p = g1 * g2
    if not (0 < p < 1 or g1 == g2 == 0):
        msg = "the cavity is not stable"
        raise no_value(msg)
    return g1, g2


def cavity_waist_o(a: list[mp.mpf]) -> Fields:
    """Return w0 and its distance from mirror 1 by the g-parameter forms (route O).

    The symmetric confocal cavity (g1 = g2 = 0) is the limit along g1 = g2.
    """
    length, lam = a[0], a[3]
    g1, g2 = _gs(a)
    if g1 == g2 == 0:
        return {"radius": mp.sqrt(lam * length / (2 * mp.pi)), "position": length / 2}
    p = g1 * g2
    den = g1 + g2 - 2 * p
    w04 = (lam * length / mp.pi) ** 2 * p * (1 - p) / den**2
    return {"radius": mp.root(w04, 4), "position": length * g2 * (1 - g1) / den}


def _mirror(c: mp.mpf) -> mp.matrix:
    return mp.matrix([[1, 0], [-2 * c, 1]])


def _space(length: mp.mpf) -> mp.matrix:
    return mp.matrix([[1, length], [0, 1]])


def _self_q(m: mp.matrix) -> mp.mpc:
    """Return the root q of C q^2 + (D - A) q - B = 0 with Im q > 0."""
    a, b, c, d = m[0, 0], m[0, 1], m[1, 0], m[1, 1]
    if c == 0:
        msg = "no self-consistent q"
        raise no_value(msg)
    disc = mp.sqrt(mp.mpc((d - a) ** 2 + 4 * b * c))
    roots = [(-(d - a) + disc) / (2 * c), (-(d - a) - disc) / (2 * c)]
    good = [q for q in roots if q.imag > 0]
    if not good:
        msg = "no self-consistent q"
        raise no_value(msg)
    return good[0]


def _cavity_q(a: list[mp.mpf]) -> tuple[mp.mpc, mp.matrix]:
    """Return the self-consistent q at mirror 1 and the round-trip matrix (150 digits).

    The round-trip matrix of the symmetric confocal cavity (g1 = g2 = 0) is -1 and leaves q
    free: there the route takes the limit along g1 = g2 = 1e-40.
    """
    length, c1, c2 = a[0], a[1], a[2]
    g1, g2 = _gs(a)
    with mp.workdps(150):
        if g1 == g2 == 0:
            c1, c2 = c1 - mp.mpf(10) ** -40 / length, c2 - mp.mpf(10) ** -40 / length
        rt = _mirror(c1) * _space(length) * _mirror(c2) * _space(length)
        return _self_q(rt), rt


def cavity_waist_s(a: list[mp.mpf]) -> Fields:
    """Return the waist from the self-consistent q of the round-trip matrix at mirror 1 (S)."""
    lam = a[3]
    q, _ = _cavity_q(a)
    return {"radius": mp.sqrt(lam * q.imag / mp.pi), "position": -q.real}


def spots_o(a: list[mp.mpf]) -> Fields:
    """Return the spot radii w1, w2 on the mirrors by the g-parameter forms (route O)."""
    length, lam = a[0], a[3]
    g1, g2 = _gs(a)
    k = lam * length / mp.pi
    if g1 == g2 == 0:
        return {"mirror_1": mp.sqrt(k), "mirror_2": mp.sqrt(k)}
    q = 1 - g1 * g2
    return {"mirror_1": mp.sqrt(k * mp.sqrt(g2 / (g1 * q))),
            "mirror_2": mp.sqrt(k * mp.sqrt(g1 / (g2 * q)))}


def spots_s(a: list[mp.mpf]) -> Fields:
    """Return the spot radii from the self-consistent q at mirror 1 and q + L at mirror 2 (S)."""
    length, lam = a[0], a[3]
    q, _ = _cavity_q(a)
    w = [mp.sqrt(lam * abs(x) ** 2 / (mp.pi * x.imag)) for x in (q, q + length)]
    return {"mirror_1": w[0], "mirror_2": w[1]}


def gouy_pass_o(a: list[mp.mpf]) -> mp.mpf:
    """Return acos(sign(g1) sqrt(g1 g2)) (route O)."""
    g1, g2 = _gs(a)
    s = mp.sqrt(g1 * g2)
    return mp.acos(s if g1 > 0 else -s)


def gouy_pass_s(a: list[mp.mpf]) -> mp.mpf:
    """Return half the round-trip phase from (A + D) / 2 = cos(2 theta) (route S)."""
    g1, _ = _gs(a)
    _, rt = _cavity_q(a)
    half = mp.acos((rt[0, 0] + rt[1, 1]) / 2) / 2
    return half if g1 > 0 else mp.pi - half


# ---- lens ----------------------------------------------------------------------------------------


def _powers(a: list[mp.mpf]) -> tuple[mp.mpf, mp.mpf]:
    c1, c2, _, n, n0 = a
    return (n - n0) * c1, (n0 - n) * c2


def thick_matrix_o(a: list[mp.mpf]) -> Fields:
    """Return the closed form of R2 T(t) R1 (route O)."""
    t, n, n0 = a[2], a[3], a[4]
    p1, p2 = _powers(a)
    return _abcd(1 - t * p1 / n, t * n0 / n, -(p1 + p2 - t * p1 * p2 / n) / n0, 1 - t * p2 / n)


def thick_matrix_s(a: list[mp.mpf]) -> Fields:
    """Return the mpmath product of the two interface matrices and the propagation (S)."""
    c1, c2, t, n, n0 = a
    return _fields(_interface(c2, n, n0) * _space(t) * _interface(c1, n0, n))


def thick_focal_o(a: list[mp.mpf]) -> mp.mpf:
    """Return n0 / P, P = P1 + P2 - t P1 P2 / n (route O)."""
    t, n, n0 = a[2], a[3], a[4]
    p1, p2 = _powers(a)
    return _div(n0, p1 + p2 - t * p1 * p2 / n)


def thick_focal_s(a: list[mp.mpf]) -> mp.mpf:
    """Return -1 / C of the product matrix (route S)."""
    return _div(mp.mpf(-1), thick_matrix_s(a)["c"])


def image_o(a: list[mp.mpf]) -> Fields:
    """Return s' = s f / (s - f) and m = f / (f - s) (route O)."""
    f, s = a
    return {"distance": _div(s * f, s - f), "magnification": _div(f, f - s)}


def image_s(a: list[mp.mpf]) -> Fields:
    """Return Newton's form s' = f + f^2 / (s - f) and m = A of the imaging matrix (S)."""
    f, s = a
    with mp.workdps(150):
        sp = f + _div(f * f, s - f)
        m = _space(sp) * mp.matrix([[1, 0], [-1 / f, 1]]) * _space(s)
        return {"distance": sp, "magnification": m[0, 0]}


def cardinal_o(a: list[mp.mpf]) -> Fields:
    """Return the cardinal points of a system matrix by the closed forms (route O)."""
    ma, _, mc, md, n1, n2 = a
    if mc == 0:
        msg = "the system is afocal"
        raise no_value(msg)
    r = n1 / n2
    return {"power": -n2 * mc, "front_focal_point": md / mc, "back_focal_point": -ma / mc,
            "front_principal_point": (md - r) / mc, "back_principal_point": (1 - ma) / mc,
            "front_nodal_point": (md - 1) / mc, "back_nodal_point": (r - ma) / mc}


def cardinal_s(a: list[mp.mpf]) -> Fields:
    """Return the cardinal points from traced rays and the focal lengths (route S).

    A ray parallel to the axis leaves at (A, C) and crosses the axis at F'; a ray from F leaves
    parallel; the principal points are a focal length from the focal points (f = n1 / P,
    f' = n2 / P) and the nodal points the other focal length from them.
    """
    ma, _, mc, md, n1, n2 = a
    if mc == 0:
        msg = "the system is afocal"
        raise no_value(msg)
    power = -(n2 * mc)
    yb, ub = ma, mc
    back_f = -yb / ub
    front_f = -mp.lu_solve(mp.matrix([[mc]]), mp.matrix([-md]))[0]
    f, fp = n1 / power, n2 / power
    return {"power": power, "front_focal_point": front_f, "back_focal_point": back_f,
            "front_principal_point": front_f + f, "back_principal_point": back_f - fp,
            "front_nodal_point": front_f + fp, "back_nodal_point": back_f - f}


# ---- seidel --------------------------------------------------------------------------------------


def seidel_o(a: list[mp.mpf]) -> Fields:
    """Return the Seidel surface coefficients S_I..S_V by the closed forms (route O).

    A = n (h c + u), Abar = n (hbar c + ubar), u' = (n u - h c (n' - n)) / n',
    d(u/n) = u'/n' - u/n, H = n (ubar h - u hbar); S_I = -A^2 h d(u/n), S_II = -A Abar h d(u/n),
    S_III = -Abar^2 h d(u/n), S_IV = -H^2 c d(1/n),
    S_V = -Abar^3 h d(1/n^2) + Abar hbar c (2 h Abar - hbar A) d(1/n).
    """
    c, n, n2, h, u, hb, ub = a
    big_a, big_ab = n * (h * c + u), n * (hb * c + ub)
    up = (n * u - h * c * (n2 - n)) / n2
    du = up / n2 - u / n
    dn, dn2 = 1 / n2 - 1 / n, 1 / n2**2 - 1 / n**2
    lag = n * (ub * h - u * hb)
    return {"spherical": -big_a**2 * h * du, "coma": -big_a * big_ab * h * du,
            "astigmatism": -big_ab**2 * h * du, "petzval": -lag**2 * c * dn,
            "distortion": -big_ab**3 * h * dn2 + big_ab * hb * c * (2 * h * big_ab - hb * big_a)
            * dn}


def _exact_ta(surface: list[mp.mpf], eps: mp.mpf) -> mp.mpf:
    """Return the transverse aberration of a real ray at aperture eps in the paraxial image plane.

    The surface vertex is at z = 0; the axial object point lies where the paraxial marginal ray
    (h, u) crosses the axis (a ray parallel to the axis at height eps h when u = 0);
    surface = [c, n, n', h, u].
    """
    c, n, n2, h, u = surface
    up = (n * u - h * c * (n2 - n)) / n2
    zi = -h / up
    if u != 0:
        pz, py, dz, dy = -h / u, mp.mpf(0), mp.mpf(1), eps * u
    else:
        pz, py, dz, dy = mp.mpf(-1), eps * h, mp.mpf(1), mp.mpf(0)
    norm = mp.sqrt(dz * dz + dy * dy)
    dz, dy = dz / norm, dy / norm
    if c == 0:
        t = -pz / dz
    else:
        qa = c
        qb = 2 * c * (pz * dz + py * dy) - 2 * dz
        qc = c * (pz * pz + py * py) - 2 * pz
        disc = mp.sqrt(qb * qb - 4 * qa * qc)
        t = min([(-qb - disc) / (2 * qa), (-qb + disc) / (2 * qa)], key=lambda r: abs(pz + r * dz))
    sz, sy = pz + t * dz, py + t * dy
    nz, ny = 1 - c * sz, -c * sy
    nn = mp.sqrt(nz * nz + ny * ny)
    nz, ny = nz / nn, ny / nn
    cosi = dz * nz + dy * ny
    mu = n / n2
    cost = mp.sqrt(1 - mu * mu * (1 - cosi * cosi))
    ez, ey = mu * dz + (cost - mu * cosi) * nz, mu * dy + (cost - mu * cosi) * ny
    return sy + (zi - sz) / ez * ey


def seidel_s(a: list[mp.mpf]) -> Fields:
    """Return S_I from an exact ray trace, the others by the stop-shift relations (route S).

    S_I = 2 n' u' TA / eps^3 at the aperture eps = 1e-20 (the cubic term of the transverse
    aberration of a real ray, at 150 digits). With E = Abar / A (the chief ray as the stop-shifted
    ray through the centre of curvature): S_II = E S_I, S_III = E^2 S_I, S_IV = -H^2 c d(1/n)
    with H = h Abar - hbar A, and S_V = E (S_III + S_IV). A row with A = 0, h = 0 or u' = 0 uses
    the direct forms with u' from the refraction invariant A = n' (h c + u').
    """
    c, n, n2, h, u, hb, ub = a
    big_a, big_ab = n * (h * c + u), n * (hb * c + ub)
    dn = (n - n2) / (n * n2)
    lag = big_ab * h - big_a * hb
    s4 = -lag * lag * c * dn
    up = big_a / n2 - h * c
    if big_a == 0 or up == 0 or h == 0:
        du = up / n2 - u / n
        s3 = -big_ab * big_ab * h * du
        return {"spherical": -big_a * big_a * h * du, "coma": -big_a * big_ab * h * du,
                "astigmatism": s3, "petzval": s4,
                "distortion": -big_ab**3 * h * (n**2 - n2**2) / (n * n2) ** 2
                + big_ab * hb * c * (2 * h * big_ab - hb * big_a) * dn}
    with mp.workdps(150):
        eps = mp.mpf(10) ** -20
        s1 = 2 * n2 * up * _exact_ta([c, n, n2, h, u], eps) / eps**3
    e = big_ab / big_a
    s3 = e * e * s1
    return {"spherical": s1, "coma": e * s1, "astigmatism": s3, "petzval": s4,
            "distortion": e * (s3 + s4)}


# ---- route X: numpy float64 of the textbook forms ----------------------------------------------

XFields = dict[str, float]


def _x(fn: Callable[[list[float]], float | XFields]) -> Callable[[str, list[float]], float]:
    def run(variant: str, a: list[float]) -> float:
        v = fn([np.float64(x) for x in a])
        return float(v[variant]) if isinstance(v, dict) else float(v)

    return run


def _x_mat(m: np.ndarray) -> XFields:
    return {"a": m[0, 0], "b": m[0, 1], "c": m[1, 0], "d": m[1, 1]}


def _x_np(a: list[float]) -> np.ndarray:
    return np.array(a).reshape(2, 2)


def _x_system(a: list[float]) -> XFields:
    m = np.eye(2)
    for i in range(0, len(a), 4):
        m = _x_np(a[i:i + 4]) @ m
    return _x_mat(m)


def _x_waist_from_beam(a: list[float]) -> XFields:
    w, kappa, lam, n = a
    q = 1 / complex(kappa, -lam / (math.pi * n * w * w))
    return {"radius": math.sqrt(lam * q.imag / (math.pi * n)), "position": -q.real}


def _x_transform(a: list[float]) -> XFields:
    q = complex(a[4], a[5])
    r = (a[0] * q + a[1]) / (a[2] * q + a[3])
    return {"re": r.real, "im": r.imag}


def _x_waist_after(a: list[float]) -> XFields:
    w0, pos, lam, n1, n2 = a[4:9]
    q1 = complex(-pos, math.pi * n1 * w0 * w0 / lam)
    q = (a[0] * q1 + a[1]) / (a[2] * q1 + a[3])
    return {"radius": math.sqrt(lam * q.imag / (math.pi * n2)), "position": -q.real}


def _x_cavity(a: list[float]) -> XFields:
    length, c1, c2, lam = a
    g1, g2 = 1 - length * c1, 1 - length * c2
    p = g1 * g2
    den = g1 + g2 - 2 * p
    w0 = (lam * length / math.pi) ** 0.5 * (p * (1 - p) / den**2) ** 0.25
    k = lam * length / math.pi
    return {"radius": w0, "position": length * g2 * (1 - g1) / den,
            "mirror_1": math.sqrt(k * math.sqrt(g2 / (g1 * (1 - p)))),
            "mirror_2": math.sqrt(k * math.sqrt(g1 / (g2 * (1 - p))))}


def _x_gouy_pass(a: list[float]) -> float:
    g1, g2 = 1 - a[0] * a[1], 1 - a[0] * a[2]
    return math.acos(math.copysign(math.sqrt(g1 * g2), g1))


def _x_thick(a: list[float]) -> XFields:
    c1, c2, t, n, n0 = a
    r1 = np.array([[1, 0], [(n0 - n) * c1 / n, n0 / n]])
    r2 = np.array([[1, 0], [(n - n0) * c2 / n0, n / n0]])
    m = r2 @ np.array([[1, t], [0, 1]]) @ r1
    out = _x_mat(m)
    out["f"] = -1 / m[1, 0]
    return out


def _x_image(a: list[float]) -> XFields:
    f, s = a
    return {"distance": s * f / (s - f), "magnification": f / (f - s)}


def _x_cardinal(a: list[float]) -> XFields:
    ma, _, mc, md, n1, n2 = a
    r = n1 / n2
    return {"power": -n2 * mc, "front_focal_point": md / mc, "back_focal_point": -ma / mc,
            "front_principal_point": (md - r) / mc, "back_principal_point": (1 - ma) / mc,
            "front_nodal_point": (md - 1) / mc, "back_nodal_point": (r - ma) / mc}


def _x_seidel(a: list[float]) -> XFields:
    c, n, n2, h, u, hb, ub = a
    big_a, big_ab = n * (h * c + u), n * (hb * c + ub)
    up = (n * u - h * c * (n2 - n)) / n2
    du = up / n2 - u / n
    lag = n * (ub * h - u * hb)
    s3 = -big_ab * big_ab * h * du
    s4 = -lag * lag * c * (1 / n2 - 1 / n)
    return {"spherical": -big_a * big_a * h * du, "coma": -big_a * big_ab * h * du,
            "astigmatism": s3, "petzval": s4, "distortion": big_ab / big_a * (s3 + s4)}


ROUTE_X: dict[str, Callable[[str, list[float]], float]] = {
    "compose": _x(lambda a: _x_mat(_x_np(a[0:4]) @ _x_np(a[4:8]))),
    "system_matrix": _x(_x_system),
    "trace_ray": _x(lambda a: {"height": a[0] * a[4] + a[1] * a[5],
                               "slope": a[2] * a[4] + a[3] * a[5]}),
    "determinant": _x(lambda a: np.linalg.det(_x_np(a))),
    "rayleigh_range": _x(lambda a: math.pi * a[2] * a[0] ** 2 / a[1]),
    "beam_radius": _x(lambda a: a[0] * math.sqrt(1 + (a[2] / a[1]) ** 2)),
    "wavefront_curvature": _x(lambda a: a[1] / (a[1] * a[1] + a[0] * a[0])),
    "gouy_phase": _x(lambda a: math.atan(a[1] / a[0])),
    "divergence_half_angle": _x(lambda a: a[1] / (math.pi * a[2] * a[0])),
    "waist_from_beam": _x(_x_waist_from_beam),
    "transform_q": _x(_x_transform),
    "waist_after_system": _x(_x_waist_after),
    "g_parameter": _x(lambda a: 1 - a[0] * a[1]),
    "cavity_waist": _x(_x_cavity),
    "mirror_spot_radii": _x(_x_cavity),
    "gouy_phase_one_pass": _x(_x_gouy_pass),
    "thick_lens_matrix": _x(_x_thick),
    "thick_lens_focal_length": _x(lambda a: _x_thick(a)["f"]),
    "thin_lens_image": _x(_x_image),
    "cardinal_points": _x(_x_cardinal),
    "surface_seidel": _x(_x_seidel),
}


def x_value(fname: str, variant: str, args: list[float]) -> float | None:
    """Return the route X value of one row, or None where route X has no value."""
    fn = ROUTE_X.get(fname)
    if fn is None:
        return None
    with np.errstate(all="ignore"):
        return fn(variant, args)
