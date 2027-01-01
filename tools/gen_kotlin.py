"""Write the Kotlin wrapper files, the replay table, the exception list and the page table.

The input is the Java sources, the C headers and docs/pages/functions.md.
Run `python3 -I tools/gen_kotlin.py` to write, or add `--check` to compare without writing.
"""

import importlib.util
import re
import sys
from pathlib import Path
from types import ModuleType

ROOT = Path(__file__).resolve().parent.parent


def _load(name: str, path: Path) -> ModuleType:
    """Load a tool module from its path."""
    spec = importlib.util.spec_from_file_location(name, path)
    mod = importlib.util.module_from_spec(spec)  # type: ignore[arg-type]
    spec.loader.exec_module(mod)  # type: ignore[union-attr]
    return mod


sys.path.insert(0, str(ROOT / "tools"))
public_functions = _load("check_pages", ROOT / "tools/check_pages.py").public_functions
camel = _load("gen_uncertain", ROOT / "tools/java/gen_uncertain.py").camel

JAVA = ROOT / "java/src/main/java/com/ricemath/paraxial"
KDIR = ROOT / "kotlin/src/main/kotlin/com/ricemath/paraxial/kotlin"
KTEST = ROOT / "kotlin/src/test/kotlin"
HEADERS = [ROOT / "capi/include/ricemath_paraxial.h",
           ROOT / "capi/include/ricemath_paraxial_uncertain.h"]
PAGE = ROOT / "kotlin/README.md"
TSV = ROOT / "kotlin/not-in-this-package.tsv"
FUNCTIONS = ROOT / "docs/pages/functions.md"
JAVA_PAGE = ROOT / "java/README.md"
BEGIN = "<!-- function table begin (tools/gen_kotlin.py) -->"
END = "<!-- function table end -->"
BANNER = ("// DO NOT EDIT. This file is made by tools/gen_kotlin.py.\n"
          "// Change the Java source or the generator, then run the generator again.\n")
PKG = "package com.ricemath.paraxial.kotlin\n\n"
SCALAR = {"double": "Double", "float": "Float", "int": "Int", "String": "String",
          "double[]": "DoubleArray", "float[]": "FloatArray",
          "double[][]": "Array<DoubleArray>"}
DEFAULTS = {"index": 1.0, "indexIn": 1.0, "indexOut": 1.0, "mediumIndex": 1.0, "m2": 1.0}
METHOD = re.compile(r"^    public static (\S+) (\w+)\((.*)\) \{$")
RECORD = re.compile(r"^    public record (\w+)\((.*)\) \{$")

Method = dict[str, object]


def snake(name: str) -> str:
    """Give the snake case form of a camel case name."""
    return re.sub(r"(?<=[a-z0-9])(?=[A-Z])", "_", name).lower()


def snake_field(name: str) -> str:
    """Give the snake case form of a field name, with `_` before a number."""
    return re.sub(r"(?<=[a-z])(?=[0-9])", "_", snake(name))


def kdoc(text: str) -> str:
    """Give a Javadoc text in the form of KDoc."""
    text = re.sub(r"\{@code ([^}]*)\}", r"`\1`", text)
    text = re.sub(r"\{@link ([^}]*)\}", r"[\1]", text)
    return re.sub(r"</?\w+>", "", text)


def doc_lines(block: list[str]) -> list[str]:
    """Give the lines of a Javadoc block without the comment marks."""
    out = []
    for raw in block:
        line = raw.strip().removeprefix("/**").removesuffix("*/").strip()
        out.append(kdoc(line.removeprefix("*").strip()))
    return [ln for ln in out if ln]


def split_params(text: str) -> list[tuple[str, str]]:
    """Give the (type, name) pairs of a Java parameter list."""
    if not text.strip():
        return []
    pairs = []
    for part in text.split(", "):
        kind, name = part.rsplit(" ", 1)
        pairs.append((kind, name))
    return pairs


