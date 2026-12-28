"""Write the generated files of the PHP package from the C headers and functions.md.

The input is capi/include/ricemath_paraxial.h, capi/include/ricemath_paraxial_uncertain.h and
docs/pages/functions.md. The output is php/src/declarations.h, php/src/Types.php,
php/src/Paraxial.php, php/src/ParaxialUncertain.php, php/tests/catalog.php and the generated
parts of php/README.md. Use --check to compare without writing.
"""

import re
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
INC = ROOT / "capi/include"
PLAIN_H = INC / "ricemath_paraxial.h"
UNCERTAIN_H = INC / "ricemath_paraxial_uncertain.h"
PAGES = ROOT / "docs/pages/functions.md"
README = ROOT / "php/README.md"
PHP = ROOT / "php"
NOTE = "DO NOT EDIT: written by tools/gen_php.py from the C headers."
TABLE = ("<!-- function table begin (tools/gen_php.py) -->", "<!-- function table end -->")
SECTIONS = (
    "<!-- function sections begin (tools/gen_php.py) -->",
    "<!-- function sections end -->",
)
PREFIX = "rm_paraxial_"
SCALARS = {
    "double": "float",
    "float": "float",
    "int32_t": "int",
    "uint32_t": "int",
    "uint64_t": "int",
    "size_t": "int",
}
COMMENT = re.compile(r"/\*.*?\*/", re.DOTALL)
STRUCT = re.compile(r"typedef struct (\w+) \{([^}]*)\} \w+;")
FUNC = re.compile(r"^((?:const char \*|int32_t )) ?(rm_paraxial_\w+)\((.*)\);$")
PARAM = re.compile(r"^(const )?(\w+) (\*)?(\w+)$")
GRAD = re.compile(r"values\[(\d+)\].*out_grad \(NULL or (\d+)x(\d+)")


Classes = dict[str, list[tuple[str, str]]]


@dataclass
class Param:
    """One parameter of a C function."""

    ctype: str
    name: str
    ptr: bool


@dataclass
class Func:
    """One C function."""

    name: str
    ret: str
    params: list[Param]
    doc: str
    decl: str

    @property
    def short(self) -> str:
        """Give the name without the prefix."""
        return self.name[len(PREFIX) :]


@dataclass
class Model:
    """The parsed headers."""

    structs: dict[str, list[tuple[str, str]]] = field(default_factory=dict)
    plain: list[Func] = field(default_factory=list)
    uncertain: list[Func] = field(default_factory=list)


def camel(snake: str) -> str:
    """Give the lower camel case form of a snake case name."""
    parts = snake.split("_")
    return parts[0] + "".join(p[:1].upper() + p[1:] for p in parts[1:])


def pascal(snake: str) -> str:
    """Give the upper camel case form of a snake case name."""
    return "".join(p[:1].upper() + p[1:] for p in snake.split("_"))


def class_of(ctype: str) -> str:
    """Give the PHP class name of a C struct type."""
    name = ctype.removesuffix("_f32")
    name = name.removeprefix(PREFIX) if name.startswith(PREFIX) else name.removeprefix("rm_")
    return pascal(name)


def parse_params(text: str) -> list[Param]:
    """Parse the parameter list of a C declaration."""
    if text.strip() == "void":
        return []
    found = []
    for raw in text.split(","):
        match = PARAM.match(raw.strip())
        if match is None:
            message = "unknown parameter " + raw
            raise SystemExit(message)
        found.append(Param(match.group(2), match.group(4), match.group(3) is not None))
    return found


def parse_header(path: Path, model: Model, target: list[Func]) -> None:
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
            ret = fmatch.group(1).strip()
            params = parse_params(fmatch.group(3))
            target.append(Func(fmatch.group(2), ret, params, previous, clean))
        previous = line.strip() if line.strip().startswith("/*") else ""


def parse() -> Model:
    """Read both headers."""
    model = Model()
    parse_header(PLAIN_H, model, model.plain)
    parse_header(UNCERTAIN_H, model, model.uncertain)
    if not model.plain or not model.uncertain:
        message = "no function found in the headers"
        raise SystemExit(message)
    return model


