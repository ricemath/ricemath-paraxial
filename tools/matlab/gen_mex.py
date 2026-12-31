"""Generate scalar MATLAB bindings from the C header; no external packages."""

import argparse
import difflib
import re
from collections.abc import Callable
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DEST = ROOT / "matlab/generated"
COPYRIGHT = "% Copyright (c) 2026 Kevin J. Rice\n"

SYSTEM_MATRIX = """function [result, err] = system_matrix(elements)
% SYSTEM_MATRIX Multiply ray matrices in the order that the light meets them.
% Usage: result = ricemath.paraxial.system_matrix(elements)
% Inputs: struct with real vectors a, b, c, d of one length (empty is the identity).
% Outputs: struct with scalar a, b, c, d; single when an input is single.
% Errors: ricemath:paraxial:<kind>, with the C field and reason.
""" + COPYRIGHT + """    assert(isstruct(elements) && isscalar(elements), ...
           'ricemath:paraxial:invalid_input', 'Expected a scalar struct');
    names = {'a', 'b', 'c', 'd'};
    count = -1;
    narrow = false;
    columns = cell(1, 4);
    for k = 1:4
        assert(isfield(elements, names{k}), ...
               'ricemath:paraxial:invalid_input', 'Missing field: %s', names{k});
        value = elements.(names{k});
        assert((isa(value, 'double') || isa(value, 'single')) && ...
               isreal(value) && ~issparse(value) && (isvector(value) || isempty(value)), ...
               'ricemath:paraxial:invalid_input', 'Expected a real vector: %s', names{k});
        narrow = narrow || isa(value, 'single');
        columns{k} = double(value(:));
        assert(count < 0 || count == numel(value), ...
               'ricemath:paraxial:invalid_input', 'Fields differ in length');
        count = numel(value);
    end
    [data, err] = ricemath_paraxial_mex('system_matrix', [columns{:}], narrow);
    if ~isempty(err)
        result = [];
        if nargout < 2
            error(['ricemath:paraxial:' err.kind_name], '%s', err.message);
        end
        return
    end
    result = struct();
    for k = 1:4
        result.(names{k}) = data(k);
        if narrow
            result.(names{k}) = single(data(k));
        end
    end
end
"""


SYSTEM_SEIDEL = """function [result, err] = system_seidel(curvatures, indices, gaps, ...
                                 marginal, chief)
% SYSTEM_SEIDEL Add the five Seidel sums of all surfaces of a system.
% Usage: result = ricemath.paraxial.system_seidel(curvatures, indices, gaps, marginal, chief)
% Inputs: real vectors curvatures, indices and gaps (one number per entry, any length);
% marginal and chief are structs with scalar height and slope.
% Outputs: struct with scalar spherical, coma, astigmatism, petzval, distortion;
% single when an input is single.
% Errors: ricemath:paraxial:<kind>, with the C field and reason.
""" + COPYRIGHT + """    lists = {curvatures, indices, gaps};
    names = {'curvatures', 'indices', 'gaps'};
    narrow = false;
    flat = cell(1, 3);
    for k = 1:3
        value = lists{k};
        assert((isa(value, 'double') || isa(value, 'single')) && ...
               isreal(value) && ~issparse(value) && (isvector(value) || isempty(value)), ...
               'ricemath:paraxial:invalid_input', 'Expected a real vector: %s', names{k});
        narrow = narrow || isa(value, 'single');
        flat{k} = double(value(:)).';
    end
    rays = zeros(1, 4);
    given = {marginal, chief};
    for k = 1:2
        ray = given{k};
        assert(isstruct(ray) && isscalar(ray) && isfield(ray, 'height') ...
               && isfield(ray, 'slope'), ...
               'ricemath:paraxial:invalid_input', 'Expected a struct with height and slope');
        assert((isa(ray.height, 'double') || isa(ray.height, 'single')) && ...
               (isa(ray.slope, 'double') || isa(ray.slope, 'single')) && ...
               isreal(ray.height) && isreal(ray.slope) && isscalar(ray.height) && ...
               isscalar(ray.slope), ...
               'ricemath:paraxial:invalid_input', 'Expected real scalar height and slope');
        narrow = narrow || isa(ray.height, 'single') || isa(ray.slope, 'single');
        rays(2 * k - 1:2 * k) = double([ray.height, ray.slope]);
    end
    row = [cellfun(@numel, flat), flat{:}, rays];
    [data, err] = ricemath_paraxial_mex('system_seidel', row, narrow);
    if ~isempty(err)
        result = [];
        if nargout < 2
            error(['ricemath:paraxial:' err.kind_name], '%s', err.message);
        end
        return
    end
    fields = {'spherical', 'coma', 'astigmatism', 'petzval', 'distortion'};
    result = struct();
    for k = 1:5
        result.(fields{k}) = data(k);
        if narrow
            result.(fields{k}) = single(data(k));
        end
    end
end
"""


