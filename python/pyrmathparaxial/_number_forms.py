# Copyright (c) 2026 Kevin J. Rice
"""Select native number forms without importing optional numeric packages."""

import ctypes as ct
import inspect
import sys
from collections.abc import Callable, Sequence
from fractions import Fraction
from functools import wraps
from importlib import import_module

from ._number_forms_generated import FORMS


class Ratio(ct.Structure):
    """The caller-owned C ratio, with signed 64-bit numerator and denominator."""

    _fields_ = [("num", ct.c_int64), ("den", ct.c_int64)]


def checked_float(value: int | Fraction) -> float:
    """Reject integers that binary64 cannot represent exactly before conversion."""
    try:
        result = float(value)
    except OverflowError as error:
        msg = "number is outside the exact binary64 range"
        raise ValueError(msg) from error
    if isinstance(value, int) and (not result.is_integer() or int(result) != value):
        msg = "integer has no exact binary64 representation"
        raise ValueError(msg)
    return result


def ratio_call(name: str, arguments: dict, public: dict) -> object:
    """Call the generated C ratio export with checked native storage."""
    _native = import_module("._native", __package__)

    inputs, output_kinds, mode, _ = FORMS[name]
    converted, ctypes = [], []
    for parameter, kind in inputs:
        value = arguments[parameter]
        if kind == "f":
            fraction = Fraction(value)
            if mode != "exact":
                checked_float(value)
            if not -(2**63) <= fraction.numerator < 2**63 or not 0 < fraction.denominator < 2**63:
                msg = "ratio is outside the signed 64-bit C representation"
                raise ValueError(msg)
            converted.append(Ratio(fraction.numerator, fraction.denominator))
            ctypes.append(Ratio)
        elif kind in {"i", "u"}:
            converted.append(value)
            ctypes.append(ct.c_int32 if kind == "i" else ct.c_uint32)
        else:
            native = _native.STRUCTS[kind, ""]
            fields = _native.FIELDS[kind].split()
            values = [getattr(value, f) for f in fields] if hasattr(value, fields[0]) else value
            converted.append(native(*values))
            ctypes.append(ct.POINTER(native))
    outputs = [
        Ratio()
        if mode == "exact"
        else ct.c_double()
        if kind == "f"
        else _native.STRUCTS[kind, ""]()
        for kind in output_kinds
    ]
    function = getattr(_native.LIB, "rm_paraxial_" + name + "_ratio")
    function.restype = ct.c_int32
    function.argtypes = [
        *ctypes,
        *(ct.POINTER(type(v)) for v in outputs),
        ct.POINTER(_native.Detail),
    ]
    detail = _native.Detail()
    status = function(*converted, *(ct.byref(v) for v in outputs), ct.byref(detail))
    if status:
        error = public[
            {1: "InvalidInputError", 2: "NoValueError"}.get(status & 255, "UnknownError")
        ]
        raise error(status, detail)
    results = [
        Fraction(value.num, value.den)
        if isinstance(value, Ratio)
        else value.value
        if kind == "f"
        else public[kind](*(getattr(value, f) for f in _native.FIELDS[kind].split()))
        for value, kind in zip(outputs, output_kinds, strict=True)
    ]
    return results[0] if len(results) == 1 else tuple(results)


def check_single(values: list) -> None:
    """Refuse f32 overflow and inexact integers before calling either backend."""
    for value in values:
        if isinstance(value, (int, Fraction)):
            checked_float(value)


def convert_mixed(bound: inspect.BoundArguments, names: list, values: list) -> None:
    """Use binary64 for mixed real arguments after checking integer precision."""
    for parameter, value in zip(names, values, strict=True):
        if isinstance(value, (int, Fraction)):
            bound.arguments[parameter] = checked_float(value)


def argument_type(name: str, kind: str, public: dict) -> object:
    """Preserve record and sequence annotations used by package integrations."""
    if kind == "f":
        return float
    if kind in {"i", "u"}:
        return int
    return Sequence[public[kind]] if name == "elements" else public[kind]


def factory(name: str, public: dict, *, single: bool = False) -> Callable:
    """Build one dispatch wrapper while retaining the existing signature and plain backend."""
    inputs, _, mode, has_f32 = FORMS[name]
    original = public[name + ("_f32" if single else "")]
    parameters = [n for n, k in inputs if k != "size"]
    signature = inspect.Signature(
        [inspect.Parameter(n, inspect.Parameter.POSITIONAL_OR_KEYWORD) for n in parameters]
    )
    real_names = [n for n, k in inputs if k == "f"]
    f32 = public.get(name + "_f32")

    @wraps(original)
    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        values = [bound.arguments[n] for n in real_names]
        if any(isinstance(v, bool) for v in bound.arguments.values()):
            msg = "bool is not a real number argument"
            raise TypeError(msg)
        numpy = sys.modules.get("numpy")
        float32 = getattr(numpy, "float32", ())
        if (
            not single
            and values
            and all(isinstance(v, float32) for v in values)
            and has_f32
            and f32 is not None
        ):
            return f32(*bound.args, **bound.kwargs)
        if single:
            check_single(values)
        elif values and any(isinstance(v, (int, Fraction)) for v in values):
            if all(isinstance(v, (int, Fraction)) for v in values):
                if mode == "-":
                    msg = "this function has no ratio form"
                    raise TypeError(msg)
                return ratio_call(name, bound.arguments, public)
            convert_mixed(bound, real_names, values)
        return original(*bound.args, **bound.kwargs)

    annotations = {n: argument_type(n, k, public) for n, k in inputs if k != "size"}
    call.__annotations__.clear()
    call.__annotations__.update(annotations)
    return call


def install(public: dict) -> dict:
    """Add generated dispatch for both backends without changing the public names."""
    wrappers = {}
    for name in FORMS:
        if name in public:
            wrappers[name] = factory(name, public)
            if name + "_f32" in public:
                wrappers[name + "_f32"] = factory(name, public, single=True)
    return public | wrappers
