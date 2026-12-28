"""Write the generated files of the Swift package from the C headers and functions.md.

The input is capi/include/ricemath_paraxial.h, capi/include/ricemath_paraxial_uncertain.h and
docs/pages/functions.md. The output is the files in swift/Sources/RiceMathParaxial/, the replay
table in swift/tests/RiceMathParaxialTests/, swift/not-in-this-package.tsv and the generated parts
of swift/README.md. Use --check to compare without writing.
"""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
INC = ROOT / "capi/include"
HEADERS = (INC / "ricemath_paraxial.h", INC / "ricemath_paraxial_uncertain.h")
PAGES = ROOT / "docs/pages/functions.md"
SWIFT = ROOT / "swift"
README = SWIFT / "README.md"
NOTE = "DO NOT EDIT: written by tools/gen_swift.py from the C headers."
TABLE = ("<!-- function table begin (tools/gen_swift.py) -->", "<!-- function table end -->")
SECTIONS = (
    "<!-- function sections begin (tools/gen_swift.py) -->",
    "<!-- function sections end -->",
)
PREFIX = "rm_paraxial_"
SCALARS = {
    "double": "Double",
    "float": "Float",
    "int32_t": "Int32",
    "uint32_t": "UInt32",
    "size_t": "Int",
}
COMMENT = re.compile(r"/\*.*?\*/", re.DOTALL)
STRUCT = re.compile(r"typedef struct (\w+) \{([^}]*)\} \w+;")
FUNC = re.compile(r"^((?:const char \*|int32_t )) ?(rm_paraxial_\w+)\((.*)\);$")
PARAM = re.compile(r"^(const )?(\w+) (\*)?(\w+)$")
GRAD = re.compile(r"values\[(\d+)\].*out_grad \(NULL or (\d+)x(\d+)")
SKIPPED = {
    "rm_paraxial_error_kind": "the error kind is the property kind of ParaxialError",
    "rm_paraxial_error_kind_name": "the error kind is the property kind of ParaxialError",
    "rm_paraxial_note_text": "the note of a result is read with MeasuredOut.report",
}


@dataclass
class Param:
    """One parameter of a C function."""

    ctype: str
    name: str
    ptr: bool
    const: bool


@dataclass
class Func:
    """One C function."""

    name: str
    params: list[Param]
    doc: str

    @property
    def short(self) -> str:
        """Give the name without the prefix."""
        return self.name[len(PREFIX) :]

    @property
    def f32(self) -> bool:
        """Tell if the function works on float."""
        return "_f32" in self.short


@dataclass
class Model:
    """The parsed headers."""

    structs: dict[str, list[tuple[str, str]]] = field(default_factory=dict)
    funcs: list[Func] = field(default_factory=list)


@dataclass
class Plan:
    """The pieces of one wrapper function."""

    sig: list[str] = field(default_factory=list)
    pre: list[str] = field(default_factory=list)
    args: list[str] = field(default_factory=list)
    openers: list[str] = field(default_factory=list)
    outs: list[tuple[str, str, str]] = field(default_factory=list)
    grad: tuple[int, int] | None = None


def camel(snake: str) -> str:
    """Give the lower camel case form of a snake case name."""
    parts = snake.split("_")
    return parts[0] + "".join(p[:1].upper() + p[1:] for p in parts[1:])


def pascal(snake: str) -> str:
    """Give the upper camel case form of a snake case name."""
    return "".join(p[:1].upper() + p[1:] for p in snake.split("_"))


def struct_name(ctype: str) -> str:
    """Give the Swift name of a C struct type."""
    f32 = ctype.endswith("_f32")
    name = ctype.removesuffix("_f32")
    name = name.removeprefix(PREFIX) if name.startswith(PREFIX) else name.removeprefix("rm_")
    return pascal(name) + ("F32" if f32 else "")


def swift_type(ctype: str) -> str:
    """Give the Swift type of a C scalar or struct type."""
    return SCALARS.get(ctype) or struct_name(ctype)


