"""Generate Gaussian coupling/matching data, independently of Rust."""
import argparse
import math
import pathlib
import platform

import mpmath as mp
import numpy as np


def oracle(a: list) -> list:
    """Route O: closed forms at 60 digits."""
    if len(a) == 4:
        r, i, s, j = a
        value = 4*i*j/((r-s)**2+(i+j)**2)
        return [value, value]
    w, v, f, lam, n = a
    f0 = mp.pi*n*w*v/lam
    x = mp.sqrt((f-f0)*(f+f0))
    return [f+w/v*x, f+v/w*x]


def independent(a: list, o: list) -> list:
    """X: normalized radial field quadrature, or complex q propagation."""
    if len(a) == 4:
        r, i, s, j = a
        q, p = mp.mpc(r, i), mp.mpc(s, j)
        length = mp.sqrt(1/(mp.re(1j/q)+mp.re(1j/p)))
        def u(t: mp.mpf, z: mp.mpc) -> mp.mpc:
            return mp.exp(-1j*(length*t)**2/(2*z))/z
        def integral(z: mp.mpc, v: mp.mpc) -> mp.mpc:
            return mp.quad(lambda t: u(t,z)*mp.conj(u(t,v))*t, [0,1,mp.inf])
        return [mp.re(abs(integral(q,p))**2/(integral(q,q)*integral(p,p)))]*2
    w, _, f, lam, n = a
    q = mp.mpc(o[0], mp.pi*n*w*w/lam)
    q = 1/(1/q-1/f)+o[1]
    return [mp.sqrt(lam*q.imag/(mp.pi*n)), q.real]


def mirror(a: list, dtype: type) -> list:
    """Numpy mirror measures k without executing the crate."""
    if len(a) == 4:
        r, i, s, j = map(dtype, a)
        scale = max(abs(r-s), i, j)
        x, b, c = (r-s)/scale, i/scale, j/scale
        norm = np.hypot(x, b+c)
        return [(dtype(2)*b/norm)*(dtype(2)*c/norm)]*2
    w, v, f, lam, n = map(dtype, a)
    f0 = ((dtype(np.pi)*n)*w)*(v/lam)
    x = np.sqrt(f-f0)*np.sqrt(f)*np.sqrt(dtype(1)+f0/f)
    return [f+(w/v)*x, f+(v/w)*x]


def row(function: str, number: int, inputs: tuple, dtype: type) -> str:
    """Round arguments to target type; use C8 derivative scales and measured k."""
    a = [mp.mpf(float(dtype(v))) for v in inputs]
    names = ["q1", "q1", "q2", "q2"] if len(a) == 4 else [
        "waist_in", "waist_out", "focal_length", "wavelength", "index"]
    error = next((name for j, (name, v) in enumerate(zip(names, a, strict=True))
                  if not mp.isfinite(v) or (v <= 0 and (len(a) == 5 or j % 2))), "-")
    if error == "-" and len(a) == 5 and a[2] < mp.pi*a[4]*a[0]*a[1]/a[3]:
        error = "NoValue"
    prefix = [function, str(number), ";".join(repr(float(v)) for v in a), error]
    if error != "-":
        return "\t".join(prefix+["-"]*4)
    o = oracle(a)
    scales = [abs(v)+sum(abs(a[j]*mp.diff(lambda t, j=j, c=c: oracle(
        [t if k == j else z for k, z in enumerate(a)])[c], a[j])) for j in range(len(a)))
        for c, v in enumerate(o)]
    units = max(abs(mp.mpf(float(y))-v)/(mp.mpf(float(np.finfo(dtype).eps))*s)
                for y, v, s in zip(mirror(a, dtype), o, scales, strict=True))
    k = 2**max(4, math.ceil(math.log2(max(1, float(4*units)))))
    def encode(values: list) -> str:
        return ";".join(mp.nstr(v, 60) for v in values)
    return "\t".join([*prefix, encode(o), encode(scales), str(k), encode(independent(a, o))])


def generate(date: str) -> None:
    """Twenty rows per function/type: equal, near, far, ratios, thresholds, errors."""
    overlap = [(r, i, s, j) for r, i, s, j in
               [(0,1,0,1), (1,1,1,1), (0,1,1e-6,1), (0,1,10,1), (0,1,0,10),
                (0,10,0,1), (-2,1,2,2), (2,3,-1,2), (1e20,1e20,0,1e20),
                (0,1e-20,0,1e-20), (0,1,0,.1), (0,.1,0,1), (1,2,1,3), (0,1,3,4)]]
    overlap += [(0,0,0,1), (math.nan,1,0,1), (0,1,math.inf,1), (0,1,0,-1),
                (0,math.inf,0,1), (0,1,0,math.nan)]
    matching = [(1e-3, 1e-3*r, float(mp.pi*mp.mpf("1e-3")**2*r/mp.mpf("1e-6")*f), 1e-6, 1)
                for r, f in [(.1,1.0001), (.1,2), (.1,100), (1,1.0001), (1,2), (1,100),
                             (10,1.0001), (10,2), (10,100),
                             (.5,1.1), (2,5), (.2,10), (5,20), (1,1.01)]]
    matching += [(0,1,1,1,1), (1,-1,1,1,1), (1,1,math.inf,1,1),
                 (1,1,1,0,1), (1,1,1,1,math.nan), (1,1,1,1,1)]
    for dtype, suffix in [(np.float64,""), (np.float32,"_f32")]:
        header = [f"# gen_mode_matching.py 1.0; Python {platform.python_version()}; "
                  f"mpmath {mp.__version__}; numpy {np.__version__}; {date}; 60 digits",
                  "# |y-o| <= k eps scale; scale=|o|+sum|a do/da|; k>=16; "
                  "power of two >=4x numpy mirror error; X quadrature / q-law radius,position",
                  "# function\tvariant\targs\terror\to\tscale\tk\tx"]
        rows = [row(name, j, a, dtype) for name, cases in
                [("mode_overlap",overlap), ("mode_matching_distances",matching)]
                for j, a in enumerate(cases)]
        path = pathlib.Path(__file__).resolve().parents[2]/"tests/data"/f"mode_matching{suffix}.tsv"
        path.write_text("\n".join(header+rows)+"\n", encoding="utf-8")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    with mp.workdps(60), np.errstate(all="ignore"):
        generate(parser.parse_args().date)
