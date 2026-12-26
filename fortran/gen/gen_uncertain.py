"""Write the Fortran forms for numbers with an uncertainty (measured_export lines of the C library).

Reads capi/src/uncertain_f64.rs. Writes fortran/src/ricemath_paraxial_uncertain_forms.f90 and
fortran/test/uncertain_forms_dispatch.f90. The four forms that were written by hand are skipped.
Run from any folder: python3 fortran/gen/gen_uncertain.py
"""
import re
import sys
from collections.abc import Callable
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[2]
HAND = {"rayleigh_range", "beam_radius", "wavefront_curvature", "gouy_phase"}
RECORDS = {  # record type by number of fields and argument name
    4: ("matrix", ["a", "b", "c", "d"]),
    5: ("sums", ["spherical", "coma", "astigmatism", "petzval", "distortion"]),
}
RECORDS2 = {
    "ray": ("ray", ["height", "slope"]), "marginal": ("ray", ["height", "slope"]),
    "chief": ("ray", ["height", "slope"]), "q": ("complex", ["re", "im"]),
    "q1": ("complex", ["re", "im"]), "q2": ("complex", ["re", "im"]),
    "waist": ("waist", ["radius", "position"]),
}
OUT2 = {
    "real_transfer": ["height", "slope"], "real_refract": ["height", "slope"],
    "trace_ray": ["height", "slope"],
    "waist_from_beam": ["radius", "position"], "waist_after_system": ["radius", "position"],
    "cavity_waist": ["radius", "position"], "transform_q": ["re", "im"],
    "round_trip_q": ["re", "im"],
    "system_image": ["distance", "magnification"], "thin_lens_image": ["distance", "magnification"],
    "mirror_spot_radii": ["mirror_1", "mirror_2"],
}
Func = dict[str, Any]
Writer = Callable[[str], None]
PAIRS = {"achromat_powers": ["power_1", "power_2"],
         "mode_matching_distances": ["distance_in", "distance_out"]}
SEIDEL = ["spherical", "coma", "astigmatism", "petzval", "distortion"]
CARD = ["power", "front_focal_point", "back_focal_point", "front_principal_point",
        "back_principal_point", "front_nodal_point", "back_nodal_point"]


def split_top(s: str) -> list[str]:
    """Split a text at the commas that are not inside brackets."""
    out, depth, cur = [], 0, ""
    for ch in s:
        if ch in "<([":
            depth += 1
        if ch in ">)]":
            depth -= 1
        if ch == "," and depth == 0:
            out.append(cur.strip())
            cur = ""
        else:
            cur += ch
    if cur.strip():
        out.append(cur.strip())
    return out


def grp(pattern: str, line: str) -> str:
    """First group of a regex that must match the line."""
    found = re.search(pattern, line)
    if found is None:
        msg = f"no match for {pattern}: {line[:80]}"
        raise ValueError(msg)
    return found.group(1)


def parse_args(text: str) -> list[tuple[str, str, list[str] | None]]:
    """Parse the argument list of a measured_export line into (name, kind, fields)."""
    args = []
    for a in split_top(text):
        an, at = [x.strip() for x in a.split(":")]
        if at == "M1":
            args.append((an, "scalar", None))
        else:
            k = int(grp(r"Rec<(\d+)>", at))
            kind, fields = RECORDS[k] if k in RECORDS else RECORDS2[an]
            args.append((an, kind, fields))
    return args


def parse() -> list[Func]:
    """Read the measured_export lines of the C library."""
    text = (ROOT / "capi/src/uncertain_f64.rs").read_text()
    funcs = []
    for line in text.splitlines():
        if not line.startswith("measured_export!"):
            continue
        name = grp(r"rm_paraxial_(\w+)_u,", line)
        if name in HAND:
            continue
        ints = [a.split(":")[0].strip() for a in split_top(grp(r"ints\((.*?)\), call", line))]
        out_text = grp(r"outs\((.*?)\), adapt", line)
        outs = [(o.split(":")[0].strip(), int(o.split(":")[1])) for o in split_top(out_text)]
        funcs.append({
            "name": name, "args": parse_args(grp(r"args\((.*?)\), ints", line)), "ints": ints,
            "names": re.findall(r'"([^"]*)"', grp(r"names\[(.*?)\], n", line)),
            "n": int(grp(r", n (\d+),", line)), "m": int(grp(r", m (\d+),", line)), "outs": outs,
        })
    return funcs