def parse_params(text: str) -> list[Param]:
    """Parse the parameter list of a C declaration."""
    found: list[Param] = []
    if text.strip() == "void":
        return found
    for raw in text.split(","):
        match = PARAM.match(raw.strip())
        if match is None:
            message = "unknown parameter " + raw
            raise SystemExit(message)
        found.append(Param(match.group(2), match.group(4), match.group(3) is not None,
                           match.group(1) is not None))
    return found


def parse_header(path: Path, model: Model) -> None:
    """Read one header into the model."""
    previous = ""
    for line in path.read_text(encoding="utf-8").split("\n"):
        clean = COMMENT.sub("", line).strip()
        match = STRUCT.fullmatch(clean)
        if match and match.group(1) not in model.structs:
            fields = re.findall(r"(\w+) (\w+(?:\[\d+\])?);", match.group(2))
            model.structs[match.group(1)] = fields
        fmatch = FUNC.match(clean)
        if fmatch:
            doc = previous.removeprefix("/*").removesuffix("*/").strip()
            model.funcs.append(Func(fmatch.group(2), parse_params(fmatch.group(3)), doc))
        previous = line.strip() if line.strip().startswith("/*") else ""


def parse() -> Model:
    """Read both headers."""
    model = Model()
    for path in HEADERS:
        parse_header(path, model)
    if not model.funcs:
        message = "no function found in the headers"
        raise SystemExit(message)
    return model


def base_short(func: Func) -> str:
    """Give the name of the function without the float mark."""
    return func.short.replace("_f32", "")


def group_key(short: str) -> str:
    """Give the name of the plain function that a call belongs to."""
    for suffix in ("_u", "_propagate"):
        if short.endswith(suffix):
            return short.removesuffix(suffix)
    return short


def call_name(base: str) -> str:
    """Give the Swift name of a function from its name without the float mark."""
    if base.endswith("_u"):
        return camel(base.removesuffix("_u")) + "Uncertain"
    return camel(base)


def swift_name(func: Func) -> str:
    """Give the Swift name of a function."""
    return call_name(base_short(func))


def is_wrapped(func: Func) -> bool:
    """Tell if the function has a wrapper."""
    return func.name not in SKIPPED and func.name != "rm_paraxial_version"


def sw_scalar(func: Func) -> str:
    """Give the Swift float type of a function."""
    return "Float" if func.f32 else "Double"


def struct_text(ctype: str, fields: list[tuple[str, str]]) -> str:
    """Give the Swift source of one struct."""
    name = struct_name(ctype)
    rows = [(camel(n), swift_type(t), t in SCALARS, n) for t, n in fields]
    out = [f"/// The C type `{ctype}` as a value.", f"public struct {name}: Sendable, Equatable {{"]
    out += [f"    public var {n}: {t}" for n, t, _, _ in rows]
    labels = ", ".join(f"{n}: {t}" for n, t, _, _ in rows)
    out += [f"    public init({labels}) {{"]
    out += [f"        self.{n} = {n}" for n, _, _, _ in rows]
    out += ["    }", f"    init(_ c: {ctype}) {{"]
    out += [f"        self.{n} = " + (f"c.{r}" if s else f"{t}(c.{r})") for n, t, s, r in rows]
    out += ["    }", f"    var cValue: {ctype} {{"]
    items = ", ".join(f"{r}: " + (n if s else f"{n}.cValue") for n, _, s, r in rows)
    out += [f"        {ctype}({items})", "    }"]
    out += ["    /// The numbers of the fields in order.",
            "    public var flat: [Double] {",
            "        var all: [Double] = []"]
    for n, _, s, _ in rows:
        out.append(f"        all.append(Double({n}))" if s else f"        all += {n}.flat")
    out += ["        return all", "    }", "}"]
    return "\n".join(out) + "\n"


