#!/usr/bin/env python3
# Copyright (c) 2026 Kevin J. Rice
"""Print the C example's results through the Python ctypes package."""

import sys

import ricemath_paraxial as rp

matrix = rp.system_matrix([rp.propagation(0.5), rp.thin_lens(0.5), rp.propagation(0.5)])
sys.stdout.write(
    f"system_matrix: {matrix.a:.17g} {matrix.b:.17g} {matrix.c:.17g} {matrix.d:.17g}\n",
)
sys.stdout.write(f"rayleigh_range: {rp.rayleigh_range(1e-3, 633e-9, 1.0):.17g}\n")
waist = rp.cavity_waist(0.5, 1.0, 1.0, 633e-9)
sys.stdout.write(f"cavity_waist: {waist.radius:.17g} {waist.position:.17g}\n")
matrix = rp.thick_lens_matrix(0.02, -0.02, 0.005, 1.5, 1.0)
points = rp.cardinal_points(matrix, 1.0, 1.0)
sys.stdout.write(f"cardinal_points: {points.power:.17g} {points.back_focal_point:.17g}\n")
sys.stdout.write(f"rayleigh_range_f32: {rp.rayleigh_range_f32(1e-3, 633e-9, 1.0):.9g}\n")
try:
    rp.thin_lens(0)
except rp.InvalidInputError as error:
    sys.stdout.write(
        f"thin_lens error: {error.status} {error.kind.value} {error.status >> 8} "
        f"{error.kind_name} {error.name}\n",
    )