def parse_java(path: Path) -> tuple[list[Method], dict[str, list[tuple[str, str]]]]:
    """Give the public static methods and the records of a Java file."""
    methods: list[Method] = []
    records: dict[str, list[tuple[str, str]]] = {}
    block: list[str] = []
    for line in path.read_text(encoding="utf-8").split("\n"):
        stripped = line.strip()
        if stripped.startswith("/**"):
            block = []
        if stripped.startswith(("/**", "*")):
            block.append(line)
            continue
        found = METHOD.match(line)
        rec = RECORD.match(line)
        if found:
            ret, name, params = found.groups()
            methods.append({"ret": ret, "name": name, "params": split_params(params),
                            "doc": doc_lines(block)})
        elif rec:
            records[rec.group(1)] = split_params(rec.group(2))
        block = []
    return methods, records


def kotlin_type(java: str) -> str:
    """Give the Kotlin type of a Java type."""
    if java.endswith("[]") and java not in SCALAR:
        return "Array<" + kotlin_type(java[:-2]) + ">"
    return SCALAR.get(java, java)


def default_of(kind: str, name: str) -> str | None:
    """Give the default value text of a parameter, or None."""
    if name not in DEFAULTS:
        return None
    if kind == "Measured":
        return "Measured.exact(1.0)"
    return "1.0f" if kind == "float" else "1.0"


def function_text(method: Method, owner: str) -> str:
    """Give the Kotlin text of one wrapper function."""
    params = method["params"]
    assert isinstance(params, list)
    sig, call, tags = [], [], []
    for kind, name in params:
        default = "null" if name == "correlation" else default_of(kind, name)
        shown = kotlin_type(kind) + ("?" if name == "correlation" else "")
        sig.append(f"{name}: {shown}" + (f" = {default}" if default else ""))
        call.append(name)
        tags.append(f"@param {name} the value {snake_field(name).replace('_', ' ')}"
                    + (f" (default {default})" if default else ""))
    doc = [ln for ln in method["doc"] if not ln.startswith("@")]  # type: ignore[attr-defined]
    own = [ln for ln in method["doc"] if ln.startswith("@")]  # type: ignore[attr-defined]
    tag_lines = own or tags
    given = [f"{n} = {default_of(k, n)}" for k, n in params if default_of(k, n)]
    if given:
        doc = [*doc, "Default values: " + ", ".join(given) + "."]
    body = "\n".join(f"     * {ln}" for ln in (doc or ["Calls the Java method."]) + tag_lines)
    ret = kotlin_type(str(method["ret"]))
    return (f"    /**\n{body}\n     */\n"
            f"    fun {method['name']}({', '.join(sig)}): {ret} =\n"
            f"        {owner}.{method['name']}({', '.join(call)})\n")


def wrapper_file(name: str, java_name: str, methods: list[Method]) -> str:
    """Give the text of the Kotlin file for one Java class."""
    head = f"{BANNER}{PKG}import com.ricemath.paraxial.{java_name} as Java{java_name}\n\n"
    cls = (f"/** Kotlin layer over the Java class `{java_name}`. It does no calculation. */\n"
           f"object {name} {{\n")
    body = "\n".join(function_text(m, "Java" + java_name) for m in methods)
    return head + cls + body + "}\n"


def types_file(records: dict[str, list[tuple[str, str]]]) -> str:
    """Give the text of the file with the type names."""
    out = [BANNER + PKG]
    simple = {"Measured": "a number with the standard deviation of its value",
              "Propagated": "the outputs of an uncertain call, with standard deviations",
              "ParaxialException": "the error that a rejected input gives"}
    for name, text in simple.items():
        out.append(f"/** The Java type `{name}`: {text}. */\n"
                   f"typealias {name} = com.ricemath.paraxial.{name}\n\n")
    out.append("/** The kind of an error: `ParaxialException.kind()` gives one of these. */\n"
               "typealias ErrorKind = com.ricemath.paraxial.ParaxialException.Kind\n\n")
    for name, fields in sorted(records.items()):
        names = ", ".join(n for _, n in fields)
        out.append(f"/** Result record `{name}` with the fields {names}. */\n"
                   f"typealias {name} = com.ricemath.paraxial.Paraxial.{name}\n\n")
    return "".join(out)