def parse_argument(argument: str) -> tuple[str, str]:
    """Parse a C argument, rejecting unsupported declarations."""
    match = re.fullmatch(r"(.+?)[ *]+(\w+)", argument.strip())
    if match is None:
        raise ValueError(argument)
    return match.group(1), match.group(2)


def struct_table(header: str) -> dict[str, list[str]]:
    """Map each double-only C struct name to its field names."""
    return {name: re.findall(r"double (\w+);", body) for name, body in re.findall(
        r"typedef struct (\w+) \{([^}]+)\}", header) if "_f32" not in name}


def cell(values: list[str]) -> str:
    """Format a MATLAB cell array of names."""
    return "{" + ", ".join("'" + v + "'" for v in values) + "}"


def adapter(
    name: str, suffix: str, inputs: list, outputs: list, fields: Callable[[str], list[str]],
) -> str:
    """Return the C adapter of one function for one precision."""
    scalar = "float" if suffix else "double"
    lines, calls, offset = [], [], 0
    for t, n in inputs:
        base = t.removeprefix("const ")
        size = len(fields(t)) or 1
        values = [f"{'(float)' if suffix else ''}input[{offset + j}]" for j in range(size)]
        whole = base in ("uint32_t", "int32_t")
        ctype = base if whole else scalar if base == "double" else base + suffix
        if whole:
            value = f"({base})input[{offset}]"
        else:
            value = values[0] if base == "double" else "{" + ", ".join(values) + "}"
        lines.append(f"    const {ctype} {n} = {value};")
        calls.append(n if base == "double" or whole else "&" + n)
        offset += size
    for t, n in outputs:
        lines.append(f"    {scalar if t == 'double' else t + suffix} {n};")
        calls.append("&" + n)
    lines.append(f"    const int32_t status = rm_paraxial_{name}{suffix}("
                 + ", ".join([*calls, "detail"]) + ");")
    expressions = [n + "." + f if fields(t) else n
                   for t, n in outputs for f in (fields(t) or [""])]
    lines.extend(f"        output[{j}] = {'(double)' if suffix else ''}{e};"
                 for j, e in enumerate(expressions))
    lines.insert(len(lines) - len(expressions), "    if (status == 0) {")
    lines.extend(["    }", "    return status;", "}"])
    return (f"static int32_t call_{name}{suffix}(const double *input, "
            "double *output, rm_paraxial_error_detail *detail) {\n" + "\n".join(lines))


def labels_of(inputs: list, input_fields: list) -> list[str]:
    """Return the flat input names used in measured warnings, in argument order."""
    return [f for (_, n), fs in zip(inputs, input_fields, strict=True) for f in (fs or [n])]


def measured_out_table(uncertain: str) -> dict[str, list[str]]:
    """Map each measured output struct to its field names."""
    return {n: re.findall(r"rm_measured_out (\w+);", b) for n, b in re.findall(
        r"typedef struct (rm_paraxial_measured_out_\w+) \{([^}]+)\}", uncertain)}


