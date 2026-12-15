use ::core::time::Duration;

use super::{
    Error, Int, Quantity, Rounding,
    convert::{self, InverseGrid},
    unit::{Nano, SameDimension, Second},
};

type Nanoseconds = Quantity<Nano<Second>, u128>;

const fn from_nanos(n: Result<Nanoseconds, Error>) -> Result<Duration, Error> {
    match n {
        Ok(x) if x.raw() <= Duration::MAX.as_nanos() => Ok(Duration::new(
            (x.raw() / 1_000_000_000) as u64,
            (x.raw() % 1_000_000_000) as u32,
        )),
        Ok(_) => Err(Error::Overflow),
        Err(e) => Err(e),
    }
}

impl<U: SameDimension<Nano<Second>>, T: Int> Quantity<U, T> {
    /// Convert to an exact number of nanoseconds. A fractional nanosecond
    /// returns [Error::Inexact] before the duration range is checked.
    #[inline]
    pub const fn try_to_duration(self) -> Result<Duration, Error> {
        from_nanos(self.try_to())
    }

    /// Round to nanoseconds and check the result against the duration range.
    /// A negative fraction can round to zero.
    #[inline]
    pub const fn try_round_to_duration(self, mode: Rounding) -> Result<Duration, Error> {
        from_nanos(self.try_round_to(mode))
    }

    /// Convert a duration to whole ticks of U, rejecting a fractional tick
    /// before checking whether the count fits in T.
    #[inline]
    pub const fn try_from_duration(d: Duration) -> Result<Self, Error> {
        match convert::exact::<InverseGrid<U, Nano<Second>>, _, T>(d.as_nanos()) {
            Ok(v) => Ok(Self::new(v)),
            Err(e) => Err(e),
        }
    }

    /// Round the complete duration to ticks of U and check that the count fits
    /// in T.
    #[inline]
    pub const fn try_round_from_duration(d: Duration, mode: Rounding) -> Result<Self, Error> {
        match convert::round::<InverseGrid<U, Nano<Second>>, _, T>(d.as_nanos(), mode) {
            Ok(v) => Ok(Self::new(v)),
            Err(e) => Err(e),
        }
    }
}

impl<U: SameDimension<Nano<Second>>, T: Int> TryFrom<Duration> for Quantity<U, T> {
    type Error = Error;

    #[inline]
    fn try_from(d: Duration) -> Result<Self, Error> {
        Self::try_from_duration(d)
    }
}

impl<U: SameDimension<Nano<Second>>, T: Int> TryFrom<Quantity<U, T>> for Duration {
    type Error = Error;

    #[inline]
    fn try_from(x: Quantity<U, T>) -> Result<Self, Error> {
        x.try_to_duration()
    }
}