def types_file(model: Model) -> str:
    """Give the text of Types.swift."""
    parts = [f"// {NOTE}", "import CRiceMathParaxial", ""]
    for ctype, fields in model.structs.items():
        if ctype == "rm_paraxial_error_detail":
            continue
        parts.append(struct_text(ctype, fields))
    return "\n".join(parts)


SUPPORT = """// {note}
import CRiceMathParaxial

/// The kind of an error of the C library.
public enum ParaxialErrorKind: Int32, Sendable {{
    case invalidInput = 1
    case noValue = 2
    case nullPointer = 3
    case panic = 4
    case unknownError = 5
}}

/// The error that a call throws when the library rejects the input or has no value.
public struct ParaxialError: Error, Sendable, CustomStringConvertible {{
    /// The kind of the error.
    public let kind: ParaxialErrorKind
    /// The place of the input in the C call, counted from 0, or nil.
    public let position: Int?
    /// The name of the input that is not valid, or an empty text.
    public let field: String
    /// A short text that says why.
    public let reason: String
    /// The status code of the C library.
    public let code: Int32

    public var description: String {{
        "\\(kind) \\(field): \\(reason)"
    }}
}}

/// The report of a result with a standard deviation (a note is not an error).
public struct MeasuredReport: Sendable, Equatable {{
    /// True when the input is near a limit of the method, false when no result is possible.
    public let nearLimit: Bool
    /// The place of the input that causes the report, counted from 0.
    public let position: Int
}}

/// The result of a call with a correlation matrix.
public struct Propagated<Result: Sendable, Scalar: Sendable>: Sendable {{
    /// The result with its standard deviations.
    public let result: Result
    /// The gradient of each output by each input, row by row (output by input).
    public let gradient: [Scalar]
}}

func reportOf(_ note: Int32) -> MeasuredReport? {{
    if note == 0 {{ return nil }}
    return MeasuredReport(nearLimit: note & 255 == 1, position: Int(note >> 8) - 1)
}}

extension MeasuredOut {{
    /// The report of this number, or nil when the library has nothing to report.
    public var report: MeasuredReport? {{ reportOf(note) }}
}}

extension MeasuredOutF32 {{
    /// The report of this number, or nil when the library has nothing to report.
    public var report: MeasuredReport? {{ reportOf(note) }}
}}

/// The version text of the C library.
public func libraryVersion() -> String {{
    String(cString: rm_paraxial_version())
}}

func text<T>(of tuple: T) -> String {{
    withUnsafeBytes(of: tuple) {{ raw in
        String(decoding: raw.prefix {{ $0 != 0 }}, as: UTF8.self)
    }}
}}

func raiseIfFailed(_ code: Int32, _ detail: rm_paraxial_error_detail) throws {{
    if code == 0 {{ return }}
    let slot = Int(code >> 8)
    throw ParaxialError(
        kind: ParaxialErrorKind(rawValue: code & 255) ?? .unknownError,
        position: slot > 0 ? slot - 1 : nil,
        field: text(of: detail.field),
        reason: text(of: detail.reason),
        code: code)
}}

func badInput(_ field: String, _ reason: String) -> ParaxialError {{
    ParaxialError(kind: .invalidInput, position: nil, field: field, reason: reason, code: 1)
}}

func withOptionalBuffer<T, R>(_ values: [T]?, _ body: (UnsafePointer<T>?) -> R) -> R {{
    guard let values else {{ return body(nil) }}
    return values.withUnsafeBufferPointer {{ body($0.baseAddress) }}
}}
"""