def propagate_adapter(name: str, signature: str, outs: dict[str, list[str]]) -> str | None:
    """Return the C adapter of the measured call, or None when it is not bound."""
    if re.search(r"int32_t \w+,", signature.partition("rm_paraxial_error_detail")[0]):
        return None
    pointers = re.findall(
        r"(rm_paraxial_measured_out_\w+|rm_measured_out) \*(out\w*),", signature)
    if not pointers:
        return None
    if len(pointers) > 1:
        # Several plain outputs: one measured result each, in the order of the C arguments.
        reads = []
        for j, (_, member) in enumerate(pointers):
            reads += [f"        output[{3 * j}] = {member}.value;",
                      f"        output[{3 * j + 1}] = {member}.std_dev;",
                      f"        output[{3 * j + 2}] = (double){member}.note;"]
        declarations = "".join(f"    rm_measured_out {m};\n" for _, m in pointers)
        call = ", ".join("&" + m for _, m in pointers)
        return (f"static int32_t measured_{name}(const double *values, const double *std_dev, "
                "double *output, double *gradient, rm_paraxial_error_detail *detail) {\n"
                + declarations
                + f"    const int32_t status = rm_paraxial_{name}_propagate(values, std_dev, "
                f"NULL, {call}, gradient, detail);\n    if (status == 0) {{\n"
                + "\n".join(reads) + "\n    }\n    return status;\n}")
    kind = re.search(r"(rm_paraxial_measured_out_\w+|rm_measured_out) \*out,", signature)
    if kind is None:
        return None
    reads = []
    for j, f in enumerate(outs.get(kind.group(1), [""])):
        member = "result." + f + "." if f else "result."
        reads += [f"        output[{3 * j}] = {member}value;",
                  f"        output[{3 * j + 1}] = {member}std_dev;",
                  f"        output[{3 * j + 2}] = (double){member}note;"]
    return (f"static int32_t measured_{name}(const double *values, const double *std_dev, "
            "double *output, double *gradient, rm_paraxial_error_detail *detail) {\n"
            f"    {kind.group(1)} result;\n"
            f"    const int32_t status = rm_paraxial_{name}_propagate(values, std_dev, NULL, "
            "&result, gradient, detail);\n    if (status == 0) {\n"
            + "\n".join(reads) + "\n    }\n    return status;\n}")


def wrapper(name: str, inputs: list, input_fields: list, output_fields: list) -> str:
    """Return the MATLAB wrapper text of one function."""
    metadata = "{" + ", ".join(cell(f) for f in input_fields) + "}"
    usage = ", ".join(n for _, n in inputs)
    return (
        f"function [result, err] = {name}(varargin)\n"
        f"% {name.upper()} C library {name}.\n"
        f"% Usage: result = ricemath.paraxial.{name}({usage})\n"
        "% Inputs: real single/double arrays or structs with C field names.\n"
        "% Lengths share units; curvature is inverse length; angles are radians.\n"
        "% Indices, magnification and matrix a,d are dimensionless.\n"
        "% Outputs: numeric array or struct retaining C field names and input shape.\n"
        "% A scalar struct with value and std_dev is a measured input; the result then holds\n"
        "% value, std_dev and gradient (see docs/matlab.md).\n"
        "% Errors: ricemath:paraxial:<kind>, with the C field and reason.\n" + COPYRIGHT
        + f"    [result, err] = ricemath_paraxial_call('{name}', ...\n"
        + f"        {metadata}, ...\n"
        + f"        {cell(output_fields)}, ...\n"
        + f"        {cell(labels_of(inputs, input_fields))}, ...\n"
        + "        nargout, varargin{:});\nend\n")


