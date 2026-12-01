# TWO-MIRROR-CAVITY

Implement `g_parameter`, `cavity_waist`, `mirror_spot_radii`, and `gouy_phase_one_pass` from the `src/cavity.rs` module doc (stable `q = u1 + u2 - u1 u2`, confocal only when both computed g values are exact 0).

Write `tests/cavity.rs` first (fixture replay counts plus route P), then the four functions on one private terms helper, set `spec/cavity.yaml` status to implemented, and run `tools/gate.sh`.

Edit only `src/cavity.rs`, `tests/cavity.rs`, and `spec/cavity.yaml`.
