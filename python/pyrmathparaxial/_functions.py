# Copyright (c) 2026 Kevin J. Rice
"""Public functions generated from the explicit native prototype table."""

import ctypes as ct
import inspect
from collections.abc import Callable, Sequence
from dataclasses import astuple

from ._errors import check
from ._native import FIELDS, LIB, PROTOTYPES, PUBLIC_TYPES, STRUCTS, Detail
from ._native import FUNCTIONS as NATIVE_FUNCTIONS
from ._uncertain import flatten, is_measured, propagate, reject_batch

# Core functions without C exports; deliberately not synthesized in Python.
SKIPPED = [
    "rayleigh_range_m2",
    "divergence_half_angle_m2",
    "gouy_phase_hermite_gauss",
    "gouy_phase_laguerre_gauss",
    "achromat_powers",
    "matrix_power",
    "system_seidel",
]


PROPAGATE = {n for n in NATIVE_FUNCTIONS if n + "_propagate" in PROTOTYPES}


def elements(
    value: object, native: type[ct.Structure], item: str
) -> ct.Array[ct.Structure]:
    """Read matrices from a C-contiguous buffer of ``item`` or bytes, or from a sequence."""
    try:
        view = memoryview(value)  # pyright: ignore[reportArgumentType]
    except TypeError:
        values = list(value)  # pyright: ignore[reportArgumentType]
        return (native * len(values))(*(native(*astuple(v)) for v in values))
    if not view.c_contiguous:
        msg = "elements: the buffer must be C-contiguous"
        raise TypeError(msg)
    if view.format not in {item, "B"}:
        msg = f"elements: the buffer item type must be '{item}' or 'B', not \"{view.format}\""
        raise TypeError(msg)
    data = view.tobytes()
    if len(data) % ct.sizeof(native):
        msg = "elements: the buffer size must be a multiple of four items"
        raise ValueError(msg)
    return (native * (len(data) // ct.sizeof(native))).from_buffer_copy(data)


def annotation_of(name: str, kind: str) -> object:
    """Return the public annotation of one argument."""
    if kind == "f":
        return float
    if kind in {"u", "i"}:
        return int
    return Sequence[PUBLIC_TYPES[kind]] if name == "elements" else PUBLIC_TYPES[kind]


def signature_of(name: str) -> inspect.Signature:
    """Build the exact public signature of one function."""
    inputs, outputs, _ = NATIVE_FUNCTIONS[name]
    params = [
        inspect.Parameter(
            n, inspect.Parameter.POSITIONAL_OR_KEYWORD, annotation=annotation_of(n, k)
        )
        for n, k in inputs
        if k != "size"
    ]
    if len(outputs) == 1:
        returns = PUBLIC_TYPES.get(outputs[0].__name__.removesuffix("_f32"), float)
    else:
        returns = tuple[float, float]
    return inspect.Signature(params, return_annotation=returns)


def plain(
    inputs: list, outputs: list, suffix: str, name: str, bound: inspect.BoundArguments
) -> object:
    converted = []
    for parameter, kind in inputs:
        if kind == "size":
            converted.append(len(converted[-1]))
            continue
        value = bound.arguments[parameter]
        if kind not in {"f", "u", "i", "size"}:
            native = STRUCTS[kind, suffix]
            if parameter == "elements":
                value = elements(value, native, "f" if suffix else "d")
            else:
                names = FIELDS[kind].split()
                is_plain = isinstance(value, PUBLIC_TYPES[kind])
                value = native(
                    *([getattr(value, n) for n in names] if is_plain else value)
                )
        converted.append(value)
    result, detail = [t() for t in outputs], Detail()
    check(
        getattr(LIB, "rm_paraxial_" + name)(
            *converted,
            *(ct.byref(v) for v in result),
            ct.byref(detail),
        ),
        detail,
    )
    values = []
    for value in result:
        cls = PUBLIC_TYPES.get(type(value).__name__.removesuffix("_f32"))
        values.append(
            cls(*(getattr(value, f) for f in cls.__dataclass_fields__))
            if cls
            else value.value,
        )
    return values[0] if len(values) == 1 else tuple(values)


def factory(name: str) -> Callable[..., object]:
    """Build one checked callable with the exact public argument names."""
    inputs, outputs, suffix = NATIVE_FUNCTIONS[name]
    signature = signature_of(name)

    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        try:
            return plain(inputs, outputs, suffix, name, bound)
        except (ct.ArgumentError, TypeError):
            # Only a rejected argument leads here; look for measured inputs now.
            if "elements" in bound.arguments:
                reject_batch(bound.arguments["elements"])
                raise
            if name not in PROPAGATE:
                raise
            flat, names = flatten(inputs, bound.arguments)
            if not any(is_measured(v) for v in flat):
                raise
            return propagate(name, suffix, outputs, flat, names)

    metadata = {
        "__name__": name,
        "__doc__": f"Call {name}; lengths share units; angles are radians.",
        "__signature__": signature,
        "__annotations__": {
            **{p.name: p.annotation for p in signature.parameters.values()},
            "return": signature.return_annotation,
        },
    }
    for attribute, value in metadata.items():
        setattr(call, attribute, value)  # inspect and help() read these attributes.
    return call


FUNCTIONS = {name: factory(name) for name in NATIVE_FUNCTIONS}