def declarations(model: Model) -> str:
    """Give the text of declarations.h."""
    lines = [f"/* {NOTE} */"]
    for name, fields in model.structs.items():
        body = " ".join(f"{t} {n};" for t, n in fields)
        lines.append(f"typedef struct {name} {{ {body} }} {name};")
    lines += [f.decl for f in model.plain + model.uncertain]
    return "\n".join(lines) + "\n"


def php_type(ctype: str) -> str:
    """Give the PHP type of a field."""
    return SCALARS.get(ctype) or class_of(ctype)


def struct_class(name: str, fields: list[tuple[str, str]]) -> str:
    """Give the PHP source of one struct class."""
    props = ", ".join(f"public {php_type(t)} ${camel(n)}" for t, n in fields)
    reads, writes = [], []
    for ctype, cname in fields:
        prop = camel(cname)
        if ctype in SCALARS:
            cast = SCALARS[ctype]
            reads.append(f"({cast}) $c->{cname}")
            writes.append(f"        $c->{cname} = $this->{prop};")
        else:
            reads.append(f"{class_of(ctype)}::fromC($c->{cname})")
            writes.append(f"        $this->{prop}->into($c->{cname});")
    sep = ",\n            "
    return f"""
/** Value of the C type {name} (the same class serves the float form). */
final readonly class {class_of(name)}
{{
    public const C = '{name}';

    public function __construct({props})
    {{
    }}

    /** Read the value from C data. */
    public static function fromC(\\FFI\\CData $c): self
    {{
        return new self(
            {sep.join(reads)}
        );
    }}

    /** Write the value into C data. */
    public function into(\\FFI\\CData $c): void
    {{
{chr(10).join(writes)}
    }}

    /** Make C data that holds the value. */
    public function toC(\\FFI $ffi, bool $f32 = false): \\FFI\\CData
    {{
        $c = $ffi->new(self::C . ($f32 ? '_f32' : ''));
        $this->into($c);
        return $c;
    }}
}}
"""


@dataclass
class Out:
    """One output of a function."""

    cname: str
    ctype: str

    @property
    def is_scalar(self) -> bool:
        """Tell if the output is one C number."""
        return self.ctype in SCALARS


@dataclass
class Plan:
    """The reading of one function."""

    func: Func
    sig: list[str] = field(default_factory=list)
    setup: list[str] = field(default_factory=list)
    call: list[str] = field(default_factory=list)
    outs: list[Out] = field(default_factory=list)
    specs: list[str] = field(default_factory=list)
    grad: tuple[int, int] | None = None
    classes: dict[str, list[tuple[str, str]]] = field(default_factory=dict)


def add_input(plan: Plan, param: Param, nxt: Param | None, model: Model) -> bool:
    """Add one input to the plan. Give True when the next parameter is its length."""
    pname, ctype = camel(param.name), param.ctype
    if ctype in SCALARS and not param.ptr:
        plan.sig.append(f"{SCALARS[ctype]} ${pname}")
        if SCALARS[ctype] == "int":
            plan.setup.append(f"${pname} = Native::int({ctype!r}, ${pname}, '{param.name}');")
        plan.call.append(f"${pname}")
        plan.specs.append("f" if SCALARS[ctype] == "float" else "i")
        return False
    f32 = ctype.endswith("_f32")
    if not param.ptr:
        plan.sig.append(f"{class_of(ctype)} ${pname}")
        plan.setup.append(f"${pname}C = ${pname}->toC($f, {'true' if f32 else 'false'});")
        plan.call.append(f"${pname}C")
        plan.specs.append(f"S:{class_of(ctype)}:{len(model.structs[ctype])}")
        return False
    if nxt is not None and nxt.name == param.name + "_len":
        plan.sig.append(f"array ${pname}")
        if ctype in SCALARS:
            plan.setup.append(
                f"${pname}C = Native::floats($f, '{ctype}', ${pname}, '{param.name}');"
            )
            plan.specs.append("A:f")
        else:
            plan.setup.append(f"${pname}C = Native::structs($f, '{ctype}', ${pname});")
            plan.specs.append(f"A:{class_of(ctype)}:{len(model.structs[ctype])}")
        plan.call += [f"${pname}C", f"count(${pname})"]
        return True
    plan.sig.append(f"{class_of(ctype)} ${pname}")
    plan.setup.append(f"${pname}C = ${pname}->toC($f, {'true' if f32 else 'false'});")
    plan.call.append(f"\\FFI::addr(${pname}C)")
    plan.specs.append(f"S:{class_of(ctype)}:{len(model.structs[ctype])}")
    return False


