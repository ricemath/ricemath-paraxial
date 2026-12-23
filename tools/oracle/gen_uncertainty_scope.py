"""Generate the uncertainty scope page from reviewed source limits and 50-digit seams.

Run: python3 -I tools/oracle/gen_uncertainty_scope.py
Only repository source and mpmath are used; no external text or numerical library code is read.
"""

import pathlib
import re
import runpy
from collections.abc import Callable

import mpmath as mp

ROOT = pathlib.Path(__file__).resolve().parents[2]

# Limits and branches read directly from the current src modules. F = finite real input.
ROWS = {
    "matrix": {
        "propagation": ("distance F", "none"),
        "thin_lens": ("focal_length F, nonzero", "f=0 excluded pole"),
        "curved_mirror": ("curvature F", "none"),
        "curved_interface": ("curvature F; both indices >0", "none"),
        "compose": ("all entries of both matrices F", "none"),
        "grin_medium": ("length F; gradient >=0", "G: gradient=0; abs(gradient*length)=1e-4"),
        "matrix_power": (
            "matrix entries F; n u32",
            "integer n is exact; polynomial for each n, no real-input seam",
        ),
        "system_matrix": ("Out: slice input", "array reduction"),
        "trace_ray": ("matrix entries and ray height/slope F", "none"),
        "real_refract": (
            "curvature F; indices >0; ray F; b>0, disc>=0, cos_i>0, k>=0, dz>0",
            "R: grazing disc=0; TIR k=0; forward-incidence and dz=0 edges",
        ),
        "real_transfer": ("distance and ray F", "none"),
        "determinant": ("matrix entries F", "none"),
    },
    "gaussian": {
        "rayleigh_range": ("waist_radius,wavelength,index >0", "none"),
        "beam_radius": ("waist_radius,rayleigh_range >0; z F", "none; z=0 is smooth"),
        "wavefront_curvature": ("rayleigh_range >0; z F", "none; z=0 is smooth"),
        "gouy_phase": ("rayleigh_range >0; z F", "none; atan2 stays in its right half-plane"),
        "divergence_half_angle": ("waist_radius,wavelength,index >0", "none"),
        "waist_from_beam": (
            "beam_radius,wavelength,index >0; curvature F",
            "none; curvature=0 is smooth",
        ),
        "rayleigh_range_m2": (
            "waist_radius,wavelength,index >0; m2>=1",
            "m2=1 is a domain edge; no formula switch",
        ),
        "divergence_half_angle_m2": (
            "waist_radius,wavelength,index >0; m2>=1",
            "m2=1 is a domain edge; no formula switch",
        ),
        "gouy_phase_hermite_gauss": (
            "rayleigh_range >0; z F; m,n u32 exact",
            "none for fixed integer orders",
        ),
        "gouy_phase_laguerre_gauss": (
            "rayleigh_range >0; z F; p u32,l i32 exact",
            "abs(l) is an integer operation, no real seam",
        ),
    },
    "beam": {
        "transform_q": (
            "matrix F; q.re F,q.im>0; Cq+D nonzero",
            "S: abs(dr)=abs(di); dr=di=0 excluded pole",
        ),
        "waist_after_system": (
            (
                "matrix F; waist.radius,wavelength,index_in,index_out >0; "
                "waist.position F; output q.im>0"
            ),
            "S after forming q; zero output q.im is an excluded edge",
        ),
        "mode_overlap": (
            "both complex parts F; both imaginary parts >0",
            (
                "O: finite difference vs half-scaled subtraction; "
                "max(abs(delta),im1,im2); upper clamp at 1"
            ),
        ),
        "mode_matching_distances": (
            "waists,focal_length,wavelength,index >0; f>=f0=pi*n*w1*w2/lambda",
            "M: f=f0 one-sided square-root edge",
        ),
    },
    "cavity": {
        "g_parameter": ("length>0; curvature F", "none"),
        "cavity_waist": (
            "length,wavelength>0; curvatures F; p=g1*g2>0 and q=1-p>0, or g1=g2=0",
            "C: confocal; p=0 and q=0 otherwise excluded",
        ),
        "mirror_spot_radii": (
            "length,wavelength>0; curvatures F; p>0,q>0 or g1=g2=0",
            "C: confocal; p=0 and q=0 otherwise excluded",
        ),
        "gouy_phase_one_pass": (
            "length>0; curvatures F; p>0,q>0 or g1=g2=0",
            "C: sign(g1) and confocal; p=0,q=0 otherwise excluded",
        ),
        "round_trip_stability": (
            "matrix F; abs(t=(a+d)/2)<1; b nonzero",
            "t=+/-1,b=0 excluded domain edges",
        ),
        "round_trip_q": (
            "matrix F; abs(t)<1; b nonzero; representable positive output im",
            "Q: abs(b); b=0 excluded",
        ),
        "round_trip_gouy": ("matrix F; abs(t)<1; b nonzero", "Q: b sign; b=0 excluded"),
    },
    "lens": {
        "thick_lens_matrix": (
            "curvatures F; thickness>=0; both indices>0",
            "none; zero thickness allowed",
        ),
        "thick_lens_focal_length": (
            "curvatures F; thickness>=0; indices>0; power P nonzero",
            "P=0 excluded pole",
        ),
        "thin_lens_image": (
            "f F nonzero; object distance s F; s!=f",
            "L: abs(s)=abs(f), s=f excluded pole",
        ),
        "abbe_number": ("indices>0; index_f!=index_c", "equal F/C excluded pole"),
        "partial_dispersion": ("all indices>0; index_f!=index_c", "equal F/C excluded pole"),
        "axial_colour": ("focal_length,abbe F nonzero", "zero Abbe excluded pole"),
        "achromat_powers": (
            "power,abbe_1,abbe_2 F nonzero; Abbe numbers differ",
            "equal Abbe excluded pole",
        ),
        "secondary_spectrum": (
            "focal_length,Abbe numbers F nonzero; partials F; Abbe numbers differ",
            "equal Abbe excluded pole",
        ),
    },
    "cardinal": {
        "cardinal_points": ("matrix F; indices>0; matrix.c nonzero", "c=0 excluded afocal pole"),
        "system_image": ("matrix and object distance F; c*s+d nonzero", "c*s+d=0 excluded pole"),
        "matrix_from_cardinal": (
            "power,principal points F; indices>0; power nonzero",
            "power=0 excluded; algebraically removable but API rejects it",
        ),
    },
    "seidel": {
        "surface_seidel": (
            "curvature F; indices>0; marginal and chief rays F",
            "none; zero incidence invariant A is not divided by",
        ),
        "system_seidel": ("Out: slice inputs", "surface-array reduction"),
        "stop_shift_seidel": ("all five sums and e F", "none; polynomial"),
        "thin_lens_seidel": (
            "power F nonzero; lens_index>1; shape,position,height,lagrange F",
            "n=1 excluded pole; no interior seam",
        ),
        "best_form_shape": ("lens_index>1; position F", "none; n=1 excluded domain edge"),
    },
    "batch": {
        "rayleigh_range_batch": ("Out: batch and slice inputs", "per-lane scalar API"),
        "divergence_half_angle_batch": ("Out: batch and slice inputs", "per-lane scalar API"),
        "batch_kernel": ("Out: dispatch helper returning a string", "SIMD selection helper"),
    },
}


