# Exact numbers in Rust

An exact number contains no measurement: an integer, a fraction of integers in a
formula, a number defined by a standard, or a mathematical constant. Round it to
the float type once. The owner rule of 2026-12-24 is:

a. Write a fraction as two integers and one division in the float type:
   `1.0 / 3.0`, never `0.3333333333333333`.
b. Combine exact factors before rounding: `(2/3) * (9/4)` becomes `3/2`.
c. Use the fewest roundings: for `1/q`, divide by the integer (`x / 3.0`);
   otherwise multiply by one constant.
d. Use a product or `powi` for an integer exponent, `sqrt` for `1/2`, and
   `cbrt` for `1/3`. For another fixed `p/q`, use `pow` with one constant.
e. Take mathematical constants from `core::f64::consts` (or `f32`), or use
   one constant with 17 significant digits and its exact formula in a comment.
   A number defined by a standard retains all its digits.
f. Write powers of ten as `1eN` for nonnegative `N`. Divide instead of using
   a negative power of ten: `x / 1e7`.
g. A measured, fitted or chosen number is not exact. Write it as the source
   prints it and mark it `cited`.

## What the gate checks

`python3 -I tools/check_exact_numbers.py` reads the sorted paths in
`tools/exact_scope.txt`, relative to the repository root. An entry that is not a
file fails the check. Empty lines are ignored. For each file the check stops at
an actual code line `#[cfg(test)]`. It ignores comments (including nested block
comments), strings, raw strings, and character literals, while retaining Rust
lifetimes. Integer tokens, tuple indices, ranges, and integer method calls are
not decimal literals.

The decimal token's exact rational value must have denominator one or a power
of two. Underscores and float suffixes do not affect that value. Thus `0.125`
and `1e3` pass, while `0.1` and `1e-7` require a permitted mark. The scanner uses
integer rational arithmetic; converting the token to a binary float first would
hide the rounding that this check detects.

This lexical check enforces decimal spelling and explicit marks. Review still
checks factor reduction, the choice of arithmetic operation, mathematical
constant precision, the meaning of each mark, and the accuracy of its source.
It does not establish that an arbitrary decimal marked as a limit is a limit.

## Marks

A mark must start the real `//` comment, after optional whitespace. A mark in a
string, a block comment, or after another comment label has no effect. All
colon marks require nonempty text.

- `// cited: <source>` permits measured, fitted or chosen numbers on that line.
  Name the source cited by the documentation.
- `// cited-begin: <source>` and `// cited-end` enclose such numbers on multiple
  lines.
- `// exact-ok: <reason>` permits only a tolerance or an algorithm limit on that
  line, never a formula coefficient.
- `// exact-ok-begin: <reason>` and `// exact-ok-end` enclose only a table of
  mathematical constants under rule e. State the exact formula or generator.

Unmarked inexact decimals produce exit code 1 and a diagnostic of the form
`<file>:<line>: literal <literal> is not exact; use a fraction or mark`.
Success prints `check_exact_numbers: ok`. The independent in-memory cases run
with `--self-test` and print `check_exact_numbers self-test: ok`.

## Initial scope and deferred literals

The scope contains 28 hand-written Rust source files. Of the 31 tracked Rust
source files outside folders named `generated`, exactly these three are excluded:

| Source file | Refused literals | Current spellings |
|---|---:|---|
| `src/matrix.rs` | 1 | `1e-4` |
| `src/matrix_u.rs` | 1 | `1e-3` |
| `src/uncertain.rs` | 2 | `1e-12`, `1e-6` |

The eight files in `src/generated/` are also excluded because they are generated;
they are not candidates for hand edits. No other tracked source has a first
comment identifying it as written by a tool. This task changes no library
arithmetic, public names, result bits, or existing literals. A later task can
review the four refused literals and extend the scope. A task adding a source
file with new functions adds its path to the scope.

The gate fragment `tools/gate.d/15-exact-numbers.sh` runs the in-memory self-test
before the scope check. Its step is “Exact numbers: no rounded decimal text in
the files of tools/exact_scope.txt”.