def field_names(f: Func) -> list[str]:
    """Names of the m output fields, in the order of the C record."""
    if f["name"] == "cardinal_points":
        return CARD
    if f["name"] in OUT2:
        return OUT2[f["name"]]
    if f["m"] == 4:
        return ["a", "b", "c", "d"]
    if f["m"] == 5:
        return SEIDEL
    return PAIRS.get(f["name"], ["value"])


def wrap(head: str, items: list[str], tail: str, indent: str = "    ", width: int = 96) -> str:
    """Wrap a Fortran list over lines with continuation marks."""
    lines, cur = [], head
    for i, it in enumerate(items):
        piece = it + ("," if i < len(items) - 1 else "")
        if len(cur) + len(piece) + 1 > width and cur.strip() != head.strip():
            lines.append(cur.rstrip() + " &")
            cur = indent + "    "
        cur += piece + " "
    return "\n".join([*lines, cur.rstrip() + tail])


def expr_list(f: Func, comp: str) -> list[str]:
    """Fortran expressions of the flat inputs; comp is 'value' or 'std_dev'."""
    out = []
    for an, kind, fields in f["args"]:
        if kind == "scalar":
            out.append(f"{an}%{comp}")
        else:
            out += [f"{an}%{fl}%{comp}" for fl in fields]
    return out


def sig(f: Func) -> tuple[list[str], list[str]]:
    """Return the dummy argument names and the output names of a form."""
    d = [a[0] for a in f["args"]] + f["ints"]
    o = [x[0] for x in f["outs"]]
    return d, o


def emit_cbind(w: Writer, f: Func) -> None:
    """Write the C binding interface of one form."""
    _, o = sig(f)
    cn = f"c_{f['name']}_propagate"
    dargs = ["values", "std_dev", "corr"] + f["ints"] + o + ["out_grad", "detail"]
    w(wrap(f"    function {cn}(", dargs, ") &", indent="        "))
    w(f"        bind(c, name='rm_paraxial_{f['name']}_propagate') result(r)")
    w("      import :: c_double, c_int32_t, c_ptr, c_out")
    w("      real(c_double), intent(in) :: values(*), std_dev(*)")
    w("      type(c_ptr), value :: corr")
    for i in f["ints"]:
        w(f"      integer(c_int32_t), value :: {i}")
    for on, k in f["outs"]:
        w(f"      type(c_out), intent(out) :: {on}" + ("(*)" if k > 1 else ""))
    w("      real(c_double), intent(out) :: out_grad(*)")
    w("      type(c_ptr), value :: detail")
    w("      integer(c_int32_t) :: r")
    w(f"    end function {cn}")


def emit_module_head(w: Writer, funcs: list[Func]) -> None:
    """Write the module header, the use lines and the public names."""
    w("! Generated by fortran/gen/gen_uncertain.py. Do not edit by hand.")
    w(
        "! Forms with an uncertainty of the other procedures: one generic name for the plain "
        "call and"
    )
    w(
        "! the measured call. A record input is a type with measured fields (see below). A "
        "record output"
    )
    w("! is an array of measured_result, one for each field of the C record, in the order below.")
    w("module ricemath_paraxial_uncertain_forms")
    w("  use, intrinsic :: iso_c_binding")
    plain = [f"plain_{f['name']} => {f['name']}" for f in funcs]
    names = ["rm_paraxial_error_detail", *plain]
    w(wrap("  use ricemath_paraxial, only: ", names, "", indent="      "))
    w(
        "  use ricemath_paraxial_uncertain, only: measured, measured_result, c_out, finish, "
        "pack_corr"
    )
    w("  implicit none")
    w("  private")
    w("  public :: measured_matrix, measured_ray, measured_complex, measured_waist, measured_sums")
    w("  public :: " + ", ".join(f["name"] for f in funcs[:1]))
    for f in funcs[1:]:
        w(f"  public :: {f['name']}")
    w("")


