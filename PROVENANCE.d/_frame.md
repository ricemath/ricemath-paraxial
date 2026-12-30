# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | route X values (float64 of the textbook forms) and the float64 and float32 mirror of the methods in the generator (tolerance factors) |
| A. E. Siegman, Lasers (book); H. Kogelnik and T. Li, Laser beams and resonators (paper) | as published | books and papers (cite) | text | the Gaussian beam, the q law and the two-mirror resonator; not read for the seed (`read: none`) |
| M. Born and E. Wolf, Principles of Optics (book) | as published | book (cite) | text | the lens relations and the cardinal points; not read for the seed (`read: none`) |
| W. T. Welford, Aberrations of Optical Systems (book) | as published | book (cite) | text | the Seidel surface sums; not read for the seed (`read: none`) |
| rayoptics (Python package) | - | BSD-3-Clause | not read | named in the plan row as a source; not installed, not read, not run |
<!-- parts -->

The Rust code is written new from the mathematical relations. The stable forms of the methods (`hypot`
in the beam relations, Smith's division in the q law, `1 - g1 g2 = u1 + u2 - u1 u2` and the `atan2` Gouy
phase of a cavity, the branch of the lens equation, `S_V` without the division by `A`, the symmetric limit
of the confocal cavity) were derived in the seed session and checked against the oracle. The sign rule
of `S_I` was checked against an exact ray trace through a sphere written in the generator (Snell's law in
vector form).

The oracle environment `ricemath-oracles` (owner approval 2026-11-30) holds more packages (fluids, ht,
gsw, acoustics, miepython, scipy); none of them has paraxial optics, and the generator imports only
mpmath and numpy. No package code was read.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code. Their existence may be named; their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes, of rayoptics or of the Rust crate prakash while writing this repository. Nothing was
downloaded.

Microsoft Excel C API reference (public documentation on Microsoft Learn): used for interoperability facts only (XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention). No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04.

Wikipedia, article "Gaussian beam" (CC BY-SA text; equations only, no code), sections "Hermite-Gaussian modes" and "Laguerre-Gaussian modes", read on 2026-12-24: source of the equations of `src/modes.rs`, taken via task PARAXIAL-MODE-AMPLITUDES-RS (`read: via` in `spec/modes.yaml`).
