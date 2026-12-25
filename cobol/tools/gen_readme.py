"""Write cobol/README.md.

Inputs: the header, docs/pages/functions.md, docs/c-api.md (list of names that
the C library does not have), cobol/examples/example.cob and its stored output.
Run: python3 -I cobol/tools/gen_readme.py (from the repository root).
"""
import importlib
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools"))
check_pages = importlib.import_module("check_pages")

header = (ROOT / "capi/include/ricemath_paraxial.h").read_text()
ref = (ROOT / "docs/pages/functions.md").read_text()
capi = (ROOT / "docs/c-api.md").read_text()
_nl = re.search(r"^Not in this language:.*$", capi, re.MULTILINE)
assert _nl
not_line = _nl.group(0)
sys.path.insert(0, str(ROOT / "cobol/tools"))
GU = importlib.import_module("gen_uncertain")
example = (ROOT / "cobol/examples/example.cob").read_text()
output = (ROOT / "cobol/examples/example.out").read_text()

COPY = {}
for m in re.finditer(r"typedef struct (rm_paraxial_(\w+)) \{", header):
    if m.group(2) != "error_detail" and not m.group(2).endswith("_f32"):
        COPY[m.group(1)] = "RMP" + m.group(2).upper().replace("_", "")

funcs = [
    (m.group(1), [p.strip() for p in m.group(2).split(",")])
    for m in re.finditer(r"^int32_t rm_paraxial_(\w+)\((.*)\);$", header, re.MULTILINE)
    if not m.group(1).endswith("_f32") and m.group(1) != "error_kind"
]


def blocks() -> dict[str, str]:
    """Split the functions page into one block per function name."""
    out = {}
    for b in re.split(r"(?m)^### ", ref)[1:]:
        name, _, body = b.partition("\n")
        out[name.strip()] = body
    return out


B = blocks()


def field(body: str, label: str) -> str | None:
    """Return the ``**label:**`` paragraph of a function block, or None."""
    m = re.search(
        rf"^\*\*{re.escape(label)}:\*\*(.*?)(?=^\*\*[A-Za-z ]+:\*\*|^#|\Z)",
        body,
        re.MULTILINE | re.DOTALL,
    )
    return m.group(0).strip() if m else None


def call_line(name: str, params: list[str]) -> str:
    """Return the COBOL CALL line of one C function."""
    parts = []
    i = 0
    while i < len(params):
        p = params[i]
        if p.startswith("rm_paraxial_error_detail"):
            parts.append("BY REFERENCE detail (RMPDET)")
        elif re.match(r"(double) (\w+)$", p):
            parts.append(f"BY VALUE {p.split()[1]} (COMP-2)")
        elif re.match(r"uint32_t (\w+)$", p):
            parts.append(f"BY VALUE {p.split()[1]} (BINARY-LONG UNSIGNED)")
        elif re.match(r"int32_t (\w+)$", p):
            parts.append(f"BY VALUE {p.split()[1]} (BINARY-LONG)")
        elif re.match(r"(const )?double \*(\w+)$", p) and params[i + 1].startswith("size_t"):
            parts.append(
                "BY REFERENCE {} (COMP-2 table) BY VALUE {} (BINARY-DOUBLE UNSIGNED)".format(
                    p.split("*")[1], params[i + 1].split()[1]
                )
            )
            i += 1
        elif re.match(r"double \*(\w+)$", p):
            parts.append("BY REFERENCE {} (COMP-2)".format(p.split("*")[1]))
        else:
            m = re.match(r"(const )?(rm_paraxial_\w+) \*(\w+)$", p)
            assert m
            nxt = i + 1 < len(params) and params[i + 1].startswith("size_t")
            t = f"table of {COPY[m.group(2)]}" + "T" if nxt else COPY[m.group(2)]
            parts.append(f"BY REFERENCE {m.group(3)} ({t})")
            if nxt:
                parts.append(f"BY VALUE {params[i + 1].split()[1]} (BINARY-DOUBLE UNSIGNED)")
                i += 1
        i += 1
    return 'CALL "rm_paraxial_{}" USING {} RETURNING status'.format(name, " ".join(parts))