def bind(name: str, signature: str, structs: dict,
         measured: str | None = None) -> tuple[list[str], str, str]:
    """Return adapters, table entry and wrapper text of one scalar function."""
    def fields(t: str) -> list[str]:
        return structs.get(t.removeprefix("const "), [])
    args = [parse_argument(argument) for argument in signature.split(",")]
    inputs = [(t, n) for t, n in args if n != "detail" and not n.startswith("out")]
    outputs = [(t, n) for t, n in args if n.startswith("out")]
    input_fields = [fields(t) for t, _ in inputs]
    output_fields = [f for t, n in outputs for f in (fields(t) or [n])]
    output_fields = [] if len(outputs) == 1 and outputs[0][0] == "double" else output_fields
    count_in = sum(len(f) or 1 for f in input_fields)
    count_out = sum(len(fields(t)) or 1 for t, _ in outputs)
    adapters = [adapter(name, s, inputs, outputs, fields) for s in ("", "_f32")]
    if measured:
        adapters.append(measured)
    prop = f"measured_{name}" if measured else "NULL"
    entry = f'    {{"{name}", {count_in}, {count_out}, call_{name}, call_{name}_f32, {prop}}}'
    return adapters, entry, wrapper(name, inputs, input_fields, output_fields)


def generate() -> tuple[dict[str, str], list[str]]:
    """Return deterministic generated paths, text and skipped function names."""
    header = (ROOT / "capi/include/ricemath_paraxial.h").read_text()
    structs = struct_table(header)
    uncertain = (ROOT / "capi/include/ricemath_paraxial_uncertain.h").read_text()
    outs = measured_out_table(uncertain)
    propagate = dict(re.findall(r"int32_t rm_paraxial_(\w+)_propagate\(([^;]+)\);", uncertain))
    files = {"miss_hit.cfg": "enable: false\n"}
    adapters, entries, skipped = [], [], []
    for name, signature in re.findall(r"int32_t rm_paraxial_(\w+)\(([^;]+)\);", header):
        if name.endswith(("_ratio", "_i64")):
            continue  # The forms of this language come with its own task.
        if name.endswith("_f32") or name == "error_kind":
            continue
        if name == "system_matrix":
            files["+ricemath/+paraxial/system_matrix.m"] = SYSTEM_MATRIX
        elif name == "system_seidel":
            files["+ricemath/+paraxial/system_seidel.m"] = SYSTEM_SEIDEL
        elif "size_t" in signature or "callback" in signature:
            skipped.append(name)
        else:
            extra = propagate_adapter(name, propagate[name], outs) if name in propagate else None
            more, entry, text = bind(name, signature, structs, extra)
            adapters += more
            entries.append(entry)
            files[f"+ricemath/+paraxial/{name}.m"] = text
    files["+ricemath/+paraxial/version.m"] = (
        "function result = version()\n% VERSION Return the core library version.\n" + COPYRIGHT
        + "    result = ricemath_paraxial_mex('version');\nend\n")
    files["ricemath_paraxial_mex_table.h"] = (
        "/* Generated by tools/matlab/gen_mex.py; do not edit. */\n" + "\n".join(adapters)
        + "\nstatic const binding bindings[] = {\n" + ",\n".join(entries) + "\n};\n")
    return files, skipped


def main() -> None:
    """Write generated files or check every generated path without mutation."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--list", action="store_true")
    parser.add_argument("--list-skipped", action="store_true")
    options = parser.parse_args()
    files, skipped = generate()
    if options.list or options.list_skipped:
        print("\n".join(skipped if options.list_skipped else sorted(
            Path(p).stem for p in files if p.endswith(".m"))))
        return
    existing = {str(p.relative_to(DEST)) for p in DEST.rglob("*") if p.is_file()}
    failed = False
    for name in sorted(set(files) | existing):
        path = DEST / name
        before = path.read_text() if path.exists() else ""
        after = files.get(name, "")
        if options.check:
            if before != after or name not in files:
                print("".join(difflib.unified_diff(
                    before.splitlines(keepends=True), after.splitlines(keepends=True),
                                                 fromfile=name, tofile=name + " (generated)")))
                failed = True
        elif name in files:
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(after)
        else:
            path.unlink()
    if failed:
        raise SystemExit(1)


if __name__ == "__main__":
    main()