def propagate_inputs(plan: Plan) -> None:
    """Add the values, standard deviations and correlation of a propagate function."""
    func = plan.func
    match = GRAD.search(func.doc)
    if match is None:
        message = "no size comment before " + func.name
        raise SystemExit(message)
    count, rows = int(match.group(1)), int(match.group(2))
    plan.grad = (rows, count)
    ctype = func.params[0].ctype
    plan.sig += ["array $values", "array $stdDev"]
    plan.setup += [
        f"$valuesC = Native::floats($f, '{ctype}', $values, 'values', {count});",
        f"$stdDevC = Native::floats($f, '{ctype}', $stdDev, 'stdDev', {count});",
        f"$corrC = $corr === null ? null : Native::matrix($f, '{ctype}', $corr, {count});",
        f"$gradC = $want ? $f->new('{ctype}[{rows * count}]') : null;",
    ]
    plan.call += ["$valuesC", "$stdDevC", "$corrC"]


def make_plan(func: Func, model: Model) -> Plan:
    """Read one function that has an error detail."""
    plan = Plan(func)
    params = [p for p in func.params if p.name != "detail"]
    i = 0
    while i < len(params):
        param = params[i]
        if param.name == "values" and func.short.endswith("propagate"):
            propagate_inputs(plan)
            i += 3
        elif param.name == "out_grad":
            plan.call.append("$gradC")
            i += 1
        elif param.name.startswith("out"):
            plan.outs.append(Out(param.name, param.ctype))
            plan.call.append(f"\\FFI::addr(${camel(param.name)})")
            i += 1
        else:
            nxt = params[i + 1] if i + 1 < len(params) else None
            skip = add_input(plan, param, nxt, model)
            i += 2 if skip else 1
    plan.call.append("\\FFI::addr($d)")
    if plan.grad:
        plan.sig += ["?array $corr = null", "?array &$gradient = null"]
        plan.setup.insert(0, f"$want = func_num_args() > {len(plan.sig) - 1};")
    return plan


def result_type(plan: Plan) -> tuple[str, str]:
    """Give the PHP return type and the return expression of a plan."""
    outs = plan.outs
    if len(outs) == 1:
        out = outs[0]
        if out.is_scalar:
            return "float", f"${camel(out.cname)}->cdata"
        return class_of(out.ctype), f"{class_of(out.ctype)}::fromC(${camel(out.cname)})"
    name = pascal(plan.func.short.removesuffix("_f32").replace("_f32", "")) + "Result"
    members = [(o.cname.removeprefix("out_"), o.ctype) for o in outs]
    plan.classes[name] = members
    args = []
    for out in outs:
        key = camel(out.cname.removeprefix("out_"))
        read = (
            f"${camel(out.cname)}->cdata"
            if out.is_scalar
            else (f"{class_of(out.ctype)}::fromC(${camel(out.cname)})")
        )
        args.append(f"{key}: {read}")
    return name, f"new {name}(" + ", ".join(args) + ")"


def emit_method(func: Func, model: Model) -> tuple[str, list[str], Classes]:
    """Give the PHP source of one method, its signature text and the result classes."""
    method = camel(func.short)
    if not any(p.name == "detail" for p in func.params):
        return emit_query(func, method), [method + "()"], {}
    plan = make_plan(func, model)
    ret, expr = result_type(plan)
    lines = ["        $f = Native::ffi();", "        $d = $f->new('rm_paraxial_error_detail');"]
    lines += [f"        {s}" for s in plan.setup]
    for out in plan.outs:
        lines.append(f"        ${camel(out.cname)} = $f->new('{out.ctype}');")
    args = ", ".join(plan.call)
    lines.append(f"        $code = $f->{func.name}({args});")
    lines.append("        Native::check($f, $code, $d);")
    if plan.grad:
        rows, cols = plan.grad
        call = f"Native::rows($gradC, {rows}, {cols})"
        lines.append(f"        if ($want) {{\n            $gradient = {call};\n        }}")
    lines.append(f"        return {expr};")
    sig = ", ".join(plan.sig)
    text = (
        f"    /** Call the C function {func.name}. */\n"
        f"    public static function {method}({sig}): {ret}\n    {{\n"
        + "\n".join(lines)
        + "\n    }\n"
    )
    return text, [f"{method}({sig}): {ret}"], plan.classes


