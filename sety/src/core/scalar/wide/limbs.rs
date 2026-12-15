//! Two little-endian limbs for exact products of any two supported scalars.
use ::core::cmp::Ordering;

#[derive(Clone, Copy)]
pub(super) struct Wide(pub(super) [u128; 2]);

impl Wide {
    pub(super) const ONE: Self = Self::new(1);
    pub(super) const ZERO: Self = Self::new(0);

    pub(super) const fn new(n: u128) -> Self {
        Self([n, 0])
    }

    #[inline]
    pub(super) const fn cmp(self, other: Self) -> Ordering {
        let [a, b] = self.0;
        let [x, y] = other.0;

        if b < y || (b == y && a < x) {
            Ordering::Less
        } else if b == y && a == x {
            Ordering::Equal
        } else {
            Ordering::Greater
        }
    }

    // Callers establish that the mathematical results are in range.
    #[inline]
    pub(super) const fn add(self, rhs: Self) -> Self {
        let (low, carry) = self.0[0].overflowing_add(rhs.0[0]);
        Self([low, self.0[1] + rhs.0[1] + carry as u128])
    }

    #[inline]
    pub(super) const fn sub(self, rhs: Self) -> Self {
        let (low, borrow) = self.0[0].overflowing_sub(rhs.0[0]);
        Self([low, self.0[1] - rhs.0[1] - borrow as u128])
    }

    // The division normalizer shifts by at most one limb, inclusive.
    #[cfg(test)]
    pub(super) const fn shl(self, n: u32) -> Self {
        let [a, b] = self.0;

        match n {
            0 => self,
            128 => Self([0, a]),
            _ => Self([a << n, (b << n) | (a >> (128 - n))]),
        }
    }

    pub(super) const fn shr(self, n: u32) -> Self {
        let [a, b] = self.0;

        match n {
            0 => self,
            128 => Self([b, 0]),
            _ => Self([(a >> n) | (b << (128 - n)), b >> n]),
        }
    }

    // The two cross products include a carry of at most one digit.
    // u128::carrying_mul is not const at the minimum Rust version.
    #[inline]
    pub(super) const fn product(a: u128, b: u128) -> Self {
        let mask = u64::MAX as u128;
        let low = (a & mask) * (b & mask);
        let cross = (a >> 64) * (b & mask) + (low >> 64);
        let mid = (a & mask) * (b >> 64) + (cross & mask);
        let high = (a >> 64) * (b >> 64) + (cross >> 64) + (mid >> 64);
        Self([(low & mask) | (mid << 64), high])
    }
}
