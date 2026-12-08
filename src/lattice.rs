//! Coordinates: the free abelian group ℤ^MAX_RANK and integer matrices between such groups.

use std::fmt;
use std::ops::{Add, AddAssign, Mul, Neg, Sub, SubAssign};

/// The largest rank a system may have. Eight covers just intonation up to the 19-limit.
pub const MAX_RANK: usize = 8;

/// An element of ℤ^MAX_RANK. A system of rank r uses the first r coordinates; the rest stay zero.
#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Default)]
pub struct LatticeVector(pub [i64; MAX_RANK]);

impl LatticeVector {
    /// The zero vector.
    pub const ZERO: LatticeVector = LatticeVector([0; MAX_RANK]);

    /// `m` steps along coordinate axis `k`.
    pub const fn along_axis(k: usize, m: i64) -> LatticeVector {
        let mut c = [0; MAX_RANK];
        c[k] = m;
        LatticeVector(c)
    }

    /// A vector from its leading coordinates.
    pub fn from_coordinates(xs: &[i64]) -> LatticeVector {
        assert!(xs.len() <= MAX_RANK, "at most {MAX_RANK} coordinates");
        let mut c = [0; MAX_RANK];
        c[..xs.len()].copy_from_slice(xs);
        LatticeVector(c)
    }

    /// Coordinate `k`.
    pub fn coordinate(&self, k: usize) -> i64 {
        self.0[k]
    }

    /// True when every coordinate is zero.
    pub fn is_zero(&self) -> bool {
        self.0.iter().all(|&x| x == 0)
    }

    /// The inner product with real weights (used by linear tunings).
    pub fn weighted_sum(&self, w: &[f64; MAX_RANK]) -> f64 {
        self.0.iter().zip(w).map(|(&x, &y)| x as f64 * y).sum()
    }
}

impl fmt::Debug for LatticeVector {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let last = self.0.iter().rposition(|&x| x != 0).map_or(1, |k| k + 1);
        f.debug_list().entries(&self.0[..last]).finish()
    }
}

impl Add for LatticeVector {
    type Output = LatticeVector;
    fn add(self, o: LatticeVector) -> LatticeVector {
        LatticeVector(std::array::from_fn(|k| self.0[k] + o.0[k]))
    }
}

impl Sub for LatticeVector {
    type Output = LatticeVector;
    fn sub(self, o: LatticeVector) -> LatticeVector {
        LatticeVector(std::array::from_fn(|k| self.0[k] - o.0[k]))
    }
}

impl Neg for LatticeVector {
    type Output = LatticeVector;
    fn neg(self) -> LatticeVector {
        LatticeVector(self.0.map(|x| -x))
    }
}

impl Mul<i64> for LatticeVector {
    type Output = LatticeVector;
    fn mul(self, n: i64) -> LatticeVector {
        LatticeVector(self.0.map(|x| n * x))
    }
}

impl AddAssign for LatticeVector {
    fn add_assign(&mut self, o: LatticeVector) {
        *self = *self + o;
    }
}

impl SubAssign for LatticeVector {
    fn sub_assign(&mut self, o: LatticeVector) {
        *self = *self - o;
    }
}

/// An integer matrix sending ℤ^cols to ℤ^rows, with both at most MAX_RANK.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct IntegerMatrix {
    rows: usize,
    cols: usize,
    m: [[i64; MAX_RANK]; MAX_RANK],
}

impl IntegerMatrix {
    /// A matrix from its rows. Every row must have the same length.
    pub fn from_rows(rows: &[&[i64]]) -> IntegerMatrix {
        let cols = rows.first().map_or(0, |r| r.len());
        assert!(
            rows.len() <= MAX_RANK && cols <= MAX_RANK,
            "at most {MAX_RANK} rows and columns"
        );
        let mut m = [[0; MAX_RANK]; MAX_RANK];
        for (i, r) in rows.iter().enumerate() {
            assert_eq!(r.len(), cols, "rows of different lengths");
            m[i][..cols].copy_from_slice(r);
        }
        IntegerMatrix {
            rows: rows.len(),
            cols,
            m,
        }
    }

    /// The n × n identity.
    pub fn identity(n: usize) -> IntegerMatrix {
        assert!(n <= MAX_RANK);
        let mut m = [[0; MAX_RANK]; MAX_RANK];
        for (k, row) in m.iter_mut().enumerate().take(n) {
            row[k] = 1;
        }
        IntegerMatrix {
            rows: n,
            cols: n,
            m,
        }
    }

    /// n × n scalar matrix.
    pub fn scalar(n: usize, s: i64) -> IntegerMatrix {
        let mut out = IntegerMatrix::identity(n);
        for (k, row) in out.m.iter_mut().enumerate().take(n) {
            row[k] = s;
        }
        out
    }

    /// Number of rows (rank of the target).
    pub fn rows(&self) -> usize {
        self.rows
    }

    /// Number of columns (rank of the source).
    pub fn cols(&self) -> usize {
        self.cols
    }