md = []
w = md.append
w("# ricemath-paraxial, for COBOL\n")
w(check_pages.LANGUAGES + "\n")
w(
    "This library does the maths of light that travels close to a straight line through "
    "lenses and mirrors."
)
w("It tells you where a lens makes an image.")
w("It tells you how wide a laser beam is at a given distance.")
w("It tells you if a laser cavity (two mirrors that face each other) can hold a steady beam.")
w("Each function takes plain numbers and gives back a number or a clear error.\n")
w(
    "The COBOL programs call the C library of ricemath-paraxial. They add no formula, so "
    "each result has the same bits as the Rust result."
)
w(
    "The copybooks in `cobol/copybooks/` give the structs, the status codes and the limits "
    "of the C header.\n"
)
w("## Install\n")
w(
    "You need GnuCOBOL 3 or later (`cobc`) and the C library. Build the C library in the "
    "repository, then build your program:\n"
)
w(
    "```sh\ncargo build --release -p ricemath-paraxial-capi\n"
    "cobc -x -static -I cobol/copybooks -o myprogram myprogram.cob \\\n"
    '  -L target/release -l ricemath_paraxial_capi -Q "-Wl,-rpath,$PWD/target/release"\n```\n'
)
w(
    "Use `-static` so that `CALL` finds the C names at link time. Start a COBOL source file "
    "with `>>SOURCE FORMAT IS FREE` to use the copybooks as they are.\n"
)
w("## How to call the functions\n")
w(
    "Each function has the name `rm_paraxial_` and the name of this page. Each call returns "
    "a status in `RETURNING`; 0 is success."
)
w("The call writes its result to the last output item only when the status is 0.")
w(
    "A `double` is `COMP-2`. A `float` is `COMP-1`. A 32-bit integer is `BINARY-LONG`. A "
    "size is `BINARY-DOUBLE UNSIGNED`."
)
w(
    "A number that the C function takes by value is passed `BY VALUE`, and it must be a "
    "`COMP-2` item: a literal such as `1.5` is passed as an integer and gives a wrong result."
)
w("A struct and an output go `BY REFERENCE`.\n")
w(
    "Copy a struct with `COPY RMPRAYMATRIX REPLACING LEADING ==XPFX== BY ==LENS==.` The "
    "fields are then `LENS-A`, `LENS-B`, `LENS-C` and `LENS-D`."
)
w(
    "The struct copybooks are `RMPRAYMATRIX`, `RMPRAY`, `RMPCOMPLEX`, `RMPWAIST`, "
    "`RMPIMAGE`, `RMPCARDINALPOINTSRESULT` and `RMPSEIDELSUMS`. Add `F32` to the name for "
    "the `float` form and `T` for a table of 64 structs."
)
w("`RMPCONST` has the status kinds and `RMPDET` has the error detail.\n")
w(
    "**Single precision:** GnuCOBOL passes a `COMP-1` item `BY VALUE` as a `double`, so a C "
    "function that takes a `float` by value gets a wrong number. The functions with the "
    "ending `_f32` and a `float` argument are not called from COBOL; use the `double` "
    "function. The `_f32` functions that take only structs and integers (for example "
    "`compose_f32`, `trace_ray_f32`, `determinant_f32`, `transform_q_f32` and "
    "`matrix_power_f32`) work, with `COMP-1` structs.\n"
)
w("## Errors\n")
w(
    "Every function returns a status. Pass a detail struct (`RMPDET`) to learn more; pass "
    "`BY VALUE` a zero `BINARY-DOUBLE UNSIGNED` item for no detail."
)
w(
    "A status of 0 is success. Any other status is the kind plus 256 times (the position of "
    "the argument + 1). The kind is `MOD(status, 256)`:\n"
)
w(
    "- 1 `invalid_input`: an input is not allowed, for example NaN, or a negative length. "
    "The field of the detail names the input."
)
w("- 2 `no_value`: the inputs are allowed but the result is not a finite number.")
w("- 3 `null_pointer`: a pointer that must not be null was null.")
w("- 4 `panic`: an internal fault. This should not happen.")
w("- 5 `unknown_error`: an error with no other kind.\n")
w(
    "`rm_paraxial_error_kind` gives the kind of a status. `rm_paraxial_error_kind_name` "
    "gives its name as a C string, and `rm_paraxial_version` gives the version. Both give a "
    "pointer: use `RETURNING` a `POINTER` item and `SET ADDRESS OF` an item in the `LINKAGE "
    "SECTION`."
)
w(
    "The detail has the fields `field` and `reason` as C strings that end with a zero byte. "
    "The program `cobol/tests/errors.cob` shows each kind.\n"
)
w("## Example\n")
w(
    "This program joins a lens of focal length 100 and a gap of 100 into one system, sends a "
    "ray of height 5 through it, and finds the Rayleigh range of a beam of waist 1 and "
    "wavelength 0.001064. All lengths are in millimetres.\n"
)
w("```cobol\n" + example.rstrip("\n") + "\n```\n")
w("Its output is:\n")
w("```\n" + output.rstrip("\n") + "\n```\n")
w(
    "The ray leaves with height 0 and slope -0.05: it crosses the axis at the focus, 100 "
    "after the lens.\n"
)
w("## What COBOL cannot call\n")
w(
    "These Rust functions are not in the C library, so a COBOL program cannot call them: the "
    "batch functions and the functions with an uncertainty (`_u` and `_propagate`). Use the "
    "Rust library or another language page for them. Exception: the `_propagate` form of the "
    "functions in the section \"Numbers with an uncertainty\" has a -U entry and is callable.\n"
)
w(not_line + "\n")
w(
    "The `double` functions below are all callable. The `_f32` functions with a `float` "
    'argument are not callable, as the section "How to call the functions" says.\n'
)
w("## Functions\n")
w(
    "Each section shows the COBOL call, then what the function does, its inputs with their "
    "units, and its result.\n"
)
for name, params in funcs:
    body = B.get(name)
    if body is None:
        sys.exit("no block in functions.md for " + name)
    w(f"### {name}\n")
    plain = field(body, "In plain words")
    assert plain
    w(plain + "\n")
    w(f"**COBOL call:** `{call_line(name, params)}`\n")
    for lab in ("Inputs", "Result", "It fails when"):
        f = field(body, lab)
        if f:
            w(f + "\n")
w(GU.readme_section())
w("## Release notes\n")
w("Newest first. The full list is in [CHANGELOG.md](" + check_pages.BASE + "CHANGELOG.md).\n")
w("- **Unreleased:** the COBOL binding with copybooks, tests, an example and this page.\n")
w("## Technical notes\n")
w(
    "Run `cobol/check.sh` after `cargo build --release -p ricemath-paraxial-capi`. It builds "
    "and runs `tests/replay.cob` (every function against the stored test values, and one "
    "call of each function that has no stored values), `tests/uncertain.cob` (the -U entries), "
    "`tests/errors.cob` and "
    "`examples/example.cob`. A missing `cobc` is an error. `cobol/tools/gen_dispatch.py` "
    "writes the copybooks and `tests/replay_dispatch.cob` from the header.\n"
)
w(check_pages.FOOTER + check_pages.MARKER + "\n")
(ROOT / "cobol/README.md").write_text("\n".join(md))
print("functions", len(funcs))