def seam_row(
    name: str, left: Callable, right: Callable, at: object, sigma: str
) -> str:
    """Evaluate branch values and analytic derivatives at a seam, at 50 digits."""
    x = mp.mpf(at)
    step = right(x) - left(x)
    dl, dr = mp.diff(left, x), mp.diff(right, x)
    result = "corner" if abs(step) <= mp.mpf(sigma) / 100 else "jump"
    numbers = [str(mp.nstr(v, 22)) for v in (step, dl, dr)]
    return f"| {name} | {' | '.join(numbers)} | {sigma} | {result} |"


def seams() -> str:
    """Calculate all distinct interior branch and clamp seams, plus illustrative edges."""
    h = mp.mpf("1e-4")
    k = mp.sqrt(mp.mpf("1e-6") / (2 * mp.pi))
    spot = mp.sqrt(mp.mpf("1e-6") / mp.pi)
    rows = [
        seam_row(
            "G: B at x=+1e-4, length=1, vary gradient",
            lambda x: 1 - x * x / 6,
            lambda x: mp.sin(x) / x,
            h,
            "1e-6",
        ),
        seam_row(
            "G: B at x=-1e-4, gradient=1, vary length",
            mp.sin,
            lambda x: x * (1 - x * x / 6),
            -h,
            "1e-6",
        ),
        seam_row(
            "G: gradient=0, length=1, B (smooth extension)",
            mp.sinc,
            lambda x: 1 - x * x / 6,
            0,
            "1e-6",
        ),
        seam_row(
            "S: q=(i), A=1,B=0,C=1, vary D at D=1; re",
            lambda d: 1 / (1 + d * d),
            lambda d: (1 / d) / (d + 1 / d),
            1,
            "1e-6",
        ),
        seam_row("S: same, im", lambda d: d / (1 + d * d), lambda d: 1 / (d + 1 / d), 1, "1e-6"),
        seam_row(
            "L: f=1, vary s at s=-1; distance",
            lambda s: 1 / (1 - 1 / s),
            lambda s: s / (s - 1),
            -1,
            "1e-6",
        ),
        seam_row(
            "L: same, magnification", lambda s: 1 / (1 - s), lambda s: 1 / (1 - s), -1, "1e-6"
        ),
        seam_row(
            "O: delta=0,im1=im2=1; clamp at 1",
            lambda d: 4 / (d * d + 4),
            lambda d: 4 / (d * d + 4),
            0,
            "1e-6",
        ),
        seam_row(
            "O: delta=1,im2=1; vary im1 at 1 (max scale switch)",
            lambda a: 4 * a / (1 + (a + 1) ** 2),
            lambda a: (
                (2 / ((1 / a) ** 2 + (1 + 1 / a) ** 2) ** mp.mpf(".5"))
                * (2 / a / ((1 / a) ** 2 + (1 + 1 / a) ** 2) ** mp.mpf(".5"))
            ),
            1,
            "1e-6",
        ),
        seam_row(
            "C: L=1,lambda=1e-6,g1=g2=t; waist radius",
            lambda t: k * ((1 + t) / (1 - t)) ** mp.mpf(".25"),
            lambda t: k * ((1 + t) / (1 - t)) ** mp.mpf(".25"),
            0,
            "1e-6",
        ),
        seam_row(
            "C: same; waist position", lambda _t: mp.mpf(".5"), lambda _t: mp.mpf(".5"), 0, "1e-6"
        ),
        seam_row(
            "C: same; both mirror spots",
            lambda t: spot / (1 - t * t) ** mp.mpf(".25"),
            lambda t: spot / (1 - t * t) ** mp.mpf(".25"),
            0,
            "1e-6",
        ),
        seam_row("C: same; Gouy phase", mp.acos, mp.acos, 0, "1e-6"),
    ]
    root = mp.sqrt(mp.mpf(".75"))
    phase = mp.acos(mp.mpf(".5"))
    rows.extend(
        [
            seam_row(
                "Q: formal b=0 limits, q.im; excluded plane",
                lambda b: -b / root,
                lambda b: b / root,
                0,
                "1e-6",
            ),
            seam_row(
                "Q: formal b=0 phase limits; excluded plane",
                lambda _b: 2 * mp.pi - phase,
                lambda _b: phase,
                0,
                "1e-6",
            ),
        ]
    )
    threshold = mp.pi * mp.mpf("1e-3") ** 2 / mp.mpf("1e-6")
    rows.append(
        f"| M: f=f0={mp.nstr(threshold, 22)}, equal waists | undefined (left error) | "
        "undefined | +inf | 1e-6 | domain edge |"
    )
    # A distinct stable approach to the isolated confocal point: g2=4*g1.
    other = mp.sqrt(mp.mpf("1e-6") / mp.pi) * mp.power(4, mp.mpf(".25")) / mp.sqrt(5)
    for label, value, center, sigma in (
        ("waist radius", other, k, "1e-6"),
        ("waist position", mp.mpf(".8"), mp.mpf(".5"), "1e-3"),
        ("mirror 1 spot", spot * mp.power(4, mp.mpf(".25")), spot, "1e-6"),
        ("mirror 2 spot", spot / mp.power(4, mp.mpf(".25")), spot, "1e-6"),
    ):
        step = mp.nstr(value - center, 22)
        rows.append(
            f"| C: g2=4*g1 approach, {label} vs confocal | {step} | "
            f"path dependent | path dependent | {sigma} | jump |"
        )
    return "\n".join(rows)


