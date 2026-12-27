# Copyright (c) 2026 Kevin J. Rice
"""C layouts and explicit prototypes in native export order."""

import ctypes as ct
import importlib.util
import os
import sys
from dataclasses import make_dataclass
from pathlib import Path
from typing import TYPE_CHECKING

from ._library import LibraryNotFoundError

FIELDS = {
    "RayMatrix": "a b c d",
    "Ray": "height slope",
    "Complex": "re im",
    "Waist": "radius position",
    "Image": "distance magnification",
    "CardinalPoints": (
        "power front_focal_point back_focal_point front_principal_point "
        "back_principal_point front_nodal_point back_nodal_point"
    ),
    "SeidelSums": "spherical coma astigmatism petzval distortion",
}
PUBLIC_TYPES = {
    name: make_dataclass(name, [(f, float) for f in fields.split()], frozen=True)
    for name, fields in FIELDS.items()
}
STRUCTS: dict[tuple[str, str], type[ct.Structure]] = {
    (name, suffix): type(
        name + suffix,
        (ct.Structure,),
        {"_fields_": [(f, scalar) for f in fields.split()]},
    )
    for name, fields in FIELDS.items()
    for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float))
}


if TYPE_CHECKING:

    class Detail(ct.Structure):
        """Typing view of the C detail record; the runtime class is built in the else branch."""

        code: int
        set: int
        expected: int
        found: int
        index: int
        expected_value: float
        found_value: float
        field: bytes
        reason: bytes

else:
    Detail = type(
        "Detail",
        (ct.Structure,),
        {
            "_fields_": list(
                zip(
                    [
                        "code",
                        "set",
                        "expected",
                        "found",
                        "index",
                        "expected_value",
                        "found_value",
                        "field",
                        "reason",
                    ],
                    [
                        ct.c_int32,
                        ct.c_uint32,
                        *[ct.c_uint64] * 3,
                        *[ct.c_double] * 2,
                        ct.c_char * 32,
                        ct.c_char * 128,
                    ],
                    strict=True,
                ),
            ),
        },
    )


MEASURED_OUT = {
    suffix: type(
        "MeasuredOut" + suffix,
        (ct.Structure,),
        {"_fields_": [("value", scalar), ("std_dev", scalar), ("note", ct.c_int32)]},
    )
    for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float))
}


