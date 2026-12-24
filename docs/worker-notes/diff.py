import re
import sys

sys.path.insert(0, "python")
from pyrmathparaxial import _functions, _native

h = open("capi/include/ricemath_paraxial.h").read()
x = open("capi/include/ricemath_paraxial_uncertain.h").read()
names = set(re.findall(r"rm_paraxial_(\w+)\(", h)) | {n + "_propagate" for n in re.findall(r"rm_paraxial_(\w+)_propagate\(", x)}
d = {n + s for n in _functions.SKIPPED for s in ("", "_f32")}
a = names - d
b = set(_native.PROTOTYPES)
print(sorted(a - b)[:10], sorted(b - a)[:10])
