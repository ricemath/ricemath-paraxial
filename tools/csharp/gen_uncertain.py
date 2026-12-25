"""Write the C# files for numbers with an uncertainty.

The input is capi/include/ricemath_paraxial_uncertain.h (read with the parser of tools/java).
It writes ParaxialUncertain.cs, Paraxial.Uncertain.cs, tests/UncertainCalls.cs and the
Propagate sections of csharp/README.md. Use --check to compare without writing.
"""

import importlib.util
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
_SPEC = importlib.util.spec_from_file_location("java_gen", ROOT / "tools/java/gen_uncertain.py")
if _SPEC is None or _SPEC.loader is None:
    sys.exit("tools/java/gen_uncertain.py is missing")
java = importlib.util.module_from_spec(_SPEC)
sys.modules["java_gen"] = java
_SPEC.loader.exec_module(java)

SRC = ROOT / "csharp/src"
LOW = SRC / "ParaxialUncertain.cs"
OVER = SRC / "Paraxial.Uncertain.cs"
CALLS = ROOT / "csharp/tests/UncertainCalls.cs"
README = ROOT / "csharp/README.md"
BEGIN = "<!-- propagate sections begin (tools/csharp/gen_uncertain.py) -->"
END = "<!-- propagate sections end -->"
SEPARATE = {"mode_matching_distances", "mirror_spot_radii", "achromat_powers"}
Row = tuple[str, list[str], list[str], list[str]]
SPANS = "ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation"


def pascal(snake: str) -> str:
    """Give the Pascal case form of a snake case name."""
    return "".join(x.capitalize() for x in snake.split("_"))


def lower(snake: str) -> str:
    """Give the lower camel case form of a snake case name."""
    return str(java.camel(snake))


def extra_types(name: str, extra: list[str]) -> list[str]:
    """Give the C# type of each exact integer input, read from the plain method."""
    if not extra:
        return []
    plain = (SRC / "Paraxial.Generated.cs").read_text(encoding="utf-8")
    for line in plain.splitlines():
        text = line.strip()
        if not text.startswith("public static ") or f" {pascal(name)}(" not in text:
            continue
        if "F32" in text or "float" in text:
            continue
        parts = [p.rstrip(") {").strip() for p in text.split(",")]
        kinds = []
        for e in extra:
            found = [p for p in parts if p.endswith(" " + lower(e))]
            kinds.append(found[0].split()[-2] if found else "int")
        return kinds
    sys.exit("no plain method for " + name)


def array(items: list[str]) -> str:
    """Give a C# collection of texts."""
    return "[" + ", ".join('"' + i + '"' for i in items) + "]"


def param(name: str) -> str:
    """Give the C# parameter name of an input name such as ray.height."""
    return lower(name.replace(".", "_"))


def signature(name: str, extra: list[str]) -> str:
    """Give the parameter list of a Propagate method."""
    types = extra_types(name, extra)
    return SPANS + "".join(f", {t} {lower(e)}" for t, e in zip(types, extra, strict=True))


def low(rows: list[Row]) -> str:
    """Give the text of ParaxialUncertain.cs."""
    out = [
        "namespace RiceMath.Paraxial;",
        "",
        "/// <summary>Methods for numbers with an uncertainty, on spans.",
        "/// Made by tools/csharp/gen_uncertain.py.</summary>",
        "public static class ParaxialUncertain",
        "{",
    ]
    for name, ins, extra, outs in rows:
        args = "".join(f", (int){lower(e)}" for e in extra)
        sep = "true" if name in SEPARATE else "false"
        out += [
            f"    /// <summary>Calls <c>rm_paraxial_{name}_propagate</c>.</summary>",
            '    /// <param name="values">The inputs in the order of the plain call.</param>',
            '    /// <param name="stdDevs">One standard deviation for each input.</param>',
            '    /// <param name="correlation">The correlation matrix, or null for the identity.',
            "    /// </param>",
            *[f'    /// <param name="{lower(e)}">An exact integer input.</param>' for e in extra],
            "    /// <returns>The outputs, standard deviations, gradient and warnings.",
            "    /// </returns>",
            f"    public static Propagated {pascal(name)}Propagate({signature(name, extra)})",
            "    {",
            f'        return Propagator.Run("{name}", "{pascal(name)}Propagate", {array(ins)},',
            f"            {array(outs)}, {sep}, values, stdDevs, correlation{args});",
            "    }",
            "",
        ]
    out[-1:] = ["}"]
    return "\n".join(out) + "\n"