def emit_module_types(w: Writer) -> None:
    """Write the record types with measured fields."""
    w("  type :: measured_matrix  ! a, b, c, d of a ray matrix")
    w("    type(measured) :: a, b, c, d")
    w("  end type measured_matrix")
    w("  type :: measured_ray  ! height, slope")
    w("    type(measured) :: height, slope")
    w("  end type measured_ray")
    w("  type :: measured_complex  ! re, im")
    w("    type(measured) :: re, im")
    w("  end type measured_complex")
    w("  type :: measured_waist  ! radius, position")
    w("    type(measured) :: radius, position")
    w("  end type measured_waist")
    w("  type :: measured_sums  ! the five Seidel sums")
    w("    type(measured) :: spherical, coma, astigmatism, petzval, distortion")
    w("  end type measured_sums")


def emit_module_interfaces(w: Writer, funcs: list[Func]) -> None:
    """Write the generic interfaces and the C binding interfaces."""
    w("")
    for f in funcs:
        w(f"  interface {f['name']}")
        w(f"    module procedure plain_{f['name']}, {f['name']}_u")
        w(f"  end interface {f['name']}")
    w("")
    w("  interface")
    for f in funcs:
        emit_cbind(w, f)
    w("  end interface")
    w("")
    w("contains")


def emit_form(w: Writer, f: Func) -> None:
    """Write the subroutine of one measured form."""
    d, o = sig(f)
    n, m = f["n"], f["m"]
    w("")
    dummy = [*d, *o, "status", "detail", "corr"]
    w(wrap(f"  subroutine {f['name']}_u(", dummy, ")", indent="      "))
    for an, kind, _fields in f["args"]:
        w(f"    type({'measured' if kind == 'scalar' else 'measured_' + kind}), intent(in) :: {an}")
    for i in f["ints"]:
        w(f"    integer(c_int32_t), intent(in) :: {i}")
    for on, k in f["outs"]:
        w(f"    type(measured_result), intent(out) :: {on}" + (f"({k})" if k > 1 else ""))
    w("    integer(c_int32_t), intent(out) :: status")
    w("    type(rm_paraxial_error_detail), intent(out), target, optional :: detail")
    w("    real(c_double), intent(in), optional :: corr(:, :)")
    co_decl = [f"co_{on}" + (f"({k})" if k > 1 else "") for on, k in f["outs"]]
    w("    type(c_out) :: " + ", ".join(co_decl))
    w(f"    real(c_double) :: grad({m * n}), xv({n}), xs({n})")
    wd0 = max(len(x) for x in f["names"])
    w(f"    character(len={wd0}) :: nm({n})")
    w(f"    real(c_double), target :: flat({n * n})")
    w("    type(c_ptr) :: dp, cp")
    w("    logical :: bad")
    w("    dp = c_null_ptr")
    w("    if (present(detail)) dp = c_loc(detail)")
    w(f"    call pack_corr(corr, {n}, flat, cp, bad)")
    w("    if (bad) then")
    w("      status = 1")
    w("      return")
    w("    end if")
    w(wrap("    xv = [", expr_list(f, "value"), "]", indent="        "))
    w(wrap("    xs = [", expr_list(f, "std_dev"), "]", indent="        "))
    nm = f["names"]
    wd = max(len(x) for x in nm)
    quoted = ["'" + x + "'" for x in nm]
    w(wrap(f"    nm = [character(len={wd}) :: ", quoted, "]", indent="        "))
    call = ["xv", "xs", "cp"] + f["ints"] + [f"co_{on}" for on, k in f["outs"]] + ["grad", "dp"]
    w(wrap(f"    status = c_{f['name']}_propagate(", call, ")", indent="        "))
    w("    if (status /= 0) return")
    row = 0
    for on, k in f["outs"]:
        for j in range(k):
            tgt = f"{on}({j + 1})" if k > 1 else on
            src = f"co_{on}({j + 1})" if k > 1 else f"co_{on}"
            w(f"    call finish({src}, grad({row * n + 1}:{row * n + n}), nm, {tgt})")
            row += 1
    w(f"  end subroutine {f['name']}_u")


def emit_module(funcs: list[Func]) -> str:
    """Text of the Fortran module of the measured forms."""
    L: list[str] = []
    w = L.append
    emit_module_head(w, funcs)
    emit_module_types(w)
    emit_module_interfaces(w, funcs)
    for f in funcs:
        emit_form(w, f)
    w("end module ricemath_paraxial_uncertain_forms")
    return "\n".join(L) + "\n"


