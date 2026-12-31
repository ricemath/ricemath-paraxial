# Verification repair audit

This audit covers the 16 specs used by `docs/sverif/dod.md`, their Rust test files,
`tests/common/mod.rs`, and the fresh replay. It does not assign a grade. Newer APIs
outside those 16 specs are not certified by this audit.

## X omissions (D2.19)

`python3 -I tools/sverif/audit_x.py` recomputes every base-function success-row X
accept/drop decision in both original fixture precisions and the fresh table. It
imports the authorized oracle definitions, never the crate or a binding. Result:
2,357 kept, 62 dropped, 484 unavailable. Unavailable means no entry in
`formulas.ROUTE_X`; it is distinct from a rejected numerical comparison. Input
errors and NoValue rows have no numerical X comparison.

`Gen.route_x` retains a finite X exactly when
`abs(x - float(o)) <= 1e-6 * max(float(scale), 1)`. The constant is the existing
PLAN/header coarse diagnostic threshold for the less stable textbook route. It
is not a library accuracy allowance. The audit probes both threshold signs,
adjacent outside floats, NaN, infinities, all four caught exception types and an
absent route, including the dropped counter. It restores the original X function.

Fresh extension rows use their extension generators. Successful extension rows
with X undergo the same coarse check in the Rust fresh replay. Matching-distance
rows deliberately omit X distances: `matching_rows` instead verifies reconstructed
radius and position with the independent oracle q law before emitting the rows.
The ordinary matching replay checks those reconstructed quantities explicitly.

`tests/sverif.rs::d2_19_fresh_replay_rejects_an_x_outside_the_coarse_bound` first
failed: X=2 could accompany O=y=1 because the discrepancy widened the triangle
bound itself. The fresh checker now rejects that X before applying the triangle
bound. `d2_19_missing_x_does_not_skip_route_o` rejects wrong values and unexpected
errors with X absent, and accepts the correct O value in f32. All success rows
still check `abs(y-o) <= k*eps*scale`, independently of X availability. The repair
changes validation behavior, not library numerical results or fixture values.

This run used installed mpmath 1.3.0 / numpy 2.3.5 for recomputation only. It did
not regenerate or relabel the existing fixtures, which record other versions.
Exact pinned-version regeneration and upstream optics comparisons are not claimed.

## Tolerances (D7.3)

The replay comparisons below were read against their spec validation entries and
generated headers. None increases the stored O allowance. Route X checks are
coarse oracle checks or the triangle bound documented by the common helper.
They do not replace O. Discrete counts, error matches and bit comparisons have no
numerical tolerance.

| Test file | O comparison and additional checks |
|---|---|
| `tests/matrix.rs` | Common replay: stored k, type epsilon, stored scale; exact identities and determinant/product properties separately. |
| `tests/gaussian.rs` | Common replay; radius, curvature, phase, divergence and waist recovery properties separately. |
| `tests/beam.rs` | Common replay; identity and translation exact, composition and recovered-waist properties separately. |
| `tests/cavity.rs` | Common replay; symmetric, confocal, mirror exchange and unstable cases separately. |
| `tests/lens.rs` | Common replay; surface composition, determinant and image involution separately. |
| `tests/cardinal.rs` | Common replay; focus, nodal and reference-plane properties separately. Reference-plane bound explicitly includes amplification by 1/abs(C). |
| `tests/seidel.rs` | Common replay; zero sums, stop-shift, invariant and Petzval checks separately. |
| `tests/mode_matching.rs` | Each output uses stored k*eps*its scale; independent quadrature for overlap and reconstructed waist for matching. Both matching solutions are traced. |
| `tests/system_image.rs` | Per-field stored k*eps*scale; vector lengths are checked before zip; X uses the coarse threshold. |
| `tests/round_trip.rs` | Stored k*eps*scale; X coarse; fixed-point residual additionally divides by sqrt((1-t)(1+t)) to account for stability-edge conditioning. |
| `tests/m2_beam.rs` | Stored k*eps*scale; X coarse; exact M2=1 and mode-order reductions separately. |
| `tests/chromatic.rs` | Stored k*eps*scale; X coarse; cancellation-aware achromat identities separately. |
| `tests/grin_power.rs` | Stored k*eps*scale (header uses maximum field sensitivity and floor 1); X coarse and triangle checks. |
| `tests/real_ray.rs` | Stored k*eps*scale for height/slope; unchanged transfer slope by bits; X coarse; paraxial-limit and reverse-trace properties separately. |
| `tests/system_seidel.rs` | Stored k*eps*scale; X coarse; exact single surface and inverse stop shift separately. |
| `tests/thin_lens_seidel.rs` | Stored k*eps*scale; the separate surface comparison uses generated p_scale, explicitly authorized by its spec, not a relaxed O scale. |
| `tests/sverif.rs` | Stored k*eps*scale; X triangle plus new coarse guard; properties use a separate helper. |

