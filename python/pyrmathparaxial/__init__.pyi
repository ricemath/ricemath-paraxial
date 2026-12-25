# Copyright (c) 2026 Kevin J. Rice
# pyright: reportOverlappingOverload=false
from collections.abc import Sequence
from dataclasses import dataclass
from typing import Protocol, TypeAlias, overload

from ._errors import ErrorKind as ErrorKind
from ._errors import InvalidInputError as InvalidInputError
from ._errors import NearLimitWarning as NearLimitWarning
from ._errors import NoValueError as NoValueError
from ._errors import NullPointerError as NullPointerError
from ._errors import PanicError as PanicError
from ._errors import ParaxialError as ParaxialError
from ._errors import UnknownError as UnknownError
from ._library import LibraryNotFoundError as LibraryNotFoundError

# The functions come from pyrmathparaxial._native_pyo3 when it is present, else from the ctypes
# layer; both have the signatures below.

__version__: str
__all__ = []

@dataclass(frozen=True)
class RayMatrix:
    a: float
    b: float
    c: float
    d: float

@dataclass(frozen=True)
class Ray:
    height: float
    slope: float

@dataclass(frozen=True)
class Complex:
    re: float
    im: float

@dataclass(frozen=True)
class Waist:
    radius: float
    position: float

@dataclass(frozen=True)
class Image:
    distance: float
    magnification: float

@dataclass(frozen=True)
class CardinalPoints:
    power: float
    front_focal_point: float
    back_focal_point: float
    front_principal_point: float
    back_principal_point: float
    front_nodal_point: float
    back_nodal_point: float

@dataclass(frozen=True)
class SeidelSums:
    spherical: float
    coma: float
    astigmatism: float
    petzval: float
    distortion: float

class Measured(Protocol):
    """Any number with a nominal value and a standard deviation, supporting + - and * float."""

    nominal: float
    std_dev: float

    def __add__(self, other: float | Measured) -> Measured: ...
    def __sub__(self, other: float | Measured) -> Measured: ...
    def __rmul__(self, other: float) -> Measured: ...

Scalar: TypeAlias = float | Measured

@dataclass(frozen=True)
class MeasuredRayMatrix:
    a: Measured | None
    b: Measured | None
    c: Measured | None
    d: Measured | None
    unavailable: dict[str, str]

@dataclass(frozen=True)
class MeasuredRay:
    height: Measured | None
    slope: Measured | None
    unavailable: dict[str, str]

@dataclass(frozen=True)
class MeasuredComplex:
    re: Measured | None
    im: Measured | None
    unavailable: dict[str, str]

@dataclass(frozen=True)
class MeasuredWaist:
    radius: Measured | None
    position: Measured | None
    unavailable: dict[str, str]

@dataclass(frozen=True)
class MeasuredImage:
    distance: Measured | None
    magnification: Measured | None
    unavailable: dict[str, str]

@dataclass(frozen=True)
class MeasuredCardinalPoints:
    power: Measured | None
    front_focal_point: Measured | None
    back_focal_point: Measured | None
    front_principal_point: Measured | None
    back_principal_point: Measured | None
    front_nodal_point: Measured | None
    back_nodal_point: Measured | None
    unavailable: dict[str, str]

@dataclass(frozen=True)
class MeasuredSeidelSums:
    spherical: Measured | None
    coma: Measured | None
    astigmatism: Measured | None
    petzval: Measured | None
    distortion: Measured | None
    unavailable: dict[str, str]

class MeasuredTuple(tuple[Measured | None, ...]):
    unavailable: dict[int, str]

@overload
def propagation(distance: float) -> RayMatrix: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def propagation(distance: Scalar) -> MeasuredRayMatrix: ...


propagation_f32 = propagation

@overload
def thin_lens(focal_length: float) -> RayMatrix: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def thin_lens(focal_length: Scalar) -> MeasuredRayMatrix: ...


thin_lens_f32 = thin_lens

@overload
def curved_mirror(curvature: float) -> RayMatrix: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def curved_mirror(curvature: Scalar) -> MeasuredRayMatrix: ...


curved_mirror_f32 = curved_mirror

@overload
def curved_interface(curvature: float, index_before: float, index_after: float) -> RayMatrix: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def curved_interface(curvature: Scalar, index_before: Scalar, index_after: Scalar) -> MeasuredRayMatrix: ...


