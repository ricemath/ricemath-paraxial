# Copyright (c) 2026 Kevin J. Rice
"""Measured inputs for the existing functions, through the C ``_propagate`` entry points.

A measured value is any object with ``nominal`` and ``std_dev`` that supports ``+``, ``-`` and
multiplication by a float; no uncertainty package is imported. The module is reached only after
the plain call rejected an argument, so plain calls never look up these attributes.
"""

import ctypes as ct
import warnings
from typing import Any
from dataclasses import field, make_dataclass
from itertools import chain

from ._errors import NearLimitWarning, NoValueError, check
from ._native import FIELDS, LIB, MEASURED_OUT, PUBLIC_TYPES, Detail

NEAR_LIMIT, UNAVAILABLE = 1, 2
NO_VALUE_STATUS = 2
RESULT_TYPES = {
    kind: make_dataclass(
        "Measured" + kind,
        [("unavailable", dict, field(default_factory=dict))],
        bases=(cls,),
        frozen=True,
    )
    for kind, cls in PUBLIC_TYPES.items()
}


# A tuple subclass cannot hold a non-empty ``__slots__``, and the instance needs an
# ``unavailable`` attribute: the type is made here, with an instance dict, not by a class statement.
MeasuredTuple = type(
    "MeasuredTuple",
    (tuple,),
    {
        "__doc__": (
            "Results of a function with several outputs; ``unavailable`` maps an index to its"
            " reason."
        ),
        "__module__": __name__,
        "__annotations__": {"unavailable": "dict[int, str]"},
    },
)


def is_measured(value: object) -> bool:
    """Tell whether ``value`` offers ``nominal`` and ``std_dev``; called after a plain rejection."""
    return hasattr(value, "nominal") and hasattr(value, "std_dev")


def flatten(
    inputs: list[list[str]], arguments: dict[str, object]
) -> tuple[list[object], list[str]]:
    """List the scalar inputs in the plain order of the C call, with their input names."""
    flat, names = [], []
    for parameter, kind in inputs:
        if kind == "size":
            continue
        value = arguments[parameter]
        if kind in {"f", "u", "i"}:
            flat.append(value)
            names.append(parameter)
            continue
        fields = FIELDS[kind].split()
        if isinstance(value, PUBLIC_TYPES[kind]):
            parts = [getattr(value, n) for n in fields]
        else:
            parts = list(value)  # pyright: ignore[reportArgumentType]
        flat.extend(parts)
        names.extend(f"{parameter}.{n}" for n in fields)
    return flat, names


def reject_batch(batch: object) -> None:
    """Raise a clear type error when an element of a batch is a measured number."""
    try:
        items = list(batch)  # pyright: ignore[reportArgumentType]
    except TypeError:
        return
    for item in items:
        parts = [getattr(item, f, None) for f in FIELDS["RayMatrix"].split()]
        if any(is_measured(p) for p in parts) or is_measured(item):
            msg = "elements: a batch takes plain numbers; an uncertain number is not accepted"
            raise TypeError(msg)


def correlation(values: list[object], std: list[float]) -> list[float] | None:
    """Build the row-major correlation matrix the callers can state, or ``None`` for identity."""
    n = len(values)
    matrix = [[1.0 if i == j else 0.0 for j in range(n)] for i in range(n)]
    known = False
    for i in range(n):
        for j in range(i + 1, n):
            a, b = values[i], values[j]
            if (
                std[i] <= 0.0
                or std[j] <= 0.0
                or not (is_measured(a) and is_measured(b))
            ):
                continue
            if a is b:
                r = 1.0
            elif callable(getattr(a, "correlation", None)):
                r = a.correlation(b)  # pyright: ignore[reportAttributeAccessIssue]
            elif callable(getattr(a, "covariance", None)):
                r = a.covariance(b) / (std[i] * std[j])  # pyright: ignore[reportAttributeAccessIssue]
            else:
                continue
            known = known or r != 0.0
            matrix[i][j] = matrix[j][i] = float(r)
    return list(chain.from_iterable(matrix)) if known else None


def count_of(output: type) -> int:
    """Return the number of measured fields that one C output holds."""
    kind = output.__name__.removesuffix("_f32")
    return len(PUBLIC_TYPES[kind].__dataclass_fields__) if kind in PUBLIC_TYPES else 1


def propagate(
    name: str,
    suffix: str,
    outputs: list[type],
    flat: list[object],
    names: list[str],
) -> object:
    """Run ``rm_paraxial_<name>_propagate`` and rebuild each output with the caller's arithmetic."""
    scalar = ct.c_float if suffix else ct.c_double
    n = len(flat)
    measured = [is_measured(v) for v in flat]
    x = [v.nominal if m else v for v, m in zip(flat, measured, strict=True)]  # pyright: ignore[reportAttributeAccessIssue]
    s = [v.std_dev if m else 0.0 for v, m in zip(flat, measured, strict=True)]  # pyright: ignore[reportAttributeAccessIssue]
    corr = correlation(flat, [float(d) for d in s])
    counts = [count_of(o) for o in outputs]
    buffers = [(MEASURED_OUT[suffix] * k)() for k in counts]  # pyright: ignore[reportOperatorIssue]
    total = sum(counts)
    gradient = (scalar * (n * total))()
    detail = Detail()
    status = getattr(LIB, "rm_paraxial_" + name + "_propagate")(
        (scalar * n)(*x),
        (scalar * n)(*s),
        None if corr is None else (scalar * (n * n))(*corr),
        *buffers,
        gradient,
        ct.byref(detail),
    )
    check(status, detail)
    cells, reasons, near = [], {}, []
    for j, cell in enumerate(chain.from_iterable(buffers)):
        text = LIB.rm_paraxial_note_text(cell.note).decode()
        position = (cell.note >> 8) - 1
        label = names[position] if 0 <= position < n else "input"
        if cell.note & 255 == UNAVAILABLE:
            cells.append(None)
            reasons[j] = text + " (" + label + ")"
            continue
        if cell.note & 255 == NEAR_LIMIT and label not in near:
            near.append(label)
        row = gradient[j * n : (j + 1) * n]
        # Caller arithmetic: value + sum(g[i] * (x[i] - x[i].nominal)) keeps shared inputs linked.
        terms = [
            g * (v - v.nominal)  # pyright: ignore[reportAttributeAccessIssue]
            for g, v, m in zip(row, flat, measured, strict=True)
            if m
        ]
        cells.append(cell.value + sum(terms[1:], terms[0]))
    if len(reasons) == total:
        text = "; ".join(reasons.values())[:127]
        raise NoValueError(NO_VALUE_STATUS, Detail(field=b"", reason=text.encode()))
    for label in near:
        warnings.warn(NearLimitWarning("near_limit: input " + label), stacklevel=4)
    return shape(outputs, counts, cells, reasons)


def shape(
    outputs: list[type],
    counts: list[int],
    cells: list[object],
    reasons: dict[int, str],
) -> object:
    """Return a float-like, a record with ``unavailable``, or a tuple like the plain call."""
    values, at = [], 0
    for out, k in zip(outputs, counts, strict=True):
        kind = out.__name__.removesuffix("_f32")
        if kind in PUBLIC_TYPES:
            names = list(PUBLIC_TYPES[kind].__dataclass_fields__)
            lost = {names[j - at]: r for j, r in reasons.items() if at <= j < at + k}
            values.append(RESULT_TYPES[kind](*cells[at : at + k], unavailable=lost))
        else:
            values.append(cells[at])
        at += k
    if len(values) == 1:
        return values[0]
    result: Any = MeasuredTuple(values)
    result.unavailable = reasons.copy()
    return result