**F5 / D7.3 remains unproved:** the specs prescribe property behavior but do not
supply numerical error budgets for every composition. Examples without a
recorded forward-error derivation include `tests/beam.rs` composition and waist
checks (1e-13 relative), the base-module f32/f64 comparisons (1e-5 relative),
`tests/grin_power.rs::properties` (4096 epsilon for powers through 1000),
`tests/thin_lens_seidel.rs::stationary` (128 epsilon), and the fresh `near`
helper (256 epsilon times max(1,abs(a),abs(b))). These bounds cannot simply be
compared to a fixture row's sensitivity: they compare composed calculations,
usually at different inputs. No supplied evidence establishes that each bound
was derived before observing the crate's error. This historical assertion
cannot be repaired retroactively in this repository. Replacing these properties
with independently budgeted proofs is further verification work; this audit
neither tightens bounds to observed errors nor calls them certified.

## Labels, routes and skips (D7.4)

The behavior names in the table's 16 module test files agree with their bodies:
identities, reductions, order, reconstruction, symmetry, stationarity and boundary
outcomes are asserted rather than merely invoked. `tests/sverif.rs` supplies the
D4.1-D4.23 property tests and the D3 boundary sweeps in both precisions. The
base-module f32/f64 tests explicitly compare both types; they are consistency
checks, not independent oracles. `tests/replay_guard.rs` deliberately corrupts
results/errors and expects rejection. O/X/P are exercised in the spec-named test
files; S is a generation-time comparison, not a library replay route.

No Rust `#[ignore]` is present under `tests/`; none can be removed. Existing
packaged-source skips in documentation/tool tests name absent tools or files
(`tests/tool_present/mod.rs`, `tests/gate_scope.rs`, `tests/lint_script.rs`,
`tests/release_workflows.rs`, `tests/worked_examples.rs`,
`tests/java_measured_docs.rs`). They are not numerical replay skips. No new skip
or lint exception was added. Stale D5/D6 failures in the SVERIF file's historical
header were replaced by pointers to the current report, so they no longer claim
that already repaired findings are open.

**D7.2 correction:** `tools/oracle/gen_grin_power.py` imports `scipy.linalg.expm`;
`spec/grin_power.yaml` and its generated header disclose it. The old report's
claim that every generator imports only numpy/mpmath and the standard library
was false. SciPy is absent from the joined provenance register. This run does
not execute that generator or use SciPy as a new source. Closing that provenance
gap requires an authorized licence/source record before source use; none is
available in the offline packet. The base-route X audit does not import SciPy.

## Repository limits

D1.22 and the upstream part of D2.18 have no authorized upstream source copy.
The original `read: none` source disclosures remain accurate; unavailable
comparison results must not be invented. Cargo public-api/llvm-cov tool results
were not supplied. Native runtime and whole-gate verification are reserved for
merge tests in this session. Earlier gate evidence is historical, not evidence
that this changed head has passed the gate.

F4 is a documentation defect in `PLAN.md` adjustment 2 and the later list. The
crosswalk in the report correctly identifies implemented extensions; `PLAN.md`
is outside this packet's allowed paths and is also protected by the owner rule
against changing the plan. It is preserved. Changing a different document cannot
make its stale sentence correct.
