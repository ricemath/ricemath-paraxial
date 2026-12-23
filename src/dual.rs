//! A private value with its exact derivatives with respect to `N` inputs (forward mode). It is used
//! by the `_u` forms whose formula has many steps. A comparison is made on `v` by the caller.

/// A value `v` and its derivatives `d` with respect to the `N` inputs.
#[derive(Clone, Copy)]
pub(crate) struct Dual<const N: usize> {
    pub(crate) v: f64,
    pub(crate) d: [f64; N],
}

impl<const N: usize> Dual<N> {
    pub(crate) fn constant(v: f64) -> Self {
        Self { v, d: [0.0; N] }
    }

    pub(crate) fn input(v: f64, i: usize) -> Self {
        let mut d = [0.0; N];
        if let Some(slot) = d.get_mut(i) {
            *slot = 1.0;
        }
        Self { v, d }
    }

    /// All inputs as duals, input `i` with the derivative 1 for itself.
    pub(crate) fn inputs(v: [f64; N]) -> [Self; N] {
        let mut i = 0;
        v.map(|x| {
            let r = Self::input(x, i);
            i += 1;
            r
        })
    }

    /// The value `v` with the derivative `a * self.d + b * other.d`.
    fn comb(self, other: Self, a: f64, b: f64, v: f64) -> Self {
        let mut d = [0.0; N];
        for ((out, x), y) in d.iter_mut().zip(self.d).zip(other.d) {
            *out = a * x + b * y;
        }
        Self { v, d }
    }

    pub(crate) fn add(self, o: Self) -> Self {
        self.comb(o, 1.0, 1.0, self.v + o.v)
    }

    pub(crate) fn sub(self, o: Self) -> Self {
        self.comb(o, 1.0, -1.0, self.v - o.v)
    }

    pub(crate) fn mul(self, o: Self) -> Self {
        self.comb(o, o.v, self.v, self.v * o.v)
    }

    pub(crate) fn div(self, o: Self) -> Self {
        let q = self.v / o.v;
        self.comb(o, 1.0 / o.v, -q / o.v, q)
    }

    pub(crate) fn sqrt(self) -> Self {
        let q = <f64 as crate::float::Float>::sqrt(self.v);
        self.comb(self, 0.5 / q, 0.0, q)
    }

    pub(crate) fn k(self, c: f64) -> Self {
        self.mul(Self::constant(c))
    }
}