def add_input(plan: Plan, param: Param, nxt: Param | None, model: Model) -> bool:
    """Add one input to the plan. Give True when the next parameter is its length."""
    pname, ctype = camel(param.name), param.ctype
    if not param.ptr:
        plan.sig.append(f"{pname}: {swift_type(ctype)}")
        plan.args.append(pname if ctype in SCALARS else f"{pname}.cValue")
        return False
    if nxt is not None and nxt.name == param.name + "_len":
        plan.sig.append(f"{pname}: [{swift_type(ctype)}]")
        source = pname
        if ctype not in SCALARS:
            source = pname + "C"
            plan.pre.append(f"let {source} = {pname}.map {{ $0.cValue }}")
        plan.openers.append(f"{source}.withUnsafeBufferPointer {{ {pname}P in")
        plan.args += [f"{pname}P.baseAddress", f"{pname}.count"]
        return True
    del model
    plan.sig.append(f"{pname}: {swift_type(ctype)}")
    plan.pre.append(f"var {pname}C = {pname}.cValue")
    plan.args.append(f"&{pname}C")
    return False


def propagate_inputs(plan: Plan, func: Func, known: dict[str, str]) -> None:
    """Add the values, standard deviations and correlation of a propagate function."""
    match = GRAD.search(func.doc) or GRAD.search(known.get(base_short(func), ""))
    if match is None:
        message = "no size comment before " + func.name
        raise SystemExit(message)
    count, rows = int(match.group(1)), int(match.group(2))
    plan.grad = (rows, count)
    kind = sw_scalar(func)
    plan.sig += [f"values: [{kind}]", f"stdDev: [{kind}]", f"corr: [{kind}]? = nil"]
    plan.pre.append(
        f"guard values.count == {count}, stdDev.count == {count}, "
        f"corr == nil || corr?.count == {count * count} else {{\n"
        f'        throw badInput("values", "needs {count} values, {count} standard deviations '
        f'and a {count} by {count} correlation matrix")\n    }}'
    )
    plan.openers += [
        "values.withUnsafeBufferPointer { valuesP in",
        "stdDev.withUnsafeBufferPointer { stdDevP in",
        "withOptionalBuffer(corr) { corrP in",
    ]
    plan.args += ["valuesP.baseAddress", "stdDevP.baseAddress", "corrP"]
    plan.pre.append(f"var gradient = [{kind}](repeating: 0, count: {rows * count})")


def make_plan(func: Func, model: Model, known: dict[str, str]) -> Plan:
    """Read one function that has an error detail."""
    plan = Plan()
    params = [p for p in func.params if p.name != "detail"]
    i = 0
    while i < len(params):
        param = params[i]
        if param.name == "values" and func.short.endswith("propagate"):
            propagate_inputs(plan, func, known)
            i += 3
        elif param.name == "out_grad":
            plan.args.append("&gradient")
            i += 1
        elif param.name.startswith("out"):
            plan.outs.append((param.name, param.ctype, "o" + pascal(param.name)))
            plan.args.append("&o" + pascal(param.name))
            i += 1
        else:
            nxt = params[i + 1] if i + 1 < len(params) else None
            i += 2 if add_input(plan, param, nxt, model) else 1
    plan.args.append("&detail")
    return plan


def out_expr(ctype: str, var: str) -> str:
    """Give the Swift value of a C output variable."""
    return var if ctype in SCALARS else f"{struct_name(ctype)}({var})"


def result_parts(plan: Plan) -> tuple[str, str]:
    """Give the Swift result type and the expression of the result."""
    if len(plan.outs) == 1:
        _, ctype, var = plan.outs[0]
        return swift_type(ctype), out_expr(ctype, var)
    labels = [camel(n.removeprefix("out_")) for n, _, _ in plan.outs]
    pairs = list(zip(labels, plan.outs, strict=True))
    kinds = ", ".join(f"{lab}: {swift_type(o[1])}" for lab, o in pairs)
    values = ", ".join(f"{lab}: {out_expr(o[1], o[2])}" for lab, o in pairs)
    return f"({kinds})", f"({values})"


def doc_of(func: Func) -> str:
    """Give the documentation comment of a wrapper."""
    if func.short.endswith("propagate"):
        text_ = (
            "Propagates the standard deviations of the inputs, with an optional correlation "
            "matrix `corr` (row by row)."
        )
    else:
        text_ = func.doc or f"Calls `{func.name}`."
    fault = "Throws `ParaxialError` when the library rejects an input or has no value."
    return f"    /// {text_.rstrip('.')}.\n    /// {fault}"


