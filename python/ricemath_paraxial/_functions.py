"""Public functions generated from the explicit native prototype table."""

import ctypes as ct
import inspect
from collections.abc import Callable
from dataclasses import astuple, is_dataclass

from ._errors import check
from ._native import FUNCTIONS as NATIVE_FUNCTIONS
from ._native import LIB, PUBLIC_TYPES, STRUCTS, Detail

# Core functions without C exports; deliberately not synthesized in Python.
SKIPPED = (
    "mode_overlap",
    "mode_matching_distances",
    "system_image",
    "matrix_from_cardinal",
    "round_trip_stability",
    "round_trip_q",
    "round_trip_gouy",
    "rayleigh_range_m2",
    "divergence_half_angle_m2",
    "gouy_phase_hermite_gauss",
    "gouy_phase_laguerre_gauss",
    "achromat_powers",
    "matrix_power",
    "system_seidel",
)


def factory(name: str) -> Callable[..., object]:
    """Build one checked callable with the exact public argument names."""
    inputs, outputs, suffix = NATIVE_FUNCTIONS[name]
    signature = inspect.Signature(
        [
            inspect.Parameter(
                n,
                inspect.Parameter.POSITIONAL_OR_KEYWORD,
                annotation=float if k == "float" else object,
            )
            for n, k in inputs
            if k != "size"
        ]
    )

    def call(*args: object, **kwargs: object) -> object:
        bound = signature.bind(*args, **kwargs)
        converted = []
        for parameter, kind in inputs:
            if kind == "size":
                converted.append(len(converted[-1]))
                continue
            value = bound.arguments[parameter]
            if kind not in {"float", "size"}:
                native = STRUCTS[kind, suffix]
                if parameter == "elements":
                    value = (native * len(value))(*(native(*astuple(v)) for v in value))
                else:
                    value = native(*(astuple(value) if is_dataclass(value) else value))
            converted.append(value)
        result, detail = [t() for t in outputs], Detail()
        check(
            getattr(LIB, "rm_paraxial_" + name)(
                *converted, *(ct.byref(v) for v in result), ct.byref(detail)
            ),
            detail,
        )
        values = [
            PUBLIC_TYPES[type(v).__name__.removesuffix("_f32")](
                *(
                    getattr(v, f)
                    for f in PUBLIC_TYPES[
                        type(v).__name__.removesuffix("_f32")
                    ].__dataclass_fields__
                )
            )
            if isinstance(v, ct.Structure)
            else v.value
            for v in result
        ]
        return values[0] if len(values) == 1 else tuple(values)

    call.__name__, call.__doc__ = name, f"Call {name}; lengths share units; angles are radians."
    call.__signature__ = signature
    return call


FUNCTIONS = {name: factory(name) for name in NATIVE_FUNCTIONS}
