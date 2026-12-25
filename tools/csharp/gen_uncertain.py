"""Write ParaxialUncertain.cs and Paraxial.Uncertain.cs for the C# binding.

The input is capi/include/ricemath_paraxial_uncertain.h (read with the parser of tools/java).
Use --check to compare without writing.
"""

import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "tools" / "java"))
import gen_uncertain as java  # noqa: E402

SRC = ROOT / "csharp/src"
LOW = SRC / "ParaxialUncertain.cs"
OVER = SRC / "Paraxial.Uncertain.cs"
CALLS = ROOT / "csharp/tests/UncertainCalls.cs"
SEPARATE = {"mode_matching_distances", "mirror_spot_radii", "achromat_powers"}
Row = java.Row


def pascal(snake: str) -> str:
    """Give the Pascal case form of a snake case name."""
    return "".join(x.capitalize() for x in snake.split("_"))


def lower(snake: str) -> str:
    """Give the lower camel case form of a snake case name."""
    return java.camel(snake)


def extra_types(name: str, extra: list[str]) -> list[str]:
    """Give the C# type of each exact integer input, read from the plain method."""
    if not extra:
        return []
    plain = (SRC / "Paraxial.Generated.cs").read_text(encoding="utf-8")
    head = f"public static "
    for line in plain.splitlines():
        if f" {pascal(name)}(" in line and line.strip().startswith(head) and "F32" not in line and "float" not in line:
            kinds = []
            for e in extra:
                part = [p.rstrip(") {").strip() for p in line.split(",") if p.rstrip(") {").endswith(" " + lower(e))]
                kinds.append(part[0].split()[-2] if part else "int")
            return kinds
    raise SystemExit("no plain method for " + name)


def array(items: list[str]) -> str:
    """Give a C# array of texts."""
    return "[" + ", ".join(f'"{i}"' for i in items) + "]"


def param(name: str) -> str:
    """Give the C# parameter name of an input name such as ray.height."""
    return lower(name.replace(".", "_"))


def low(rows: list[Row]) -> str:
    """Give the text of ParaxialUncertain.cs."""
    out = [
        "namespace RiceMath.Paraxial;",
        "",
        "/// <summary>Methods for numbers with an uncertainty, on spans. Made by tools/csharp/gen_uncertain.py.</summary>",
        "public static class ParaxialUncertain",
        "{",
    ]
    for name, ins, extra, outs in rows:
        types = extra_types(name, extra)
        sig = "".join(f", {t} {lower(e)}" for t, e in zip(types, extra))
        args = "".join(f", (int){lower(e)}" for e in extra)
        out += [
            f"    /// <summary>Calls <c>rm_paraxial_{name}_propagate</c>.</summary>",
            "    /// <param name=\"values\">The inputs in the order of the plain call.</param>",
            "    /// <param name=\"stdDevs\">One standard deviation for each input.</param>",
            "    /// <param name=\"correlation\">The correlation matrix, or null for the identity.</param>",
            *[f"    /// <param name=\"{lower(e)}\">An exact integer input.</param>" for e in extra],
            "    /// <returns>The outputs with standard deviations, the gradient and the warnings.</returns>",
            f"    public static Propagated {pascal(name)}Propagate(ReadOnlySpan<double> values, ReadOnlySpan<double> stdDevs, double[,]? correlation{sig})",
            "    {",
            f'        return Propagator.Run("{name}", "{pascal(name)}Propagate", {array(ins)},',
            f"            {array(outs)}, {'true' if name in SEPARATE else 'false'}, values, stdDevs, correlation{args});",
            "    }",
            "",
        ]
    out[-1:] = ["}"]
    return "\n".join(out) + "\n"


def over(rows: list[Row]) -> str:
    """Give the text of Paraxial.Uncertain.cs: the overloads that take Measured."""
    out = [
        "namespace RiceMath.Paraxial;",
        "",
        "public static partial class Paraxial",
        "{",
    ]
    for name, ins, extra, _outs in rows:
        types = extra_types(name, extra)
        args = ", ".join(f"Measured {param(i)}" for i in ins)
        args += "".join(f", {t} {lower(e)}" for t, e in zip(types, extra))
        vals = ", ".join(f"{param(i)}.Value" for i in ins)
        devs = ", ".join(f"{param(i)}.StdDev" for i in ins)
        tail = "".join(f", {lower(e)}" for e in extra)
        out += [
            f"    /// <summary>Calls <c>ParaxialUncertain.{pascal(name)}Propagate</c> through the plain name, with numbers that have an uncertainty, in the order of the plain method. Use <see cref=\"Measured.Exact\"/> for an exact input.</summary>",
            "    /// <returns>The outputs with standard deviations, the gradient and the warnings.</returns>",
            "    /// <exception cref=\"ParaxialException\">The library rejects the input.</exception>",
            f"    public static Propagated {pascal(name)}({args})",
            "    {",
            f"        return ParaxialUncertain.{pascal(name)}Propagate([{vals}], [{devs}], null{tail});",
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
        "/// <summary>Calls each Propagate method by its C name. Made by tools/csharp/gen_uncertain.py.</summary>",
        "internal static class UncertainCalls",
        "{",
        "    internal static Propagated Call(string function, double[] values, double[] stdDevs, double[,]? correlation, int extra) =>",
        "        function switch",
        "        {",
    ]
    for name, _ins, ex, _outs in rows:
        tail = "".join(", " + ("(uint)extra" if t == "uint" else "extra") for t in extra_types(name, ex))
        out.append(f'            "{name}" => ParaxialUncertain.{pascal(name)}Propagate(values, stdDevs, correlation{tail}),')
    out += ['            _ => throw new ArgumentException("unknown function " + function),', "        };", "", "    internal static readonly string[] Names =", "    [", *[f'        "{r[0]}",' for r in rows], "    ];", "}"]
    return "\n".join(out) + "\n"


def main() -> int:
    """Write the files, or compare them with --check."""
    rows = java.parse()
    new = {LOW: low(rows), OVER: over(rows), CALLS: calls(rows)}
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
