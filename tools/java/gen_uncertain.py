"""Write ParaxialUncertain.java and the Propagate sections of java/README.md.

The input is capi/include/ricemath_paraxial_uncertain.h and docs/pages/functions.md.
Use --check to compare without writing.
"""

import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
HEADER = ROOT / "capi/include/ricemath_paraxial_uncertain.h"
JAVA = ROOT / "java/src/main/java/com/ricemath/paraxial/ParaxialUncertain.java"
README = ROOT / "java/README.md"
PAGES = ROOT / "docs/pages/functions.md"
PLAIN = ROOT / "java/src/main/java/com/ricemath/paraxial/Paraxial.java"
OV_BEGIN = "    // overloads for Measured begin (tools/java/gen_uncertain.py)"
OV_END = "    // overloads for Measured end"
BEGIN = "<!-- propagate sections begin (tools/java/gen_uncertain.py) -->"
END = "<!-- propagate sections end -->"
SIG = "double[] values, double[] stdDevs, double[][] correlation"
Row = tuple[str, list[str], list[str], list[str]]


def camel(snake: str) -> str:
    """Give the lower camel case form of a snake case name."""
    p = snake.split("_")
    return p[0] + "".join(x.capitalize() for x in p[1:])


def structs(text: str, pattern: str) -> dict[str, list[str]]:
    """Map each struct name that matches the pattern to its field names."""
    found = {}
    for m in re.finditer(r"typedef struct (" + pattern + r"\w*) \{([^}]*)\}", text):
        found[m.group(1)] = re.findall(r"\w+ (\w+);", m.group(2))
    return found


def inputs_of(params: str, ins: dict[str, list[str]]) -> tuple[list[str], list[str]]:
    """Give the names of the measured inputs and of the exact integer inputs."""
    names: list[str] = []
    extra: list[str] = []
    for raw in params.split(","):
        param = raw.strip()
        if "error_detail" in param or "measured_out" in param:
            continue
        mt = re.match(r"(?:const )?(\w+) \*?(\w+)$", param)
        if mt is None:
            raise SystemExit("unknown parameter " + param)
        typ, ident = mt.group(1), mt.group(2)
        if typ == "rm_measured":
            names.append(ident)
        elif typ in ins:
            names += [ident + "." + f for f in ins[typ]]
        elif typ in ("uint32_t", "int32_t"):
            extra.append(ident)
        else:
            raise SystemExit("unknown parameter " + param)
    return names, extra


def outputs_of(params: str, outs: dict[str, list[str]]) -> list[str]:
    """Give the names of the outputs of a propagate function."""
    names: list[str] = []
    for typ, ident in re.findall(r"(rm_\w+) \*(out\w*)", params):
        if ident == "out_grad":
            continue
        if typ == "rm_measured_out":
            names.append("value" if ident == "out" else ident[4:])
        else:
            names += outs[typ]
    return names


def parse() -> list[Row]:
    """Read the header and give one row for each function of double precision."""
    text = HEADER.read_text(encoding="utf-8")
    ins = structs(text, r"rm_paraxial_measured_(?!out)")
    outs = structs(text, r"rm_paraxial_measured_out_")
    rows = []
    for m in re.finditer(r"^int32_t rm_paraxial_(\w+)_u\(([^)]*)\);", text, re.MULTILINE):
        name = m.group(1)
        if name.endswith("_f32"):
            continue
        names, extra = inputs_of(m.group(2), ins)
        marker = f"rm_paraxial_{name}_propagate("
        p = re.search(r"^int32_t " + re.escape(marker) + r"([^)]*)\);", text, re.MULTILINE)
        comment = text[: text.index(marker)].rsplit("/* Same", 1)[1]
        found = re.search(r"values\[(\d+)\]", comment)
        if p is None or found is None or int(found.group(1)) != len(names):
            raise SystemExit("input count of " + name)
        rows.append((name, names, extra, outputs_of(p.group(1), outs)))
    return rows


def array(items: list[str]) -> str:
    """Give a Java array of texts."""
    return "new String[] {" + ", ".join(f'"{i}"' for i in items) + "}"


def signature(extra: list[str]) -> str:
    """Give the parameter list of a Propagate method."""
    return SIG + "".join(", int " + camel(e) for e in extra)


def java(rows: list[Row]) -> str:
    """Give the text of ParaxialUncertain.java."""
    lines = [
        "package com.ricemath.paraxial;",
        "/** Methods for numbers with an uncertainty. Made by tools/java/gen_uncertain.py. */",
        "public final class ParaxialUncertain {",
        "    private ParaxialUncertain() {",
        "    }",
    ]
    for name, ins, extra, outs in rows:
        tail = "".join(", " + camel(e) for e in extra)
        lines += [
            "    /**",
            f"     * Calls the C function rm_paraxial_{name}_propagate.",
            "     *",
            "     * @param values the inputs in the order of the plain call",
            "     * @param stdDevs one standard deviation for each input",
            "     * @param correlation the correlation matrix, or null for the identity",
            *[f"     * @param {camel(e)} an exact integer input" for e in extra],
            "     * @return the outputs with standard deviations, the gradient and the warnings",
            "     */",
            f"    public static Propagated {camel(name)}Propagate({signature(extra)}) {{",
            f'        return Propagator.run("{name}", {array(ins)}, {array(outs)},',
            f"                values, stdDevs, correlation{tail});",
            "    }",
        ]
    lines.append("}")
    return "\n".join(lines) + "\n"