def scalar_args(params: list[tuple[str, str]], records: dict[str, list[tuple[str, str]]],
                width: str) -> list[str]:
    """Give the Kotlin argument texts that read a flat array `a` in order."""
    args, i = [], 0
    single = width == "f32"
    for kind, _ in params:
        if kind in records:
            n = len(records[kind])
            conv = ".toFloat()" if single else ""
            inner = ", ".join(f"a[{i + k}]{conv}" for k in range(n))
            args.append(f"{kind}({inner})")
            i += n
        else:
            conv = ".toInt()" if kind == "int" else (".toFloat()" if kind == "float" else "")
            args.append(f"a[{i}]{conv}")
            i += 1
    return args


def flatten(ret: str, records: dict[str, list[tuple[str, str]]], width: str) -> str:
    """Give the Kotlin expression that makes a DoubleArray of a result `r`."""
    conv = ".toDouble()" if width == "f32" else ""
    if ret in records:
        return "doubleArrayOf(" + ", ".join(f"r.{n}(){conv}" for _, n in records[ret]) + ")"
    return f"doubleArrayOf(r{conv})"


SPECIAL = {
    "systemSeidel": ("        val n = (a.size - 4) / 3\n"
                     "        val cs = {T}Array(n) {{ a[it]{C} }}\n"
                     "        val ix = {T}Array(n + 1) {{ a[n + it]{C} }}\n"
                     "        val gp = {T}Array(n - 1) {{ a[2 * n + 1 + it]{C} }}\n"
                     "        val r = Paraxial.systemSeidel(cs, ix, gp, "
                     "{R}(a[a.size - 4]{C}, a[a.size - 3]{C}), "
                     "{R}(a[a.size - 2]{C}, a[a.size - 1]{C}))\n"),
    "systemMatrix": ("        val r = Paraxial.systemMatrix(Array(a.size / 4) {{ k -> "
                     "{M}(a[4 * k]{C}, a[4 * k + 1]{C}, a[4 * k + 2]{C}, a[4 * k + 3]{C}) }})\n"),
}


def branch(method: Method, records: dict[str, list[tuple[str, str]]], width: str) -> str:
    """Give the `when` branch text of one method in one width."""
    name = str(method["name"])
    params = method["params"]
    assert isinstance(params, list)
    key = snake(name)
    single = width == "f32"
    if name in SPECIAL:
        text = SPECIAL[name].format(T="Float" if single else "Double", C=".toFloat()" if single
                                    else "", R="RayF32" if single else "Ray",
                                    M="RayMatrixF32" if single else "RayMatrix")
        flat = flatten(str(method["ret"]), records, width)
        return f'        "{key}" -> {{\n{text}        {flat}\n        }}\n'
    args = ", ".join(scalar_args(params, records, width))
    return (f'        "{key}" -> {{\n            val r = Paraxial.{name}({args})\n'
            f'            {flatten(str(method["ret"]), records, width)}\n        }}\n')


def is_numeric(method: Method) -> bool:
    """Tell whether a method takes and gives plain numbers or records."""
    kinds = [k for k, _ in method["params"]]  # type: ignore[attr-defined]
    return (method["name"] != "version" and "Measured" not in kinds
            and method["ret"] != "Propagated")


