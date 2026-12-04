"""C layouts and explicit prototypes in native export order."""

import ctypes as ct
import os
import sys
from dataclasses import make_dataclass
from pathlib import Path


class LibraryNotFoundError(OSError):
    """The selected shared library could not be loaded."""


FIELDS = {
    "RayMatrix": "a b c d",
    "Ray": "height slope",
    "Complex": "re im",
    "Waist": "radius position",
    "Image": "distance magnification",
    "CardinalPoints": "power front_focal_point back_focal_point front_principal_point back_principal_point front_nodal_point back_nodal_point",
    "SeidelSums": "spherical coma astigmatism petzval distortion",
}
PUBLIC_TYPES = {
    name: make_dataclass(name, [(f, float) for f in fields.split()], frozen=True)
    for name, fields in FIELDS.items()
}
STRUCTS = {
    (name, suffix): type(
        name + suffix, (ct.Structure,), {"_fields_": [(f, scalar) for f in fields.split()]}
    )
    for name, fields in FIELDS.items()
    for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float))
}


class Detail(ct.Structure):
    """Caller-owned, zero-initialized error detail from the C header."""

    _fields_ = [
        ("code", ct.c_int32),
        ("set", ct.c_uint32),
        ("expected", ct.c_uint64),
        ("found", ct.c_uint64),
        ("index", ct.c_uint64),
        ("expected_value", ct.c_double),
        ("found_value", ct.c_double),
        ("field", ct.c_char * 32),
        ("reason", ct.c_char * 128),
    ]


# Each line is name, inputs (name:kind), output kinds; outputs and detail are last.
TABLE = """
propagation distance:float RayMatrix
thin_lens focal_length:float RayMatrix
curved_mirror curvature:float RayMatrix
curved_interface curvature:float,index_before:float,index_after:float RayMatrix
compose second:RayMatrix,first:RayMatrix RayMatrix
trace_ray m:RayMatrix,ray:Ray Ray
determinant m:RayMatrix float
rayleigh_range waist_radius:float,wavelength:float,index:float float
beam_radius waist_radius:float,rayleigh_range:float,z:float float
wavefront_curvature rayleigh_range:float,z:float float
gouy_phase rayleigh_range:float,z:float float
divergence_half_angle waist_radius:float,wavelength:float,index:float float
waist_from_beam beam_radius:float,curvature:float,wavelength:float,index:float Waist
transform_q m:RayMatrix,q:Complex Complex
waist_after_system m:RayMatrix,waist:Waist,wavelength:float,index_in:float,index_out:float Waist
g_parameter length:float,curvature:float float
cavity_waist length:float,curvature_1:float,curvature_2:float,wavelength:float Waist
gouy_phase_one_pass length:float,curvature_1:float,curvature_2:float float
thick_lens_matrix curvature_1:float,curvature_2:float,thickness:float,lens_index:float,medium_index:float RayMatrix
thick_lens_focal_length curvature_1:float,curvature_2:float,thickness:float,lens_index:float,medium_index:float float
thin_lens_image focal_length:float,object_distance:float Image
cardinal_points m:RayMatrix,index_in:float,index_out:float CardinalPoints
surface_seidel curvature:float,index_before:float,index_after:float,marginal:Ray,chief:Ray SeidelSums
grin_medium length:float,gradient:float RayMatrix
real_refract curvature:float,index_before:float,index_after:float,ray:Ray Ray
real_transfer distance:float,ray:Ray Ray
abbe_number index_d:float,index_f:float,index_c:float float
partial_dispersion index_short:float,index_long:float,index_f:float,index_c:float float
axial_colour focal_length:float,abbe:float float
secondary_spectrum focal_length:float,partial_1:float,abbe_1:float,partial_2:float,abbe_2:float float
stop_shift_seidel sums:SeidelSums,e:float SeidelSums
thin_lens_seidel power:float,lens_index:float,shape:float,position:float,height:float,lagrange:float SeidelSums
best_form_shape lens_index:float,position:float float
mirror_spot_radii length:float,curvature_1:float,curvature_2:float,wavelength:float float,float
system_matrix elements:RayMatrix,elements_len:size RayMatrix
"""
FUNCTIONS = {}
PROTOTYPES = {}
for line in TABLE.splitlines():
    if not line:
        continue
    base, parameters, returns = line.split()
    for suffix, scalar in (("", ct.c_double), ("_f32", ct.c_float)):
        inputs = [pair.split(":") for pair in parameters.split(",")]
        kinds = {
            "float": scalar,
            "size": ct.c_size_t,
            **{n: ct.POINTER(STRUCTS[n, suffix]) for n in FIELDS},
        }
        outputs = [scalar if n == "float" else STRUCTS[n, suffix] for n in returns.split(",")]
        FUNCTIONS[base + suffix] = (inputs, outputs, suffix)
        PROTOTYPES[base + suffix] = (
            ct.c_int32,
            [kinds[k] for _, k in inputs] + [ct.POINTER(t) for t in outputs] + [ct.POINTER(Detail)],
        )
PROTOTYPES.update(
    error_kind=(ct.c_int32, [ct.c_int32]),
    error_kind_name=(ct.c_char_p, [ct.c_int32]),
    version=(ct.c_char_p, []),
)


def load() -> ct.CDLL:
    """Load the explicit override, or the repository release library."""
    filename = {
        "darwin": "libricemath_paraxial_capi.dylib",
        "win32": "ricemath_paraxial_capi.dll",
    }.get(sys.platform, "libricemath_paraxial_capi.so")
    default = Path(__file__).resolve().parents[2] / "target/release" / filename
    selected = os.environ.get("RICEMATH_PARAXIAL_LIB")
    try:
        library = ct.CDLL(str(Path(selected).resolve() if selected else default))
    except OSError as error:
        msg = f"Cannot load RICEMATH_PARAXIAL_LIB={selected!r}; default location: {default}"
        raise LibraryNotFoundError(msg) from error
    for name, (result, arguments) in PROTOTYPES.items():
        function = getattr(library, "rm_paraxial_" + name)
        function.restype, function.argtypes = result, arguments
    return library


LIB = load()
