use ::core::cmp::Ordering;

use super::Sign;

/// Selects an integer neighbor of an exact result on the destination grid.
///
/// Directed modes apply to every fractional input. The nearest modes select
/// the closer integer and use the named direction or parity for exact ties.
/// For example, rounding -2.5 with [Self::NearestEven] yields -2, while
/// [Self::NearestFloor] yields -3.
#[must_use]
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum Rounding {
    /// Round toward negative infinity.
    Floor,

    /// Round toward positive infinity.
    Ceil,

    /// Discard the fractional part.
    TowardZero,

    /// Round away from zero.
    AwayFromZero,

    /// Round to the nearest integer, resolving ties toward the even neighbor.
    NearestEven,

    /// Round to the nearest integer, resolving ties toward the odd neighbor.
    NearestOdd,

    /// Round to the nearest integer, resolving ties toward negative infinity.
    NearestFloor,

    /// Round to the nearest integer, resolving ties toward positive infinity.
    NearestCeil,

    /// Round to the nearest integer, resolving ties toward zero.
    NearestTowardZero,

    /// Round to the nearest integer, resolving ties away from zero.
    NearestAwayFromZero,
}

impl Rounding {
    /// Whether a nonzero fractional part increases the truncated magnitude.
    #[inline]
    pub(super) const fn increment(self, sign: Sign, half: Ordering, odd: bool) -> bool {
        use Rounding::*;

        match self {
            Floor => matches!(sign, Sign::Negative),
            Ceil => matches!(sign, Sign::Positive),
            TowardZero => false,
            AwayFromZero => true,
            _ => match half {
                Ordering::Less => false,
                Ordering::Greater => true,
                Ordering::Equal => match self {
                    NearestEven => odd,
                    NearestOdd => !odd,
                    NearestFloor => matches!(sign, Sign::Negative),
                    NearestCeil => matches!(sign, Sign::Positive),
                    NearestTowardZero => false,
                    NearestAwayFromZero => true,
                    _ => unreachable!(),
                },
            },
        }
    }
}