def calls_file(methods: list[Method], records: dict[str, list[tuple[str, str]]]) -> str:
    """Give the text of the test file that calls each function with a flat array."""
    wide = [m for m in methods if is_numeric(m) and not _single(m)]
    narrow = [m for m in methods if is_numeric(m) and _single(m)]
    fields = []
    for m in wide:
        ret = str(m["ret"])
        names = [snake_field(n) for _, n in records[ret]] if ret in records else ["-"]
        quoted = ", ".join(f'"{n}"' for n in names)
        fields.append(f'    "{snake(str(m["name"]))}" to listOf({quoted}),\n')
    out = [BANNER + "package com.ricemath.paraxial.kotlin\n\n",
           "/** Calls each function of the Kotlin package with a flat array of numbers. */\n"
           "object Calls {\n    /** The result field names of each function. */\n"
           "    val FIELDS: Map<String, List<String>> = mapOf(\n" + "".join(fields) + "    )\n\n"]
    for width, group in (("f64", wide), ("f32", narrow)):
        single = width == "f32"
        label = "call32" if single else "call64"
        out.append(f"    /** Calls a function in {'single' if single else 'double'} width. */\n"
                   f"    fun {label}(name: String, a: DoubleArray): DoubleArray = when (name) {{\n")
        out.extend(branch(m, records, width) for m in group)
        out.append('        else -> throw IllegalArgumentException("no function " + name)\n'
                   "    }\n\n")
    out.append("    /** Calls a function in the width that `single` names. */\n"
               "    fun call(name: String, a: DoubleArray, single: Boolean): DoubleArray =\n"
               "        if (single) call32(name, a) else call64(name, a)\n}\n")
    return "".join(out)


def _single(method: Method) -> bool:
    """Tell whether a method is the single width form."""
    kinds = [k for k, _ in method["params"]]  # type: ignore[attr-defined]
    return any("float" in k or "F32" in k for k in kinds)


def header_names() -> list[str]:
    """Give the function names of the C headers."""
    pattern = re.compile(r"(?m)^(?:int32_t|const char \*) ?\*?(rm_paraxial_\w+)\(")
    return [n for h in HEADERS for n in pattern.findall(h.read_text(encoding="utf-8"))]


def has_wrapper(c_name: str, plain: list[Method], uncertain: list[Method]) -> bool:
    """Tell whether the wrapper has a call for a C function."""
    base = c_name.removeprefix("rm_paraxial_")
    if base.endswith("_propagate"):
        want = camel(base.removesuffix("_propagate")) + "Propagate"
        return any(m["name"] == want for m in uncertain)
    if base.endswith("_f32_u"):
        return False
    if base.endswith("_u"):
        return any(m["name"] == camel(base[:-2]) and "Measured" in
                   [k for k, _ in m["params"]] for m in plain)  # type: ignore[attr-defined]
    single = base.endswith("_f32")
    name = camel(base.removesuffix("_f32"))
    return any(m["name"] == name and (_single(m) == single or name == "version")
               for m in plain)


def reason_of(c_name: str) -> str:
    """Give the reason that a C function has no Kotlin call."""
    if c_name.endswith(("_ratio", "_i64")):
        return "the forms of this language come with its own task"
    if c_name.endswith("_f32_propagate"):
        return "the correlation call takes double values; there is no single form"
    if c_name.startswith("rm_paraxial_error_kind"):
        return "the error kind is ParaxialException.kind(); a status code never reaches you"
    if c_name.endswith("_f32_u"):
        return "an uncertain input is a Measured value in double; there is no single form"
    if c_name.endswith("note_text"):
        return "the notes of an uncertain result are in Propagated.warnings()"
    return "the Java package has no method for this function"


def tsv_text(plain: list[Method], uncertain: list[Method]) -> str:
    """Give the text of kotlin/not-in-this-package.tsv."""
    rows = [f"{n}\t{reason_of(n)}\n" for n in header_names()
            if not has_wrapper(n, plain, uncertain)]
    return ("# DO NOT EDIT. Made by tools/gen_kotlin.py. Function, tab, reason.\n"
            "# Each C function without a Kotlin call is one line.\n") + "".join(rows)


def functions_reference() -> dict[str, dict[str, str]]:
    """Map each function name of functions.md to its plain words, inputs and result."""
    found: dict[str, dict[str, str]] = {}
    lines = FUNCTIONS.read_text(encoding="utf-8").split("\n")
    current: dict[str, str] = {}
    for i, line in enumerate(lines):
        head = re.match(r"#{2,6}\s+(\w+)$", line)
        if head:
            current = found.setdefault(head.group(1), {})
        for tag in ("In plain words", "Inputs", "Result"):
            if current is not None and line.startswith(f"**{tag}:**") and tag not in current:
                block = [line.split(":**", 1)[1]]
                for nxt in lines[i + 1:]:
                    if not nxt.strip():
                        break
                    block.append(nxt)
                current[tag] = " ".join(" ".join(block).split())
    return found