    /// Entry (row r, column c).
    pub fn entry(&self, r: usize, c: usize) -> i64 {
        self.m[r][c]
    }

    /// Column `c` as a vector.
    pub fn column(&self, c: usize) -> LatticeVector {
        LatticeVector(std::array::from_fn(|r| {
            if r < self.rows { self.m[r][c] } else { 0 }
        }))
    }

    /// M v, reading the first `cols` coordinates of v.
    pub fn apply(&self, v: &LatticeVector) -> LatticeVector {
        LatticeVector(std::array::from_fn(|r| {
            if r < self.rows {
                (0..self.cols).map(|c| self.m[r][c] * v.0[c]).sum()
            } else {
                0
            }
        }))
    }

    /// The composite self ∘ other (first `other`, then `self`).
    pub fn compose(&self, other: &IntegerMatrix) -> IntegerMatrix {
        assert_eq!(self.cols, other.rows, "matrix sizes do not compose");
        let mut m = [[0; MAX_RANK]; MAX_RANK];
        for (r, row) in m.iter_mut().enumerate().take(self.rows) {
            for (c, entry) in row.iter_mut().enumerate().take(other.cols) {
                *entry = (0..self.cols).map(|k| self.m[r][k] * other.m[k][c]).sum();
            }
        }
        IntegerMatrix {
            rows: self.rows,
            cols: other.cols,
            m,
        }
    }

    /// Determinant of a square matrix (fraction-free elimination).
    pub fn determinant(&self) -> i64 {
        assert_eq!(self.rows, self.cols, "determinant of a non-square matrix");
        let n = self.rows;
        let mut a: Vec<Vec<i128>> = (0..n)
            .map(|r| (0..n).map(|c| self.m[r][c] as i128).collect())
            .collect();
        let (mut sign, mut prev) = (1i128, 1i128);
        for k in 0..n {
            if a[k][k] == 0 {
                let Some(p) = (k + 1..n).find(|&r| a[r][k] != 0) else {
                    return 0;
                };
                a.swap(k, p);
                sign = -sign;
            }
            for r in k + 1..n {
                for c in k + 1..n {
                    a[r][c] = (a[r][c] * a[k][k] - a[r][k] * a[k][c]) / prev;
                }
            }
            prev = a[k][k];
        }
        if n == 0 {
            1
        } else {
            (sign * a[n - 1][n - 1]) as i64
        }
    }

    /// A basis of the kernel { v in ℤ^cols : M v = 0 }, from unimodular column operations.
    pub fn kernel(&self) -> Vec<LatticeVector> {
        let (rows, cols) = (self.rows, self.cols);
        let mut a = self.m;
        let mut u = IntegerMatrix::identity(cols).m;
        let swap = |x: &mut [[i64; MAX_RANK]; MAX_RANK], i: usize, j: usize| {
            for row in x.iter_mut() {
                row.swap(i, j);
            }
        };
        let axpy = |x: &mut [[i64; MAX_RANK]; MAX_RANK], dst: usize, q: i64, src: usize| {
            for row in x.iter_mut() {
                row[dst] -= q * row[src];
            }
        };
        let mut p = 0;
        for r in 0..rows {
            if p >= cols {
                break;
            }
            loop {
                let pick = (p..cols)
                    .filter(|&c| a[r][c] != 0)
                    .min_by_key(|&c| a[r][c].abs());
                let Some(b) = pick else { break };
                swap(&mut a, p, b);
                swap(&mut u, p, b);
                let mut clear = true;
                for c in p + 1..cols {
                    if a[r][c] != 0 {
                        let q = a[r][c] / a[r][p];
                        axpy(&mut a, c, q, p);
                        axpy(&mut u, c, q, p);
                        clear &= a[r][c] == 0;
                    }
                }
                if clear {
                    p += 1;
                    break;
                }
            }
        }
        (p..cols)
            .map(|c| LatticeVector(std::array::from_fn(|r| if r < cols { u[r][c] } else { 0 })))
            .collect()
    }
}

impl fmt::Debug for IntegerMatrix {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_list()
            .entries((0..self.rows).map(|r| &self.m[r][..self.cols]))
            .finish()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kernel_of_a_val() {
        let m = IntegerMatrix::from_rows(&[&[7, 12]]);
        let k = m.kernel();
        assert_eq!(k.len(), 1);
        assert!(m.apply(&k[0]).is_zero());
        assert_eq!(k[0].0[0].abs(), 12);
        assert_eq!(k[0].0[1].abs(), 7);
    }

    #[test]
    fn determinant_small() {
        assert_eq!(
            IntegerMatrix::from_rows(&[&[2, 1], &[7, 4]]).determinant(),
            1
        );
        assert_eq!(
            IntegerMatrix::from_rows(&[&[0, 1], &[1, 0]]).determinant(),
            -1
        );
        assert_eq!(
            IntegerMatrix::from_rows(&[&[1, 2, 3], &[4, 5, 6], &[7, 8, 10]]).determinant(),
            -3
        );
    }
}
