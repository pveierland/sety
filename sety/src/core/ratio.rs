use super::{Error, fmt::pad_field, value};

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
#[must_use = "supply a denominator with .over(...)"]
/// A numerator awaiting its denominator.
pub struct Numerator<T>(T);

/// Starts a ratio without dividing or rounding its terms.
pub const fn numerator<T>(value: T) -> Numerator<T> {
    Numerator(value)
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
#[must_use]
/// An ordered pair of numerator and denominator values, retained verbatim.
pub struct Terms<T> {
    numerator: T,
    denominator: T,
}

impl<T: Copy> Numerator<T> {
    /// Pairs the numerator with this denominator without evaluating the
    /// quotient.
    pub const fn over(self, denominator: T) -> Terms<T> {
        Terms {
            numerator: self.0,
            denominator,
        }
    }
}

impl<T: Copy> Terms<T> {
    #[must_use]
    /// Returns the stored numerator.
    pub const fn numerator(self) -> T {
        self.numerator
    }

    #[must_use]
    /// Returns the stored denominator.
    pub const fn denominator(self) -> T {
        self.denominator
    }
}

impl<Q: value::Quantity> Terms<Q> {
    /// Removes both nominal quantity wrappers.
    pub fn into_core(self) -> Terms<Q::Core> {
        numerator(self.numerator.into_core()).over(self.denominator.into_core())
    }
}

impl Terms<u128> {
    /// Reduces these terms, rejecting either term being zero.
    pub const fn try_ratio(self) -> Result<Ratio, Error> {
        Ratio::reduce(self.numerator, self.denominator)
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
#[must_use]
/// A positive rational scale with coprime `u128` terms.
pub struct Ratio {
    numerator: ::core::num::NonZeroU128,
    denominator: ::core::num::NonZeroU128,
}

impl Ratio {
    /// The multiplicative identity.
    pub const ONE: Self = Self {
        numerator: ::core::num::NonZeroU128::MIN,
        denominator: ::core::num::NonZeroU128::MIN,
    };

    /// Constructs a ratio with denominator one, rejecting zero.
    pub const fn try_from_integer(value: u128) -> Result<Self, Error> {
        Self::reduce(value, 1)
    }

    /// Returns the reduced terms.
    pub const fn terms(self) -> Terms<u128> {
        numerator(self.numerator()).over(self.denominator())
    }

    const fn reduce(n: u128, d: u128) -> Result<Self, Error> {
        if n == 0 || d == 0 {
            return Err(Error::InvalidRatio);
        }

        let (mut a, mut b) = (n, d);

        while b != 0 {
            (a, b) = (b, a % b);
        }

        match (
            ::core::num::NonZeroU128::new(n / a),
            ::core::num::NonZeroU128::new(d / a),
        ) {
            (Some(numerator), Some(denominator)) => Ok(Self {
                numerator,
                denominator,
            }),
            _ => Err(Error::InvalidRatio),
        }
    }

    #[must_use]
    /// Returns the reduced numerator.
    pub const fn numerator(self) -> u128 {
        self.numerator.get()
    }

    #[must_use]
    /// Returns the reduced denominator.
    pub const fn denominator(self) -> u128 {
        self.denominator.get()
    }

    /// Exchanges numerator and denominator.
    pub const fn recip(self) -> Self {
        Self {
            numerator: self.denominator,
            denominator: self.numerator,
        }
    }

    #[must_use]
    /// Divides exactly, returning `None` if the reduced result is too wide.
    pub const fn checked_div(self, rhs: Self) -> Option<Self> {
        self.checked_mul(rhs.recip())
    }

    #[must_use]
    /// Multiplies exactly, cancelling common factors before testing for
    /// overflow.
    pub const fn checked_mul(self, rhs: Self) -> Option<Self> {
        let Ok(a) = Self::reduce(self.numerator(), rhs.denominator()) else {
            return None;
        };

        let Ok(b) = Self::reduce(rhs.numerator(), self.denominator()) else {
            return None;
        };

        let Some(n) = a.numerator.checked_mul(b.numerator) else {
            return None;
        };

        let Some(d) = a.denominator.checked_mul(b.denominator) else {
            return None;
        };

        Some(Self {
            numerator: n,
            denominator: d,
        })
    }

    #[must_use]
    /// Compares the exact fractions in constant evaluation.
    pub const fn const_cmp(self, rhs: Self) -> ::core::cmp::Ordering {
        use ::core::cmp::Ordering::*;

        // Compare continued fractions, reversing the order after each
        // reciprocal.
        let (mut a, mut b) = (self.numerator(), self.denominator());

        let (mut c, mut d) = (rhs.numerator(), rhs.denominator());
        let mut reverse = false;

        loop {
            let (x, y) = (a / b, c / d);
            let (r, s) = (a % b, c % d);

            if x != y || r == 0 || s == 0 {
                if x == y && r == s {
                    return Equal;
                }

                let less = if x != y { x < y } else { r == 0 };
                return if less != reverse { Less } else { Greater };
            }

            (a, b, c, d) = (b, r, d, s);
            reverse = !reverse;
        }
    }
}

impl Ord for Ratio {
    fn cmp(&self, rhs: &Self) -> ::core::cmp::Ordering {
        self.const_cmp(*rhs)
    }
}

impl PartialOrd for Ratio {
    fn partial_cmp(&self, rhs: &Self) -> Option<::core::cmp::Ordering> {
        Some(self.cmp(rhs))
    }
}

impl ::core::fmt::Display for Ratio {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        // Both terms are nonzero. A fractional denominator adds one slash.
        pad_field(
            f,
            ::core::fmt::Alignment::Right,
            || {
                let digits = 1 + self.numerator.ilog10();

                Ok(if self.denominator() == 1 {
                    digits as usize
                } else {
                    (digits + 2 + self.denominator.ilog10()) as usize
                })
            },
            |f| {
                if self.denominator() == 1 {
                    write!(f, "{}", self.numerator)
                } else {
                    write!(f, "{}/{}", self.numerator, self.denominator)
                }
            },
        )
    }
}