def emit_query(func: Func, method: str) -> str:
    """Give the PHP source of a method with no error detail."""
    sig = ", ".join(f"int ${camel(p.name)}" for p in func.params)
    args = ", ".join(f"${camel(p.name)}" for p in func.params)
    if func.ret == "int32_t":
        ret, expr = "int", f"$f->{func.name}({args})"
    else:
        ret, expr = "string", f"(string) $f->{func.name}({args})"
    return (
        f"    /** Call the C function {func.name}. */\n"
        f"    public static function {method}({sig}): {ret}\n    {{\n"
        f"        $f = Native::ffi();\n        return {expr};\n    }}\n"
    )


def header_php(extra: str = "") -> str:
    """Give the first lines of a generated PHP file."""
    return f"<?php\n// {NOTE}\ndeclare(strict_types=1);\n{extra}"


def class_file(name: str, funcs: list[Func], model: Model) -> tuple[str, dict, dict]:
    """Give the file text of one wrapper class, its signatures and its result classes."""
    methods, sigs, classes = [], {}, {}
    for func in funcs:
        text, sig, extra = emit_method(func, model)
        methods.append(text)
        sigs[func.short] = sig[0]
        classes.update(extra)
    body = "\n".join(methods)
    intro = f"\n/** Static methods that call the C library. */\nfinal class {name}\n{{\n"
    source = header_php("\nnamespace RiceMath\\Paraxial;\n") + intro + body + "}\n"
    return source, sigs, classes


def types_file(model: Model, extra: dict[str, list[tuple[str, str]]]) -> str:
    """Give the text of Types.php."""
    parts = [header_php("\nnamespace RiceMath\\Paraxial;\n")]
    for name, fields in model.structs.items():
        if name.endswith(("_f32", "error_detail")):
            continue
        parts.append(struct_class(name, fields))
    for name, members in extra.items():
        props = ", ".join(f"public {php_type(t)} ${camel(n)}" for n, t in members)
        parts.append(
            f"\n/** Result with more than one value. */\nfinal readonly class {name}\n"
            f"{{\n    public function __construct({props})\n    {{\n    }}\n}}\n"
        )
    return "".join(parts)


def catalog_file(model: Model) -> str:
    """Give the text of the table that the replay tests use."""
    rows = []
    names = {f.short for f in model.plain}
    for func in model.plain:
        if func.short.endswith("_f32") or not any(p.name == "detail" for p in func.params):
            continue
        plan = make_plan(func, model)
        fields = ["-"]
        if len(plan.outs) > 1:
            fields = [o.cname.removeprefix("out_") for o in plan.outs]
        elif not plan.outs[0].is_scalar:
            fields = [n for _, n in model.structs[plan.outs[0].ctype]]
        spec = ", ".join(repr(s) for s in plan.specs)
        flist = ", ".join(repr(s) for s in fields)
        twin = "true" if func.short + "_f32" in names else "false"
        rows.append(
            f"    '{func.short}' => ['m' => '{camel(func.short)}', 'twin' => {twin}, "
            f"'p' => [{spec}], 'r' => [{flist}]],"
        )
    return header_php("\nreturn [\n") + "\n".join(rows).replace('"', "'") + "\n];\n"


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
            for key, label in (
                ("inputs", "Inputs"),
                ("result", "Result"),
                ("fails", "It fails when"),
            ):
                if line.startswith(f"**{label}:**"):
                    current[key] = line
    return found


def php_words(text: str) -> str:
    """Rewrite the names of inputs in the PHP form."""
    return re.sub(r"`([a-z]\w*_\w+)`", lambda m: "`" + camel(m.group(1)) + "`", text)


def first_sentence(text: str) -> str:
    """Give the text up to the first full stop that ends a sentence."""
    match = re.search(r"\.(?= |$)", text)
    return text[: match.start()] if match else text


def cell(text: str) -> str:
    """Give the text as a safe table cell."""
    return php_words(text).replace("|", "/").strip()


