"""Generate Gaussian coupling/matching data, independently of Rust."""
import argparse
import importlib.util
import math
import pathlib
import platform

import numpy as np

# Reuse the shared oracle through a path import for isolated (-I) execution.
spec = importlib.util.spec_from_file_location(
    "formulas", pathlib.Path(__file__).with_name("formulas.py"))
if spec is None or spec.loader is None:
    message = "cannot load shared oracle formulas"
    raise SystemExit(message)
F = importlib.util.module_from_spec(spec)
spec.loader.exec_module(F)
mp = F.mp


def oracle(a: list) -> list:
    """Route O: closed forms at 60 digits."""
    if len(a) == 4:
        r, i, s, j = a
        return [4*i*j/((r-s)**2+(i+j)**2)]*2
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
        cross, norm_q, norm_p = (
            mp.quad(lambda t, z=z, v=v: mp.exp(-1j*(length*t)**2/(2*z)) / z
                    * mp.conj(mp.exp(-1j*(length*t)**2/(2*v)) / v)*t,
                    [0, 1, mp.inf]) for z, v in ((q, p), (q, q), (p, p)))
        return [mp.re(abs(cross)**2/(norm_q*norm_p))]*2
    w, _, f, lam, n = a
    q = F.transform_q_s([1, 0, -1/f, 1, o[0], mp.pi*n*w*w/lam])
    return [mp.sqrt(lam*q["im"]/(mp.pi*n)), q["re"]+o[1]]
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
    # Numpy mirror measures k without executing the crate.
    if len(a) == 4:
        r, i, s, j = map(dtype, a)
        scale = max(abs(r-s), i, j)
        x, b, c = (r-s)/scale, i/scale, j/scale
        norm = np.hypot(x, b+c)
        mirrored = [(dtype(2)*b/norm)*(dtype(2)*c/norm)]*2
    else:
        w, v, f, lam, n = map(dtype, a)
        f0 = ((dtype(np.pi)*n)*w)*(v/lam)
        x = np.sqrt(f-f0)*np.sqrt(f)*np.sqrt(dtype(1)+f0/f)
        mirrored = [f+(w/v)*x, f+(v/w)*x]
    units = max(abs(mp.mpf(float(y))-v)/(mp.mpf(float(np.finfo(dtype).eps))*s)
                for y, v, s in zip(mirrored, o, scales, strict=True))
    k = 2**max(4, math.ceil(math.log2(max(1, float(4*units)))))
    encoded = [";".join(mp.nstr(v, 60) for v in values)
               for values in (o, scales, independent(a, o))]
    return "\t".join([*prefix, encoded[0], encoded[1], str(k), encoded[2]])
def generate(date: str) -> None:
    """Twenty rows per function/type: equal, near, far, ratios, thresholds, errors."""
    overlap = [(r, i, s, j) for r, i, s, j in
               ((0,1,0,1), (1,1,1,1), (0,1,1e-6,1), (0,1,10,1), (0,1,0,10),
                (0,10,0,1), (-2,1,2,2), (2,3,-1,2), (1e20,1e20,0,1e20),
                (0,1e-20,0,1e-20), (0,1,0,.1), (0,.1,0,1), (1,2,1,3), (0,1,3,4))]
    overlap += [(0,0,0,1), (math.nan,1,0,1), (0,1,math.inf,1), (0,1,0,-1),
                (0,math.inf,0,1), (0,1,0,math.nan)]
    matching = [(1e-3, 1e-3*r, float(mp.pi*mp.mpf("1e-3")**2*r/mp.mpf("1e-6")*f), 1e-6, 1)
                for r, f in ((.1,1.0001), (.1,2), (.1,100), (1,1.0001), (1,2), (1,100),
                             (10,1.0001), (10,2), (10,100),
                             (.5,1.1), (2,5), (.2,10), (5,20), (1,1.01))]
    matching += [(0,1,1,1,1), (1,-1,1,1,1), (1,1,math.inf,1,1),
                 (1,1,1,0,1), (1,1,1,1,math.nan), (1,1,1,1,1)]
    for dtype, suffix in ((np.float64,""), (np.float32,"_f32")):
        header = [(f"# gen_mode_matching.py 1.0; Python {platform.python_version()}; "
                  f"mpmath {mp.__version__}; numpy {np.__version__}; {date}; 60 digits"),
                  ("# |y-o| <= k eps scale; scale=|o|+sum|a do/da|; k>=16; "
                  "power of two >=4x numpy mirror error; X quadrature / q-law radius,position"),
                  ]
        rows = [row(name, j, a, dtype) for name, cases in
                (("mode_overlap",overlap), ("mode_matching_distances",matching))
                for j, a in enumerate(cases)]
        path = pathlib.Path(__file__).resolve().parents[2]/"tests/data"/f"mode_matching{suffix}.tsv"
        path.write_text("\n".join(header+rows)+"\n", encoding="utf-8")
if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--date", required=True)
    with mp.workdps(60), np.errstate(all="ignore"):
        generate(parser.parse_args().date)