def emit(func: Func, model: Model, known: dict[str, str]) -> str:
    """Give the Swift source of one wrapper function."""
    plan = make_plan(func, model, known)
    rtype, rexpr = result_parts(plan)
    if plan.grad:
        kind = sw_scalar(func)
        rtype = f"Propagated<{rtype}, {kind}>"
        rexpr = f"Propagated(result: {rexpr}, gradient: gradient)"
    lines = [doc_of(func), f"    public static func {swift_name(func)}("
             + ", ".join(plan.sig) + f") throws -> {rtype} {{"]
    lines += ["        " + p for p in plan.pre]
    for _, ctype, var in plan.outs:
        init = f"var {var}: {SCALARS[ctype]} = 0" if ctype in SCALARS else f"var {var} = {ctype}()"
        lines.append("        " + init)
    lines.append("        var detail = rm_paraxial_error_detail()")
    call = f"{func.name}(" + ", ".join(plan.args) + ")"
    body = " ".join(plan.openers + [call] + ["}"] * len(plan.openers))
    lines.append(f"        let code: Int32 = {body}")
    lines += ["        try raiseIfFailed(code, detail)", f"        return {rexpr}", "    }"]
    return "\n".join(lines)


def api_files(model: Model) -> dict[Path, str]:
    """Give the text of the wrapper files."""
    known = {base_short(f): f.doc for f in model.funcs if f.doc}
    src = SWIFT / "Sources/RiceMathParaxial"
    plain, uncertain = [], []
    for func in model.funcs:
        if not is_wrapped(func):
            continue
        text_ = emit(func, model, known)
        (uncertain if base_short(func).endswith(("_u", "_propagate")) else plain).append(text_)
    head = f"// {NOTE}\nimport CRiceMathParaxial\n\n"
    return {
        src / "Support.swift": SUPPORT.format(note=NOTE),
        src / "Types.swift": types_file(model),
        src / "Paraxial.swift": head
        + "/// The functions on numbers without a standard deviation.\n"
        + "public enum Paraxial {\n" + "\n\n".join(plain) + "\n}\n",
        src / "ParaxialUncertain.swift": head
        + "/// The functions on numbers with a standard deviation.\n"
        + "public enum ParaxialUncertain {\n" + "\n\n".join(uncertain) + "\n}\n",
    }


def flat_expr(plan: Plan) -> str:
    """Give the Swift expression that turns a result into a list of numbers."""
    if len(plan.outs) == 1:
        _, ctype, _ = plan.outs[0]
        return "[Double(r)]" if ctype in SCALARS else "r.flat"
    parts = []
    for n, ctype, _ in plan.outs:
        label = camel(n.removeprefix("out_"))
        parts.append(f"[Double(r.{label})]" if ctype in SCALARS else f"r.{label}.flat")
    return " + ".join(parts)


def field_names(plan: Plan, model: Model) -> list[str]:
    """Give the names of the result fields of a plain function."""
    if len(plan.outs) > 1:
        return [n.removeprefix("out_") for n, _, _ in plan.outs]
    ctype = plan.outs[0][1]
    return ["-"] if ctype in SCALARS else [n for _, n in model.structs[ctype]]


SPECIAL = {
    "system_matrix": (
        "let els = stride(from: 0, to: a.count, by: 4).map {{ k in\n"
        "                {S}(a: {T}(a[k]), b: {T}(a[k + 1]), c: {T}(a[k + 2]), d: {T}(a[k + 3]))\n"
        "            }}\n"
    ),
    "system_seidel": (
        "let n = (a.count - 4) / 3\n"
        "            let cs = a[0..<n].map {{ {T}($0) }}\n"
        "            let ix = a[n...(2 * n)].map {{ {T}($0) }}\n"
        "            let gp = a[(2 * n + 1)..<(3 * n)].map {{ {T}($0) }}\n"
        "            let m = a.count - 4\n"
        "            let r1 = {R}(height: {T}(a[m]), slope: {T}(a[m + 1]))\n"
        "            let r2 = {R}(height: {T}(a[m + 2]), slope: {T}(a[m + 3]))\n"
    ),
}
SPECIAL_ARGS = {
    "system_matrix": "elements: els",
    "system_seidel": "curvatures: cs, indices: ix, gaps: gp, marginal: r1, chief: r2",
}