def input_cell(line: str) -> str:
    """Give the inputs of a function as a table cell."""
    body = line.removeprefix("**Inputs:**").strip()
    segments = re.split(r"(?<=\.) (?=`)", body)
    return "; ".join(cell(first_sentence(s)) for s in segments)


def group_key(short: str) -> str:
    """Give the name of the plain function that a call belongs to."""
    base = short.replace("_f32", "")
    for suffix in ("_u", "_propagate"):
        if base.endswith(suffix):
            return base.removesuffix(suffix)
    return base


def table(sigs: dict[str, str], docs: dict[str, dict[str, str]]) -> str:
    """Give the function table of the page."""
    groups: dict[str, list[str]] = {}
    for short in sigs:
        groups.setdefault(group_key(short), []).append(short)
    rows = ["| Function | Inputs | Result |", "| --- | --- | --- |"]
    for key, shorts in groups.items():
        calls = ", ".join(f"`{camel(s)}`" for s in shorts)
        block = docs.get(key, {})
        ins = input_cell(block["inputs"]) if "inputs" in block else "see the signature"
        res = (
            cell(first_sentence(block["result"].removeprefix("**Result:**")))
            if ("result" in block)
            else "text or whole number"
        )
        rows.append(f"| {calls} | {ins} | {res} |")
    return "\n".join(rows)


def forms(short: str, sigs: dict[str, str]) -> list[str]:
    """Give the signatures of the float and double forms of one function."""
    stem, tail = short, ""
    for suffix in ("_u", "_propagate"):
        if short.endswith(suffix):
            stem, tail = short.removesuffix(suffix), suffix
    return [sigs[n] for n in (short, stem + "_f32" + tail) if n in sigs]


def sections(sigs: dict[str, str], docs: dict[str, dict[str, str]]) -> tuple[str, list[str]]:
    """Give the function sections of the page and the names that have no call."""
    out, missing = [], []
    for name, block in docs.items():
        if name not in sigs:
            missing.append(name)
            continue
        code = "\n".join("public static function " + s for s in forms(name, sigs))
        out.append(f"### `{camel(name)}`\n\n{block['plain']}\n\n**PHP:**\n\n```php\n{code}\n```\n")
        for key in ("inputs", "result", "fails"):
            out.extend(php_words(block[key]) + "\n" for _ in [0] if key in block)
    return "\n".join(out), missing


def replace_between(text: str, marks: tuple[str, str], body: str) -> str:
    """Replace the text between two marker lines."""
    start = text.find(marks[0])
    end = text.find(marks[1])
    if start < 0 or end < start:
        message = "marker missing in php/README.md: " + marks[0]
        raise SystemExit(message)
    return text[: start + len(marks[0])] + "\n\n" + body.strip("\n") + "\n\n" + text[end:]


def not_in_line(missing: list[str]) -> str:
    """Give the line of the names that this package does not have."""
    return "Not in this language: " + ", ".join(missing)


def page(sigs: dict[str, str]) -> str:
    """Give the text of the page with the generated parts."""
    text = README.read_text(encoding="utf-8")
    docs = blocks()
    body, missing = sections(sigs, docs)
    text = replace_between(text, TABLE, table(sigs, docs))
    return replace_between(text, SECTIONS, body + "\n" + not_in_line(missing))


def build() -> dict[Path, str]:
    """Give the text of each generated file."""
    model = parse()
    src = PHP / "src"
    plain, sigs, classes = class_file("Paraxial", model.plain, model)
    uncertain, sigs2, classes2 = class_file("ParaxialUncertain", model.uncertain, model)
    sigs.update(sigs2)
    classes.update(classes2)
    files = {
        src / "declarations.h": declarations(model),
        src / "Types.php": types_file(model, classes),
        src / "Paraxial.php": plain,
        src / "ParaxialUncertain.php": uncertain,
        PHP / "tests/catalog.php": catalog_file(model),
    }
    if README.is_file():
        files[README] = page(sigs)
    return files


def main(argv: list[str]) -> int:
    """Write the files, or with --check compare them. Give the exit status."""
    files = build()
    bad = 0
    for path, text in files.items():
        if "--check" in argv:
            if not path.is_file() or path.read_text(encoding="utf-8") != text:
                sys.stderr.write(f"gen_php: {path.relative_to(ROOT)} is not current\n")
                bad = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
