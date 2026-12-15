use ::core::cmp::Ordering;

use super::Wide;

pub(super) struct Division {
    pub(super) quotient: Wide,
    pub(super) remainder: Wide,
}

impl Wide {
    /// Divide by a nonzero magnitude. The quotient can occupy every limb.
    pub(super) const fn div(self, d: Self) -> Division {
        if matches!(self.cmp(d), Ordering::Less) {
            return Division {
                quotient: Self::ZERO,
                remainder: self,
            };
        }

        if d.0[1] == 0 {
            let divisor = d.0[0];

            if self.0[1] == 0 {
                return Division {
                    quotient: Self::new(self.0[0] / divisor),
                    remainder: Self::new(self.0[0] % divisor),
                };
            }

            if divisor.is_power_of_two() {
                let shift = divisor.trailing_zeros();

                return Division {
                    quotient: self.shr(shift),
                    remainder: Self::new(self.0[0] & (divisor - 1)),
                };
            }

            return self.div_limb(divisor);
        }

        self.div_large(d)
    }

    // Process one base-2^64 digit at a time, so the trial division uses at
    // most 128 bits. Single-digit divisors require no normalization.
    const fn div_limb(self, divisor: u128) -> Division {
        let mut quotient = Self::ZERO;
        let mut remainder = 0u128;

        // Start with the high limb when it is already smaller than the
        // divisor. The high two quotient digits are then both zero.
        let mut index = if self.0[1] < divisor {
            remainder = self.0[1];
            2
        } else {
            4
        };

        if divisor <= u64::MAX as u128 {
            while index != 0 {
                index -= 1;
                let pair = (remainder << 64) | self.digit(index);
                quotient.0[index / 2] |= (pair / divisor) << (64 * (index % 2));
                remainder = pair % divisor;
            }
        } else {
            // Knuth's Algorithm D for a two-digit divisor. Normalize the high
            // digit so that a quotient estimate is at most two too large.
            const BASE: u128 = 1 << 64;

            let shift = divisor.leading_zeros();
            let normalized = divisor << shift;
            let high = normalized >> 64;
            let low = normalized & (BASE - 1);

            while index != 0 {
                index -= 1;
                let digit = self.digit(index);
                let prefix = (remainder << shift) | (digit >> (64 - shift));
                let tail = (digit << shift) & (BASE - 1);

                let mut estimate = if prefix >> 64 == high {
                    BASE - 1
                } else {
                    prefix / high
                };

                let mut residual = prefix - estimate * high;

                while residual < BASE && estimate * low > ((residual << 64) | tail) {
                    estimate -= 1;
                    residual += high;
                }

                // After correction the true remainder fits in two digits.
                // A third digit in the minuend cancels the subtraction borrow.
                remainder = ((residual << 64) | tail).wrapping_sub(estimate * low) >> shift;

                quotient.0[index / 2] |= estimate << (64 * (index % 2));
            }
        }

        Division {
            quotient,
            remainder: Self::new(remainder),
        }
    }

    const fn digit(self, index: usize) -> u128 {
        (self.0[index / 2] >> (64 * (index % 2))) & u64::MAX as u128
    }

    // Only scaled inverses can require a two-limb divisor. Round the
    // divisor up after shifting so the trial product cannot exceed self.
    // Keeping 128 dividend bits is sufficient for small quotients. For
    // larger quotients keep all 128 significant divisor bits instead.
    #[cold]
    const fn div_large(self, d: Self) -> Division {
        let first = self.sub(d);

        if matches!(first.cmp(d), Ordering::Less) {
            return Division {
                quotient: Self::ONE,
                remainder: first,
            };
        }

        let shift = 128 - self.0[1].leading_zeros();
        let high = d.shr(shift).0[0];

        let mut q = if high >= 1 << 63 {
            // self >= 2*d, so high + 1 fits. The rounding error in the
            // quotient is below 2^128 / (2^63)^2 = 4.
            self.shr(shift).0[0] / (high + 1)
        } else {
            let shift = 128 - d.0[1].leading_zeros();
            let dividend = self.shr(shift);

            // A rounded-up divisor of 2^128 is exactly one limb shift.
            match d.shr(shift).0[0].checked_add(1) {
                Some(den) => dividend.div_limb(den).quotient.0[0],
                None => dividend.0[1],
            }
        };

        let mut product = Self::product(q, d.0[0]);
        product.0[1] += q * d.0[1];
        let mut r = self.sub(product);

        while !matches!(r.cmp(d), Ordering::Less) {
            q += 1;
            r = r.sub(d);
        }

        Division {
            quotient: Self::new(q),
            remainder: r,
        }
    }
}