def replay_args(func: Func, model: Model) -> tuple[str, str]:
    """Give the setup lines and the argument text of a replay call."""
    base = base_short(func)
    kind = sw_scalar(func)
    if base in SPECIAL:
        ray = "RayF32" if func.f32 else "Ray"
        mat = "RayMatrixF32" if func.f32 else "RayMatrix"
        setup = SPECIAL[base].format(S=mat, T=kind, R=ray)
        return setup, SPECIAL_ARGS[base]
    args, at = [], 0
    for param in func.params:
        if param.name == "detail" or param.name.startswith("out"):
            continue
        label = camel(param.name)
        if param.ctype in SCALARS:
            target = SCALARS[param.ctype]
            item = f"a[{at}]" if target == "Double" else f"{target}(a[{at}])"
            args.append(f"{label}: {item}")
            at += 1
            continue
        fields = model.structs[param.ctype]
        items = []
        for _, fname in fields:
            item = f"a[{at}]" if kind == "Double" else f"Float(a[{at}])"
            items.append(f"{camel(fname)}: {item}")
            at += 1
        args.append(f"{label}: {struct_name(param.ctype)}(" + ", ".join(items) + ")")
    return "", ", ".join(args)


def replay_file(model: Model) -> str:
    """Give the text of the replay table of the tests."""
    known: dict[str, str] = {}
    cases, fields = [], []
    for width in (False, True):
        cases.append(f"        if f32 == {'true' if width else 'false'} {{\n"
                     "            switch name {")
        for func in model.funcs:
            base = base_short(func)
            if func.f32 != width or not is_wrapped(func) or base.endswith(("_u", "_propagate")):
                continue
            plan = make_plan(func, model, known)
            setup, args = replay_args(func, model)
            call = f"Paraxial.{swift_name(func)}({args})"
            cases.append(f'            case "{base}":\n'
                         + ("            " + setup if setup else "")
                         + f"            let r = try {call}\n"
                         f"            return {flat_expr(plan)}")
            if not width:
                names = ", ".join(f'"{n}"' for n in field_names(plan, model))
                fields.append(f'        "{base}": [{names}],')
        cases.append("            default: return nil\n            }\n        }")
    return (f"// {NOTE}\nimport RiceMathParaxial\n\n"
            "/// The result fields of each function that has a replay call.\n"
            "let replayFields: [String: [String]] = [\n" + "\n".join(fields) + "\n]\n\n"
            "/// Calls one function with a flat list of numbers. Gives nil for an unknown name.\n"
            "func replayCall(_ name: String, _ a: [Double], f32: Bool) throws -> [Double]? {\n"
            + "\n".join(cases) + "\n    return nil\n}\n")


def tsv_file(model: Model) -> str:
    """Give the text of not-in-this-package.tsv."""
    rows = [f"# {NOTE} Function, tab, reason."]
    rows += [f"{n}\t{r}" for n, r in SKIPPED.items() if any(f.name == n for f in model.funcs)]
    return "\n".join(rows) + "\n"


