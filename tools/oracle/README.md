# tools/oracle

Python tools that make the fixtures. They need mpmath and numpy (the oracle environment
`ricemath-oracles` of the owner's machine has them). The gate does not run them; it checks their output
with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | The oracle: route O (the closed form of each relation in mpmath at 60 digits), route S (an independent mpmath calculation: unit-ray traces and mpmath matrix products, complex `q` arithmetic, the self-consistent `q` of a cavity round trip, Newton's lens equation, an exact ray trace for `S_I` and the stop-shift relations) and route X (numpy float64 of the textbook form). |
| `mirror.py` | A float64 and float32 mirror (numpy) of the methods of the crate and of the stub module docs. It sets the tolerance factor `k` of each row. It is not code under test. |
| `gen_fixtures.py` | The grids, the input error rows, the scales and the tolerance factors. Writes `values.tsv`, `values_f32.tsv` and `MANIFEST`. It stops when routes O and S differ, when the mirror gives no finite value where the oracle has one, or when an exact row of the mirror differs. |

Run from the repository root (about 10 seconds):

```
nice -n 10 <oracle python> -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py`, `mirror.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate
fails until the generator is run again. Function rows do not run it and do not edit this directory.