def over(rows: list[Row]) -> str:
    """Give the text of Paraxial.Uncertain.cs: the overloads that take Measured."""
    out = ["namespace RiceMath.Paraxial;", "", "public static partial class Paraxial", "{"]
    for name, ins, extra, _outs in rows:
        types = extra_types(name, extra)
        args = ", ".join(f"Measured {param(i)}" for i in ins)
        args += "".join(f", {t} {lower(e)}" for t, e in zip(types, extra, strict=True))
        vals = ", ".join(f"{param(i)}.Value" for i in ins)
        devs = ", ".join(f"{param(i)}.StdDev" for i in ins)
        tail = "".join(f", {lower(e)}" for e in extra)
        out += [
            "    /// <summary>The call with numbers that have an uncertainty, one",
            '    /// <see cref="Measured"/> for each real input, in the order of the plain',
            '    /// method. Use <see cref="Measured.Exact"/> for an exact input. It calls',
            f"    /// <c>ParaxialUncertain.{pascal(name)}Propagate</c>.</summary>",
            "    /// <returns>The outputs, standard deviations, gradient and warnings.",
            "    /// </returns>",
            '    /// <exception cref="ParaxialException">The library rejects the input.',
            "    /// </exception>",
            f"    public static Propagated {pascal(name)}({args})",
            "    {",
            f"        return ParaxialUncertain.{pascal(name)}Propagate([{vals}],",
            f"            [{devs}], null{tail});",
            "    }",
            "",
        ]
    out[-1:] = ["}"]
    return "\n".join(out) + "\n"


def calls(rows: list[Row]) -> str:
    """Give the test helper that calls each Propagate method by its C name."""
    out = [
        "using RiceMath.Paraxial;",
        "",
        "namespace RiceMath.Paraxial.Tests;",
        "",
        "/// <summary>Calls each Propagate method by its C name.",
        "/// Made by tools/csharp/gen_uncertain.py.</summary>",
        "internal static class UncertainCalls",
        "{",
        "    internal static Propagated Call(string function, double[] values, double[] stdDevs,",
        "        double[,]? correlation, int extra) =>",
        "        function switch",
        "        {",
    ]
    for name, _ins, ex, _outs in rows:
        cast = ["(uint)extra" if t == "uint" else "extra" for t in extra_types(name, ex)]
        tail = "".join(", " + c for c in cast)
        method = f"ParaxialUncertain.{pascal(name)}Propagate"
        out.append(f'            "{name}" => {method}(values, stdDevs, correlation{tail}),')
    out += [
        '            _ => throw new ArgumentException("unknown function " + function),',
        "        };",
        "}",
    ]
    return "\n".join(out) + "\n"


def readme(rows: list[Row]) -> str:
    """Give the README with the Propagate sections and the omission line without them."""
    text = README.read_text(encoding="utf-8")
    page = java.PAGES.read_text(encoding="utf-8")
    names = {r[0] + "_propagate" for r in rows}

    def fix(m: re.Match[str]) -> str:
        kept = [n for n in re.split(r",\s*", m.group(1).strip()) if n not in names]
        kept += [r[0] + "_u" for r in rows if r[0] + "_u" not in kept]
        return "Not in this language: " + ", ".join(kept)

    text = re.sub(r"^Not in this language:(.*)$", fix, text, flags=re.MULTILINE)
    out = [
        BEGIN,
        "",
        "## Functions with uncertain inputs",
        "",
        "Each method of `ParaxialUncertain` takes the values and the standard deviations as spans,",
        "and a correlation matrix (`null` for the identity). It gives a `Propagated` with the",
        "values, the standard deviations, the gradient and the warnings.",
        "The overloads of `Paraxial` that take `Measured` call these methods.",
        "",
    ]
    for name, _ins, extra, _outs in rows:
        out += [
            f"### `{pascal(name)}Propagate`",
            "",
            java.plain_words(page, name + "_propagate"),
            "",
            "```csharp",
            f"Propagated {pascal(name)}Propagate({signature(name, extra)})",
            "```",
            "",
        ]
    out.append(END)
    block = "\n".join(out) + "\n\n"
    old = re.escape(BEGIN) + r".*?" + re.escape(END) + r"\n\n"
    cleaned = re.sub(old, "", text, flags=re.DOTALL)
    return cleaned.replace("## Release notes", block + "## Release notes", 1)


def main() -> int:
    """Write the files, or compare them with --check."""
    rows = java.parse()
    new = {LOW: low(rows), OVER: over(rows), CALLS: calls(rows), README: readme(rows)}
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