def blocks() -> dict[str, dict[str, str]]:
    """Read the function sections of functions.md."""
    found: dict[str, dict[str, str]] = {}
    current: dict[str, str] = {}
    lines = PAGES.read_text(encoding="utf-8").split("\n")
    for i, line in enumerate(lines):
        match = re.match(r"### `?(\w+)`?$", line)
        if match:
            current = {} if match.group(1) in found else found.setdefault(match.group(1), {})
        elif line.startswith("#"):
            current = {}
        elif line.startswith("**In plain words:**"):
            para = [line]
            for more in lines[i + 1 :]:
                if not more.strip():
                    break
                para.append(more)
            current["plain"] = "\n".join(para)
        else:
            for key, label in (("inputs", "Inputs"), ("result", "Result")):
                if line.startswith(f"**{label}:**"):
                    current[key] = line
    return found


def swift_words(text: str) -> str:
    """Rewrite the names of inputs in the Swift form."""
    return re.sub(r"`([a-z]\w*_\w+)`", lambda m: "`" + camel(m.group(1)) + "`", text)


def first_sentence(text: str) -> str:
    """Give the text up to the first full stop that ends a sentence."""
    match = re.search(r"\.(?= |$)", text)
    return text[: match.start()] if match else text


def cell(text: str) -> str:
    """Give the text as a safe table cell."""
    return swift_words(text).replace("|", "/").strip()


def input_cell(line: str) -> str:
    """Give the inputs of a function as a table cell."""
    body = line.removeprefix("**Inputs:**").strip()
    segments = re.split(r"(?<=\.) (?=`)", body)
    return "; ".join(cell(first_sentence(s)) for s in segments)


def table(shorts: list[str], docs: dict[str, dict[str, str]]) -> str:
    """Give the function table of the page."""
    groups: dict[str, list[str]] = {}
    for short in shorts:
        groups.setdefault(group_key(short), []).append(short)
    rows = ["| Function | Inputs | Result |", "| --- | --- | --- |"]
    for key, names in groups.items():
        calls = ", ".join(f"`{call_name(n)}`" for n in names)
        block = docs.get(key, {})
        ins = input_cell(block["inputs"]) if "inputs" in block else "see the signature"
        res = "see the signature"
        if "result" in block:
            res = cell(first_sentence(block["result"].removeprefix("**Result:**")))
        rows.append(f"| {calls} | {ins} | {res} |")
    return "\n".join(rows)


def replace_between(text: str, marks: tuple[str, str], body: str) -> str:
    """Replace the text between two marker lines."""
    start = text.find(marks[0])
    end = text.find(marks[1])
    if start < 0 or end < start:
        message = "marker missing in swift/README.md: " + marks[0]
        raise SystemExit(message)
    return text[: start + len(marks[0])] + "\n\n" + body.strip("\n") + "\n\n" + text[end:]


def page(model: Model) -> str:
    """Give the text of the page with the generated parts."""
    shorts = [base_short(f) for f in model.funcs if is_wrapped(f)]
    shorts = list(dict.fromkeys(shorts))
    docs = blocks()
    keys = set(shorts)
    body = "\n".join(f"### `{call_name(n)}`\n\n{b['plain']}\n" for n, b in docs.items() if n in keys)
    missing = [n for n in docs if n not in keys]
    text = replace_between(README.read_text(encoding="utf-8"), TABLE, table(shorts, docs))
    tail = "Not in this language: " + ", ".join(missing)
    return replace_between(text, SECTIONS, body + "\n" + tail)


def build() -> dict[Path, str]:
    """Give the text of each generated file."""
    model = parse()
    files = api_files(model)
    files[SWIFT / "tests/RiceMathParaxialTests/ReplayTable.swift"] = replay_file(model)
    files[SWIFT / "not-in-this-package.tsv"] = tsv_file(model)
    if README.is_file() and TABLE[0] in README.read_text(encoding="utf-8"):
        files[README] = page(model)
    return files


def main(argv: list[str]) -> int:
    """Write the files, or with --check compare them. Give the exit status."""
    files = build()
    bad = 0
    for path, text in files.items():
        if "--check" in argv:
            if not path.is_file() or path.read_text(encoding="utf-8") != text:
                sys.stderr.write(f"gen_swift: {path.relative_to(ROOT)} is not current\n")
                bad = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