def emit_dispatch_head(w: Writer, funcs: list[Func]) -> None:
    """Write the module header and the start of the dispatch routine."""
    w("! Generated by fortran/gen/gen_uncertain.py. Do not edit by hand.")
    w(
        "! Calls each measured form with exact inputs (std_dev 0) and returns the values in the "
        "order of the"
    )
    w("! C record. With bad_std the first input gets a negative std_dev.")
    w("module uncertain_forms_dispatch")
    w("  use, intrinsic :: iso_c_binding")
    w("  use ricemath_paraxial_uncertain")
    w("  use ricemath_paraxial_uncertain_forms")
    w("  implicit none")
    quoted = ["'" + f["name"] + "'" for f in funcs]
    head = (f"  character(len=32), parameter :: function_names({len(funcs)}) = "
            "[character(len=32) :: ")
    w(wrap(head, quoted, "]", indent="      "))
    w("contains")
    w("  subroutine call_measured(fname, x, nx, y, ny, names, status, known, bad_std)")
    w("    character(len=*), intent(in) :: fname")
    w("    real(c_double), intent(in) :: x(:)")
    w("    integer, intent(in) :: nx")
    w("    real(c_double), intent(out) :: y(16)")
    w("    integer, intent(out) :: ny")
    w("    character(len=24), intent(out) :: names(16)")
    w("    integer(c_int32_t), intent(out) :: status")
    w("    logical, intent(out) :: known")
    w("    logical, intent(in) :: bad_std")
    w("    real(c_double) :: s(40), sd")
    w("    type(measured) :: e(40)")
    w("    integer :: i")
    w("    known = .true.")
    w("    y = 0")
    w("    ny = 0")
    w("    names = ''")
    w("    status = -1")
    w("    s = 0")
    w("    do i = 1, min(nx, 40)")
    w("      s(i) = x(i)")
    w("    end do")
    w("    sd = 0")
    w("    if (bad_std) sd = -1")
    w("    e = measured(0, 0)")
    w("    do i = 1, 40")
    w("      e(i) = measured(s(i), 0.0_c_double)")
    w("    end do")
    w("    e(1) = measured(s(1), sd)")
    w("    select case (fname)")


def emit_dispatch_case(w: Writer, f: Func) -> None:
    """Write the case block of one form."""
    w(f"    case ('{f['name']}')")
    w("      block")
    res_decl = [on + (f"({k})" if k > 1 else "") for on, k in f["outs"]]
    w("        type(measured_result) :: " + ", ".join(res_decl))
    pos = 1
    actual = []
    for _an, kind, fields in f["args"]:
        if kind == "scalar":
            actual.append(f"e({pos})")
            pos += 1
        else:
            parts = []
            for _ in fields:
                parts.append(f"e({pos})")
                pos += 1
            actual.append(f"measured_{kind}(" + ", ".join(parts) + ")")
    for _ in f["ints"]:
        actual.append(f"int(s({pos}), c_int32_t)")
        pos += 1
    call_args = [*actual, *[on for on, _k in f["outs"]], "status"]
    w(wrap(f"        call {f['name']}(", call_args, ")", indent="            "))
    fn = field_names(f)
    row = 0
    for on, k in f["outs"]:
        for j in range(k):
            src = f"{on}({j + 1})" if k > 1 else on
            w(f"        y({row + 1}) = {src}%value")
            w(f"        names({row + 1}) = '{fn[row] if row < len(fn) else 'value'}'")
            row += 1
    w(f"        ny = {row}")
    w("      end block")


def emit_dispatch(funcs: list[Func]) -> str:
    """Text of the Fortran dispatch test module."""
    L: list[str] = []
    w = L.append
    emit_dispatch_head(w, funcs)
    for f in funcs:
        emit_dispatch_case(w, f)
    w("    case default")
    w("      known = .false.")
    w("    end select")
    w("  end subroutine call_measured")
    w("end module uncertain_forms_dispatch")
    return "\n".join(L) + "\n"


def main() -> int:
    """Write both generated files."""
    funcs = parse()
    (ROOT / "fortran/src/ricemath_paraxial_uncertain_forms.f90").write_text(emit_module(funcs))
    (ROOT / "fortran/test/uncertain_forms_dispatch.f90").write_text(emit_dispatch(funcs))
    print(f"{len(funcs)} forms written")
    return 0


if __name__ == "__main__":
    sys.exit(main())
