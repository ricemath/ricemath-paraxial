# pyrmparaxial

Paraxial optics for Python: ABCD ray transfer matrices, Gaussian beams and the q law, two-mirror laser
cavities, lenses, cardinal points and Seidel aberrations. The package calls the ricemath-paraxial C library
through standard-library ctypes; each platform wheel holds that library in `pyrmparaxial/_lib/`.

```sh
pip install pyrmparaxial
```

```python
import pyrmparaxial as rp
```

Licence: MIT OR Apache-2.0. Source, API and examples: https://github.com/ricemath/ricemath-paraxial-rust
(file `docs/python.md`).