NOTES = """
F means finite. All floating inputs and record fields must be finite; positive and
nonzero limits add to that rule. Nonfinite arithmetic results are rejected. These
representability edges depend on f32/f64 and intermediate products: uncertainty
must stay inside the valid domain, including intermediates. A domain error is not
a numeric jump and has no opposite-side numeric slope. Integer arguments remain
exact even in mixed real/integer functions. Small records (including matrices,
rays and complex numbers) are in scope. No scalar API takes a callback or owns a
data table. Float operations and constructors are helpers, outside the pilot.

## Technical notes

The table was audited against src/ without changing library code. Each source
link identifies the module that defines the limits and branch predicates.
A seam with no numeric side is marked as a domain edge, rather than assigned a
fabricated slope. Polynomial and rational functions have no interior seams other
than their excluded poles. A caller near a pole needs a domain policy before
uncertainty propagation. No claim is made about a normal distribution there.

### Seam measurements

Generated by `tools/oracle/gen_uncertainty_scope.py` with mpmath at 50 decimal
digits. Values shown to 22 significant digits; all calculations use 50 digits.
Repeat with `python3 -I tools/oracle/gen_uncertainty_scope.py`.
The step is right branch minus left branch at the same input. Slopes are with
respect to the explicitly varied coordinate, not every partial derivative.
The illustrative output standard deviation is in the output's units. The rule
is **corner when abs(step) <= 0.01 * std_dev; jump otherwise**. Under this rule a
smooth branch join is also called a corner, even when both slopes agree.
These standard deviations are examples, not a promise about the caller's data.
Lengths below are metres, curvatures inverse metres, and phases radians.

| Seam and slice | Step | Left slope | Right slope | Typical output std_dev | Result |
| --- | --- | --- | --- | --- | --- |
{seams}

G: only B changes formula at abs(x)=1e-4; a=d=cos(x) and c=-gradient*sin(x)
are unchanged (step 0, equal slopes). At gradient=0 all four entries have smooth
extensions; for length=1, slopes (a,b,c,d) are (0,0,0,0). The tiny nonzero B
step is the truncation error of the quadratic sinc approximation, not an exact
identity. The two threshold rows demonstrate both signs and their different
parameterizations; changing length rescales B and its derivatives accordingly.

S: the two Smith division branches are algebraically the same rational complex
quotient. Thus the step is identically zero and every partial derivative agrees
where Cq+D is nonzero, for all sign combinations of dr and di. The numeric slice
shows both fields. waist_after_system composes this join with smooth operations
where output q.im>0: again zero step and equal chain-rule slopes.

L: at s=-f the branch forms agree with equal slopes for both fields; s=f is a
pole with no value or finite side slopes. The example is f=1.

O: normalization by max cancels algebraically; max ties, abs(delta)=0 and
half-scaling have step 0 and equal slopes of the original overlap relation
4*y1*y2/(delta^2+(y1+y2)^2). The difference-overflow switch occurs at the
floating-point range edge, not a finite mathematical regime change. There is
no 50-digit finite threshold independent of the float type. At identical beams
the exact overlap is already 1 and the gradient is zero: the upper clamp removes
roundoff only. The two rows show the clamp and a max tie. No physical jump occurs.

C: the symmetric confocal slice is continuous, but confocal is not a continuous
multivariate extension of waist radius, position or mirror spots. The second
stable slice g2=4*g1 has different limits, shown as jumps from the assigned
confocal value. A single pair of partial slopes at that point does not exist.
Gouy phase has limit pi/2 from both stable lobes; for g2=k*g1 its slope is
-sqrt(k). Symmetric slope -1 is shown. Stability edges p=0,q=0 elsewhere return
errors; they have no two-sided numeric values. Confocal is therefore a seam
that needs an explicit future uncertainty policy, even though its phase is
continuous on each stable path.

Q: the b=0 plane is excluded, so the b-sign branches have no common valid seam.
For a=d=1/2,c=-3/4, b approaching zero, q.im tends to zero with slopes
-2/sqrt(3) and +2/sqrt(3); q.re=0 has slopes 0,0. The Gouy phase limits are
5*pi/3 and pi/3, a formal right-minus-left step -4*pi/3, with slopes 0,0.
This is a jump for a typical phase std_dev=1e-6 rad, but b=0 itself is invalid.
No determinant-one condition is imposed by the API; this slice follows src/.

M: at f=f0, distances equal f0, with finite value and infinite right slopes;
there is no left value (NoValue). For waists=1e-3, n=1, lambda=1e-6, f0=pi.
R: disc=0 and k=0 are one-sided square-root edges (grazing intersection and
critical refraction). At a nondegenerate edge, derivatives can diverge; the other
side returns NoValue. b=0, cos_i=0 and dz=0 also reject non-forward geometry.
No two-sided slope or corner/jump classification is mathematically available.
The m2=1, thickness=0, n=1 and positivity boundaries in the table likewise have
no admitted opposite side. These limits must be checked before using derivatives.
"""