# Each line is name, inputs (name:kind), output kinds; outputs and detail are last.
TABLE = """
propagation distance:f RayMatrix
thin_lens focal_length:f RayMatrix
curved_mirror curvature:f RayMatrix
curved_interface curvature:f,index_before:f,index_after:f RayMatrix
compose second:RayMatrix,first:RayMatrix RayMatrix
trace_ray m:RayMatrix,ray:Ray Ray
determinant m:RayMatrix f
rayleigh_range waist_radius:f,wavelength:f,index:f f
beam_radius waist_radius:f,rayleigh_range:f,z:f f
wavefront_curvature rayleigh_range:f,z:f f
gouy_phase rayleigh_range:f,z:f f
divergence_half_angle waist_radius:f,wavelength:f,index:f f
waist_from_beam beam_radius:f,curvature:f,wavelength:f,index:f Waist
transform_q m:RayMatrix,q:Complex Complex
waist_after_system m:RayMatrix,waist:Waist,wavelength:f,index_in:f,index_out:f Waist
g_parameter length:f,curvature:f f
cavity_waist length:f,curvature_1:f,curvature_2:f,wavelength:f Waist
gouy_phase_one_pass length:f,curvature_1:f,curvature_2:f f
thick_lens_matrix curvature_1:f,curvature_2:f,thickness:f,lens_index:f,medium_index:f RayMatrix
thick_lens_focal_length curvature_1:f,curvature_2:f,thickness:f,lens_index:f,medium_index:f f
thin_lens_image focal_length:f,object_distance:f Image
cardinal_points m:RayMatrix,index_in:f,index_out:f CardinalPoints
surface_seidel curvature:f,index_before:f,index_after:f,marginal:Ray,chief:Ray SeidelSums
grin_medium length:f,gradient:f RayMatrix
real_refract curvature:f,index_before:f,index_after:f,ray:Ray Ray
real_transfer distance:f,ray:Ray Ray
abbe_number index_d:f,index_f:f,index_c:f f
partial_dispersion index_short:f,index_long:f,index_f:f,index_c:f f
axial_colour focal_length:f,abbe:f f
secondary_spectrum focal_length:f,partial_1:f,abbe_1:f,partial_2:f,abbe_2:f f
stop_shift_seidel sums:SeidelSums,e:f SeidelSums
thin_lens_seidel power:f,lens_index:f,shape:f,position:f,height:f,lagrange:f SeidelSums
best_form_shape lens_index:f,position:f f
mode_overlap q1:Complex,q2:Complex f
system_image m:RayMatrix,object_distance:f Image
matrix_from_cardinal power:f,front_principal_point:f,back_principal_point:f,\
index_in:f,index_out:f RayMatrix
round_trip_stability m:RayMatrix f
round_trip_q m:RayMatrix Complex
round_trip_gouy m:RayMatrix f
mirror_spot_radii length:f,curvature_1:f,curvature_2:f,wavelength:f f,f
mode_matching_distances waist_in:f,waist_out:f,focal_length:f,wavelength:f,index:f f,f
system_matrix elements:RayMatrix,elements_len:size RayMatrix
hermite_gauss_amplitude l:u,m:u,x:f,y:f,z:f,waist_radius:f,wavelength:f,index:f Complex
hermite_gauss_intensity l:u,m:u,x:f,y:f,z:f,waist_radius:f,wavelength:f,index:f f
laguerre_gauss_amplitude p:u,l:i,r:f,phi:f,z:f,waist_radius:f,wavelength:f,index:f Complex
laguerre_gauss_intensity p:u,l:i,r:f,phi:f,z:f,waist_radius:f,wavelength:f,index:f f
elliptical_gauss_amplitude x:f,y:f,z:f,waist_x:f,waist_y:f,z0_x:f,z0_y:f,wavelength:f,index:f \
Complex
"""
# The mode functions have no measured form (docs/expansion/mode-amplitudes.md).
NO_MEASURED = {
    "hermite_gauss_amplitude",
    "hermite_gauss_intensity",
    "laguerre_gauss_amplitude",
    "laguerre_gauss_intensity",
    "elliptical_gauss_amplitude",
}
FUNCTIONS = {}
PROTOTYPES = {}
for line in TABLE.splitlines():
    if not line:
        continue
    base, parameters, returns = line.split()
    for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float)):
        inputs = [pair.split(":") for pair in parameters.split(",")]
        kinds = {
            "f": scalar,
            "u": ct.c_uint32,
            "i": ct.c_int32,
            "size": ct.c_size_t,
            **{n: ct.POINTER(STRUCTS[n, suffix]) for n in FIELDS},
        }
        outputs = [
            scalar if n == "f" else STRUCTS[n, suffix] for n in returns.split(",")
        ]
        FUNCTIONS[base + suffix] = (inputs, outputs, suffix)
        PROTOTYPES[base + suffix] = (
            ct.c_int32,
            [kinds[k] for _, k in inputs]
            + [ct.POINTER(t) for t in outputs]
            + [ct.POINTER(Detail)],
        )
        if (
            "size" not in parameters and base not in NO_MEASURED
        ):  # system_matrix takes a batch and has no measured form
            PROTOTYPES[base + suffix + "_propagate"] = (
                ct.c_int32,
                [ct.POINTER(scalar)] * 3
                + [ct.POINTER(MEASURED_OUT[suffix])] * len(outputs)
                + [ct.POINTER(scalar), ct.POINTER(Detail)],
            )
PROTOTYPES.update(
    error_kind=(ct.c_int32, [ct.c_int32]),
    error_kind_name=(ct.c_char_p, [ct.c_int32]),
    version=(ct.c_char_p, []),
    note_text=(ct.c_char_p, [ct.c_int32]),
)


def _module_file() -> Path | None:
    """Find the file of the pyo3 module without an import; it holds the C functions."""
    try:
        spec = importlib.util.find_spec(f"{__package__}._native_pyo3")
    except (ImportError, ValueError):
        return None
    origin = getattr(spec, "origin", None)
    return Path(origin) if origin else None


def load() -> ct.CDLL:
    """Load the explicit override, the library of an installed wheel, or the repository build.

    An explicit ``RICEMATH_PARAXIAL_LIB`` is the only candidate when it is set.
    """
    filename = {
        "darwin": "libricemath_paraxial_capi.dylib",
        "win32": "ricemath_paraxial_capi.dll",
    }.get(sys.platform, "libricemath_paraxial_capi.so")
    here = Path(__file__).resolve().parent
    bundled = here / "_lib" / filename
    default = here.parents[1] / "target/release" / filename
    selected = os.environ.get("RICEMATH_PARAXIAL_LIB")
    module_file = _module_file()
    if selected:
        candidate = Path(selected).resolve()
    elif bundled.is_file():
        candidate = bundled
    elif default.is_file() or module_file is None:
        candidate = default
    else:
        candidate = module_file
    try:
        library = ct.CDLL(str(candidate))
    except OSError as error:
        msg = (
            f"Cannot load RICEMATH_PARAXIAL_LIB={selected!r}; "
            f"wheel location: {bundled}; default location: {default}; "
            f"pyo3 module file: {module_file}"
        )
        raise LibraryNotFoundError(msg) from error
    for name, (result, arguments) in PROTOTYPES.items():
        function = getattr(library, "rm_paraxial_" + name)
        for attribute, value in (("restype", result), ("argtypes", arguments)):
            setattr(
                function, attribute, value
            )  # ctypes reads these attributes at call time.
    return library


LIB = load()
