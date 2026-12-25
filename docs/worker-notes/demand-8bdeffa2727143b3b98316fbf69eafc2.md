start: run coverage tool, see missing a-m names
10 names a-m missing (achromat_powers, cardinal_points, cavity_waist, gouy_phase_one_pass, grin_medium, matrix_from_cardinal, matrix_power, mirror_spot_radii, mode_matching_distances, mode_overlap). Plan: port Rust _u contracts to Ada by group (lens/cavity first), commit each.
achromat_powers Ada form built OK, committed. next: cavity group (gouy, waist, spot radii), then grin_medium, matrix_power, cardinal, mode_*
Dual package + gouy/cavity_waist/mirror_spot_radii built; committing. next: grin_medium, matrix_power, cardinal, mode_*; then tests
mode_overlap, mode_matching_distances built. next grin_medium then tests; cardinal_points, matrix_from_cardinal, matrix_power likely remain
reference check passes (34 rows). next: edge checks, feature+bdd test, gate
formatted, builds, check OK. remaining: cardinal_points, matrix_from_cardinal, matrix_power (not written). PARTIAL.