def generate() -> None:
    """Write the complete website page and calculated seam table."""
    page_tools = runpy.run_path(str(ROOT / "tools/check_pages.py"))
    reference = (ROOT / "docs/pages/functions.md").read_text(encoding="utf-8")
    out = [
        "# Plain calls and uncertainty scope\n",
        page_tools["LANGUAGES"],
        (
            "\nPlain calls keep their existing signatures and result bits. This page describes "
            "which functions can accept uncertain real inputs in a future release.\n"
        ),
        "## Function scope\n",
        NOTES.split("## Technical notes", maxsplit=1)[0],
        "| Function | Decision and input limits | Seams | Source |",
        "| --- | --- | --- | --- |",
    ]
    for module, entries in ROWS.items():
        source = (ROOT / f"src/{module}.rs").read_text(encoding="utf-8")
        actual = set(re.findall(r"^pub fn (\w+)", source, re.MULTILINE))
        if actual != set(entries):
            msg = f"scope inventory differs from src/{module}.rs: {actual ^ set(entries)}"
            raise ValueError(msg)
        for name, (limits, seam) in entries.items():
            decision = limits if limits.startswith("Out: ") else f"In scope; {limits}"
            out.append(
                f"| `{module}::{name}` | {decision} | {seam} | "
                f"[src/{module}.rs](../src/{module}.rs) |"
            )
    for owner, names in {
        "RayMatrix": ["new", "identity"],
        "Ray": ["new"],
        "Complex": ["new"],
        "Waist": ["new"],
        "Float": [
            "from_f64",
            "to_f64",
            "abs",
            "min",
            "max",
            "sqrt",
            "atan2",
            "hypot",
            "is_nan",
            "is_finite",
        ],
    }.items():
        out.extend(
            f"| `{owner}::{name}` | Out: constructor or floating arithmetic helper | "
            "helper | types.rs / float.rs |"
            for name in names
        )
    out.append("\n## Function descriptions\n")
    for block in re.split(r"(?m)^### ", reference)[1:]:
        name = block.splitlines()[0].strip()
        paragraph = re.search(r"\*\*In plain words:\*\* (.*?)(?:\n\s*\n)", block, re.DOTALL)
        if paragraph:
            out.append(f"### {name}\n\n**In plain words:** {paragraph[1]}\n")
    out.extend(
        [
            (
                "## Release notes\n\nPlain API signatures and outputs are pinned "
                "before uncertainty support.\n"
            ),
            "## Technical notes" + NOTES.split("## Technical notes", 1)[1].format(seams=seams()),
            page_tools["FOOTER"],
            "<!-- user-page -->\n",
        ]
    )
    (ROOT / "docs/uncertainty-scope.md").write_text("\n".join(out), encoding="utf-8")


if __name__ == "__main__":
    with mp.workdps(50):
        generate()