def param(name: str) -> str:
    """Give the Java parameter name of an input name such as ray.height."""
    return camel(name.replace(".", "_"))


def overloads(rows: list[Row]) -> str:
    """Give the Java overloads of the plain methods that take Measured arguments."""
    lines = [OV_BEGIN]
    for name, ins, extra, _outs in rows:
        method = camel(name)
        args = [f"Measured {param(i)}" for i in ins] + [f"int {camel(e)}" for e in extra]
        vals = ", ".join(f"{param(i)}.value()" for i in ins)
        devs = ", ".join(f"{param(i)}.stdDev()" for i in ins)
        tail = "".join(", " + camel(e) for e in extra)
        doc = f"     * Calls {method} with numbers that have an uncertainty,"
        doc += " in the order of the plain method."
        lines += [
            "    /**",
            doc,
            "     * Use {@link Measured#exact(double)} for an exact input.",
            "     *",
            *[f"     * @param {param(i)} the input {i}" for i in ins],
            *[f"     * @param {camel(e)} an exact integer input" for e in extra],
            "     * @return the outputs with standard deviations, the gradient and the warnings",
            "     */",
            f"    public static Propagated {method}({', '.join(args)}) {{",
            f"        return ParaxialUncertain.{method}Propagate(new double[] {{{vals}}},",
            f"                new double[] {{{devs}}}, null{tail});",
            "    }",
        ]
    lines.append(OV_END)
    return "\n".join(lines) + "\n"


def plain(rows: list[Row]) -> str:
    """Give Paraxial.java with the generated overloads before the last brace."""
    text = PLAIN.read_text(encoding="utf-8")
    block = re.escape(OV_BEGIN) + r".*?" + re.escape(OV_END) + r"\n"
    text = re.sub(block, "", text, flags=re.DOTALL)
    end = text.rstrip().rfind("}")
    return text[:end].rstrip("\n") + "\n" + overloads(rows) + "}\n"


def plain_words(page: str, name: str) -> str:
    """Give the In plain words paragraph of a function of functions.md."""
    pattern = r"^### " + re.escape(name) + r"\n\n(\*\*In plain words:\*\*.*?)\n\n"
    m = re.search(pattern, page, re.MULTILINE | re.DOTALL)
    if m is None:
        raise SystemExit("no plain words for " + name)
    return m.group(1)


def readme_block(rows: list[Row]) -> str:
    """Give the sections of the README for the Propagate methods."""
    page = PAGES.read_text(encoding="utf-8")
    intro = (
        "Each method takes the values, the standard deviations and a correlation matrix "
        "(`null` for the identity). It gives a `Propagated` with the values, "
        "the standard deviations, the gradient and the warnings."
    )
    out = [BEGIN, "", "## Functions with uncertain inputs", "", intro, ""]
    for name, _ins, extra, _outs in rows:
        method = camel(name) + "Propagate"
        out += [
            f"### `{method}`",
            "",
            plain_words(page, name + "_propagate"),
            "",
            "**Java:**",
            "",
            "```java",
            f"public static Propagated {method}({signature(extra)})",
            "```",
            "",
        ]
    out.append(END)
    return "\n".join(out) + "\n\n"


def readme(rows: list[Row]) -> str:
    """Give the README with the Propagate sections and the shorter omission line."""
    text = README.read_text(encoding="utf-8")
    names = {r[0] + "_propagate" for r in rows}

    def fix(m: re.Match[str]) -> str:
        kept = [n for n in re.split(r",\s*", m.group(1).strip()) if n not in names]
        return "Not in this language: " + ", ".join(kept)

    text = re.sub(r"^Not in this language:(.*)$", fix, text, flags=re.MULTILINE)
    old = re.escape(BEGIN) + r".*?" + re.escape(END) + r"\n\n"
    heading = "## Release notes"
    return re.sub(old, "", text, flags=re.DOTALL).replace(heading, readme_block(rows) + heading, 1)


def main() -> int:
    """Write the files, or compare them with --check."""
    rows = parse()
    new = {JAVA: java(rows), README: readme(rows), PLAIN: plain(rows)}
    bad = 0
    for path, text in new.items():
        if "--check" in sys.argv:
            if not path.exists() or path.read_text(encoding="utf-8") != text:
                print(f"gen_uncertain: {path.relative_to(ROOT)} is out of date", file=sys.stderr)
                bad = 1
        else:
            path.write_text(text, encoding="utf-8")
    return bad


if __name__ == "__main__":
    sys.exit(main())