curved_interface_f32 = curved_interface

@overload
def compose(second: RayMatrix, first: RayMatrix) -> RayMatrix: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def compose(second: RayMatrix | Sequence[Scalar], first: RayMatrix | Sequence[Scalar]) -> MeasuredRayMatrix: ...


compose_f32 = compose

@overload
def trace_ray(m: RayMatrix, ray: Ray) -> Ray: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def trace_ray(m: RayMatrix | Sequence[Scalar], ray: Ray | Sequence[Scalar]) -> MeasuredRay: ...


trace_ray_f32 = trace_ray

@overload
def determinant(m: RayMatrix) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def determinant(m: RayMatrix | Sequence[Scalar]) -> Measured: ...


determinant_f32 = determinant

@overload
def rayleigh_range(waist_radius: float, wavelength: float, index: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def rayleigh_range(waist_radius: Scalar, wavelength: Scalar, index: Scalar) -> Measured: ...


rayleigh_range_f32 = rayleigh_range

@overload
def beam_radius(waist_radius: float, rayleigh_range: float, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def beam_radius(waist_radius: Scalar, rayleigh_range: Scalar, z: Scalar) -> Measured: ...


beam_radius_f32 = beam_radius

@overload
def wavefront_curvature(rayleigh_range: float, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def wavefront_curvature(rayleigh_range: Scalar, z: Scalar) -> Measured: ...


wavefront_curvature_f32 = wavefront_curvature

@overload
def gouy_phase(rayleigh_range: float, z: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def gouy_phase(rayleigh_range: Scalar, z: Scalar) -> Measured: ...


gouy_phase_f32 = gouy_phase

@overload
def divergence_half_angle(waist_radius: float, wavelength: float, index: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def divergence_half_angle(waist_radius: Scalar, wavelength: Scalar, index: Scalar) -> Measured: ...


divergence_half_angle_f32 = divergence_half_angle

@overload
def waist_from_beam(
    beam_radius: float,
    curvature: float,
    wavelength: float,
    index: float,
) -> Waist: ...
@overload
def waist_from_beam(
    beam_radius: Scalar,
    curvature: Scalar,
    wavelength: Scalar,
    index: Scalar,
) -> MeasuredWaist: ...


waist_from_beam_f32 = waist_from_beam

@overload
def transform_q(m: RayMatrix, q: Complex) -> Complex: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def transform_q(m: RayMatrix | Sequence[Scalar], q: Complex | Sequence[Scalar]) -> MeasuredComplex: ...


transform_q_f32 = transform_q

@overload
def waist_after_system(
    m: RayMatrix,
    waist: Waist,
    wavelength: float,
    index_in: float,
    index_out: float,
) -> Waist: ...
@overload
def waist_after_system(
    m: RayMatrix | Sequence[Scalar],
    waist: Waist | Sequence[Scalar],
    wavelength: Scalar,
    index_in: Scalar,
    index_out: Scalar,
) -> MeasuredWaist: ...


waist_after_system_f32 = waist_after_system

@overload
def g_parameter(length: float, curvature: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def g_parameter(length: Scalar, curvature: Scalar) -> Measured: ...


g_parameter_f32 = g_parameter

@overload
def cavity_waist(
    length: float,
    curvature_1: float,
    curvature_2: float,
    wavelength: float,
) -> Waist: ...
@overload
def cavity_waist(
    length: Scalar,
    curvature_1: Scalar,
    curvature_2: Scalar,
    wavelength: Scalar,
) -> MeasuredWaist: ...


cavity_waist_f32 = cavity_waist

@overload
def gouy_phase_one_pass(length: float, curvature_1: float, curvature_2: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def gouy_phase_one_pass(length: Scalar, curvature_1: Scalar, curvature_2: Scalar) -> Measured: ...


gouy_phase_one_pass_f32 = gouy_phase_one_pass

@overload
def thick_lens_matrix(
    curvature_1: float,
    curvature_2: float,
    thickness: float,
    lens_index: float,
    medium_index: float,
) -> RayMatrix: ...
@overload
def thick_lens_matrix(
    curvature_1: Scalar,
    curvature_2: Scalar,
    thickness: Scalar,
    lens_index: Scalar,
    medium_index: Scalar,
) -> MeasuredRayMatrix: ...


thick_lens_matrix_f32 = thick_lens_matrix

@overload
def thick_lens_focal_length(
    curvature_1: float,
    curvature_2: float,
    thickness: float,
    lens_index: float,
    medium_index: float,
) -> float: ...
@overload
def thick_lens_focal_length(
    curvature_1: Scalar,
    curvature_2: Scalar,
    thickness: Scalar,
    lens_index: Scalar,
    medium_index: Scalar,
) -> Measured: ...


thick_lens_focal_length_f32 = thick_lens_focal_length

@overload
def thin_lens_image(focal_length: float, object_distance: float) -> Image: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def thin_lens_image(focal_length: Scalar, object_distance: Scalar) -> MeasuredImage: ...


thin_lens_image_f32 = thin_lens_image

@overload
def cardinal_points(m: RayMatrix, index_in: float, index_out: float) -> CardinalPoints: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def cardinal_points(m: RayMatrix | Sequence[Scalar], index_in: Scalar, index_out: Scalar) -> MeasuredCardinalPoints: ...


cardinal_points_f32 = cardinal_points

@overload
def surface_seidel(
    curvature: float,
    index_before: float,
    index_after: float,
    marginal: Ray,
    chief: Ray,
) -> SeidelSums: ...
@overload
def surface_seidel(
    curvature: Scalar,
    index_before: Scalar,
    index_after: Scalar,
    marginal: Ray | Sequence[Scalar],
    chief: Ray | Sequence[Scalar],
) -> MeasuredSeidelSums: ...


surface_seidel_f32 = surface_seidel

@overload
def grin_medium(length: float, gradient: float) -> RayMatrix: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def grin_medium(length: Scalar, gradient: Scalar) -> MeasuredRayMatrix: ...


grin_medium_f32 = grin_medium

@overload
def real_refract(curvature: float, index_before: float, index_after: float, ray: Ray) -> Ray: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def real_refract(curvature: Scalar, index_before: Scalar, index_after: Scalar, ray: Ray | Sequence[Scalar]) -> MeasuredRay: ...


real_refract_f32 = real_refract

@overload
def real_transfer(distance: float, ray: Ray) -> Ray: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def real_transfer(distance: Scalar, ray: Ray | Sequence[Scalar]) -> MeasuredRay: ...


real_transfer_f32 = real_transfer

@overload
def abbe_number(index_d: float, index_f: float, index_c: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def abbe_number(index_d: Scalar, index_f: Scalar, index_c: Scalar) -> Measured: ...


abbe_number_f32 = abbe_number

@overload
def partial_dispersion(
    index_short: float,
    index_long: float,
    index_f: float,
    index_c: float,
) -> float: ...
@overload
def partial_dispersion(
    index_short: Scalar,
    index_long: Scalar,
    index_f: Scalar,
    index_c: Scalar,
) -> Measured: ...


partial_dispersion_f32 = partial_dispersion

@overload
def axial_colour(focal_length: float, abbe: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def axial_colour(focal_length: Scalar, abbe: Scalar) -> Measured: ...


axial_colour_f32 = axial_colour

@overload
def secondary_spectrum(
    focal_length: float,
    partial_1: float,
    abbe_1: float,
    partial_2: float,
    abbe_2: float,
) -> float: ...
@overload
def secondary_spectrum(
    focal_length: Scalar,
    partial_1: Scalar,
    abbe_1: Scalar,
    partial_2: Scalar,
    abbe_2: Scalar,
) -> Measured: ...


secondary_spectrum_f32 = secondary_spectrum

@overload
def stop_shift_seidel(sums: SeidelSums, e: float) -> SeidelSums: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def stop_shift_seidel(sums: SeidelSums | Sequence[Scalar], e: Scalar) -> MeasuredSeidelSums: ...


stop_shift_seidel_f32 = stop_shift_seidel

@overload
def thin_lens_seidel(
    power: float,
    lens_index: float,
    shape: float,
    position: float,
    height: float,
    lagrange: float,
) -> SeidelSums: ...
@overload
def thin_lens_seidel(
    power: Scalar,
    lens_index: Scalar,
    shape: Scalar,
    position: Scalar,
    height: Scalar,
    lagrange: Scalar,
) -> MeasuredSeidelSums: ...


thin_lens_seidel_f32 = thin_lens_seidel

@overload
def best_form_shape(lens_index: float, position: float) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def best_form_shape(lens_index: Scalar, position: Scalar) -> Measured: ...


best_form_shape_f32 = best_form_shape

@overload
def mode_overlap(q1: Complex, q2: Complex) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def mode_overlap(q1: Complex | Sequence[Scalar], q2: Complex | Sequence[Scalar]) -> Measured: ...


mode_overlap_f32 = mode_overlap

@overload
def system_image(m: RayMatrix, object_distance: float) -> Image: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def system_image(m: RayMatrix | Sequence[Scalar], object_distance: Scalar) -> MeasuredImage: ...


system_image_f32 = system_image

@overload
def matrix_from_cardinal(
    power: float,
    front_principal_point: float,
    back_principal_point: float,
    index_in: float,
    index_out: float,
) -> RayMatrix: ...
@overload
def matrix_from_cardinal(
    power: Scalar,
    front_principal_point: Scalar,
    back_principal_point: Scalar,
    index_in: Scalar,
    index_out: Scalar,
) -> MeasuredRayMatrix: ...


matrix_from_cardinal_f32 = matrix_from_cardinal

@overload
def round_trip_stability(m: RayMatrix) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def round_trip_stability(m: RayMatrix | Sequence[Scalar]) -> Measured: ...


round_trip_stability_f32 = round_trip_stability

@overload
def round_trip_q(m: RayMatrix) -> Complex: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def round_trip_q(m: RayMatrix | Sequence[Scalar]) -> MeasuredComplex: ...


round_trip_q_f32 = round_trip_q

@overload
def round_trip_gouy(m: RayMatrix) -> float: ...  # pyright: ignore[reportOverlappingOverload]
@overload
def round_trip_gouy(m: RayMatrix | Sequence[Scalar]) -> Measured: ...


round_trip_gouy_f32 = round_trip_gouy

@overload
def mirror_spot_radii(
    length: float,
    curvature_1: float,
    curvature_2: float,
    wavelength: float,
) -> tuple[float, float]: ...
@overload
def mirror_spot_radii(
    length: Scalar,
    curvature_1: Scalar,
    curvature_2: Scalar,
    wavelength: Scalar,
) -> MeasuredTuple: ...


mirror_spot_radii_f32 = mirror_spot_radii

@overload
def mode_matching_distances(
    waist_in: float,
    waist_out: float,
    focal_length: float,
    wavelength: float,
    index: float,
) -> tuple[float, float]: ...
@overload
def mode_matching_distances(
    waist_in: Scalar,
    waist_out: Scalar,
    focal_length: Scalar,
    wavelength: Scalar,
    index: Scalar,
) -> MeasuredTuple: ...


mode_matching_distances_f32 = mode_matching_distances

def system_matrix(elements: Sequence[RayMatrix]) -> RayMatrix: ...

system_matrix_f32 = system_matrix


# The five mode functions: lengths share units; the amplitude is a Complex (re, im).
def hermite_gauss_amplitude(l: int, m: int, x: float, y: float, z: float, waist_radius: float, wavelength: float, index: float) -> Complex: ...
def hermite_gauss_intensity(l: int, m: int, x: float, y: float, z: float, waist_radius: float, wavelength: float, index: float) -> float: ...
def laguerre_gauss_amplitude(p: int, l: int, r: float, phi: float, z: float, waist_radius: float, wavelength: float, index: float) -> Complex: ...
def laguerre_gauss_intensity(p: int, l: int, r: float, phi: float, z: float, waist_radius: float, wavelength: float, index: float) -> float: ...
def elliptical_gauss_amplitude(x: float, y: float, z: float, waist_x: float, waist_y: float, z0_x: float, z0_y: float, wavelength: float, index: float) -> Complex: ...

hermite_gauss_amplitude_f32 = hermite_gauss_amplitude
hermite_gauss_intensity_f32 = hermite_gauss_intensity
laguerre_gauss_amplitude_f32 = laguerre_gauss_amplitude
laguerre_gauss_intensity_f32 = laguerre_gauss_intensity
elliptical_gauss_amplitude_f32 = elliptical_gauss_amplitude