def omitted_names() -> set[str]:
    """Give the names that the Java page lists as not in the package."""
    text = JAVA_PAGE.read_text(encoding="utf-8")
    names: set[str] = set()
    for line in re.findall(r"^Not in this language:(.*)$", text, re.MULTILINE):
        names |= {n for n in re.split(r"[,\s]+", line.replace("`", "")) if n}
    return names


def call_text(name: str, plain: list[Method]) -> str:
    """Give the Kotlin call of a function for the table."""
    if name.endswith("_propagate"):
        return f"ParaxialUncertain.{camel(name)}(values, stdDevs, correlation)"
    base = camel(name.removesuffix("_u"))
    for m in plain:
        if m["name"] == base and not _single(m) and "Measured" not in str(m["params"]):
            names = ", ".join(n for _, n in m["params"])  # type: ignore[attr-defined]
            return f"Paraxial.{base}({names})"
    missing = f"no Kotlin call for {name}"
    raise SystemExit(missing)


def cell(info: dict[str, str], key: str) -> str:
    """Give a table cell text of a function, with no bar character."""
    return info.get(key, "").replace("|", "/")


def table_text(plain: list[Method]) -> str:
    """Give the function table and the function sections of the page."""
    reference = functions_reference()
    skip = omitted_names()
    rows = ["| Function | Kotlin call | Inputs | Result |\n", "| --- | --- | --- | --- |\n"]
    sections = []
    for name in public_functions():
        if name in skip:
            continue
        info = reference.get(name, {})
        call = call_text(name, plain)
        extra = "" if name.endswith("_propagate") else " (`Float` and `Measured` forms too)"
        cells = f"{cell(info, 'Inputs')} | {cell(info, 'Result')}"
        rows.append(f"| `{name}` | `{call}`{extra} | {cells} |\n")
        sections.append(f"### {name}\n\n**In plain words:** {info.get('In plain words', '')}\n\n"
                        f"**Kotlin call:** `{call}`\n\n")
    note = "Not in this language: " + ", ".join(sorted(skip)) + "\n\n"
    return "".join(rows) + "\n" + "".join(sections) + note


def page_text(plain: list[Method]) -> str:
    """Give the page text with the generated block in place."""
    text = PAGE.read_text(encoding="utf-8")
    start, stop = text.find(BEGIN), text.find(END)
    if start < 0 or stop < 0:
        error = "kotlin/README.md has no function table markers"
        raise SystemExit(error)
    return text[: start + len(BEGIN)] + "\n\n" + table_text(plain) + text[stop:]


def outputs() -> dict[Path, str]:
    """Give each generated file with its text."""
    plain, records = parse_java(JAVA / "Paraxial.java")
    uncertain, _ = parse_java(JAVA / "ParaxialUncertain.java")
    return {
        KDIR / "Types.kt": types_file(records),
        KDIR / "Paraxial.kt": wrapper_file("Paraxial", "Paraxial", plain),
        KDIR / "ParaxialUncertain.kt": wrapper_file("ParaxialUncertain", "ParaxialUncertain",
                                                    uncertain),
        KTEST / "Calls.kt": calls_file(plain, records),
        TSV: tsv_text(plain, uncertain),
        PAGE: page_text(plain),
    }


def main(argv: list[str]) -> int:
    """Write the files, or with --check compare them. Give 1 for a difference."""
    bad = 0
    for path, text in outputs().items():
        if "--check" in argv:
            if not path.is_file() or path.read_text(encoding="utf-8") != text:
                print(f"gen_kotlin: {path.relative_to(ROOT)} is not up to date")
                bad = 1
        else:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
