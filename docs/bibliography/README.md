# The source register

Every public function shows where its method comes from and how it works inside. The statement must be
true, so a gap stays visible until it is closed. `python3 -I tools/bibliography.py --check` (in the gate)
tests the register; `--write` makes the generated files.

## Files you edit

- `works.toml`: one table for each work, `[brent1973]` (first author and year). Keys: `kind` (paper,
  book, standard, report, dataset, web, code), `authors` (list), `title`, `year`; when they exist
  `container`, `volume`, `issue`, `pages`, `publisher`, `edition`, `doi`, `url`; `checked` = where the
  data were checked and the date, or "no". `checked` proves the data, not that anyone read the work.
- `functions.toml`: one table for each public function, `["name"]` or `["Type::method"]`; `["Type::*"]`
  covers the plain accessors of a type. Keys: `kind`; `method` = "docs/methods/<module>.md#<heading>";
  `refs` = list of `{work, locator, read, via, role}`; `note`. `read` is `direct`, `via` (then `via` is the
  key of the work that was read) or `none`. `role` is formula, algorithm, constants, range or see-also.
- `kind` is `published` (a correlation or standard), `textbook`, `derived` (this repository derives it),
  `definition` (a definition or a simple helper), `algorithm`, `constants`, or `same-as` (a bulk, `_u`,
  `_into` or typed form; `of` = the plain function; no refs).
- `../methods/<module>.md`: a section for each function that is not same-as: what it calculates, the
  equation with symbols and units, the steps that the code really does, the valid range and errors, and
  the derivation or the source. A `definition` section holds a paragraph that starts `**Definition.**`; a
  `derived` section holds one that starts `**Derivation.**`.
- `../missing-citations.txt`: `name<TAB>reason`, one line for each function that is not complete.
  `first-gaps.txt`: the names at the start; it only gets shorter.

## When a function is complete

It is `definition` or `derived` with the definition or the full derivation from stated starting
equations in its section; or another kind with one ref that has a locator and `read` direct or via,
from a work that is not a web page (a web page never counts); or `same-as` a complete function. Fitted
coefficients cannot be derived. A function that is not complete must be in `missing-citations.txt`; a
complete one must not.

## Generated files (do not edit)

`works.bib`, `../pages/bibliography.md`, the `# References` part of each rustdoc, the Sources line of
each function in `../pages/functions.md`, and the counts line of `README.md`.

## Rules

- Write what the code does. Never invent a reference, page or equation: a work that nobody read has
  `read = "none"` and `locator = "missing"`.
- Owner decision of 2026-12-25 (AGENTS.md, section Sources): no paid standard. A function whose only named
  source is a paid standard stays in the gap list with the reason "only a paid standard; closed by the
  owner's decision of 2026-12-25"; put the same words beside its code.
- Write "the formula is published in ...", not that a paper makes a work public domain.
