/// A failed construction, conversion or arithmetic operation.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
#[non_exhaustive]
pub enum Error {
    /// The result is outside the destination range.
    Overflow,

    /// An exact conversion would require rounding.
    Inexact,

    /// The upper boundary precedes the lower boundary.
    Reversed,

    /// The interval contains no representable point on the requested grid.
    NoGridPoint,

    /// The divisor is zero.
    ZeroDivisor,

    /// A ratio has a zero numerator or denominator.
    InvalidRatio,

    /// A symbol or prefix is empty.
    EmptySymbol,

    /// The value is infinite or NaN.
    NonFinite,

    /// The one-based ordinal must be positive.
    InvalidOrdinal,

    /// A required relative scale exceeds the supported integer width.
    ScaleTooWide,

    /// The content failed validation.
    InvalidValue,
}

impl ::core::error::Error for Error {}

impl ::core::fmt::Display for Error {
    fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.write_str(match self {
            Self::Overflow => "value outside destination range",
            Self::Inexact => "conversion requires rounding",
            Self::Reversed => "end precedes start",
            Self::NoGridPoint => "interval contains no grid point",
            Self::ZeroDivisor => "division by zero",
            Self::InvalidRatio => "ratio terms must be positive",
            Self::EmptySymbol => "symbol cannot be empty",
            Self::NonFinite => "non-finite value",
            Self::ScaleTooWide => "relative scale exceeds supported precision",
            Self::InvalidValue => "invalid value",
            Self::InvalidOrdinal => "ordinal must be positive",
        })
    }
}

/// Extracts a successful value in a constant or runtime expression.
///
/// # Panics
///
/// Panics with the error variant if the result is an error.
#[track_caller]
#[inline]
pub const fn unwrap<T: Copy>(result: Result<T, Error>) -> T {
    match result {
        Ok(v) => v,
        Err(Error::Overflow) => panic!("sety::Error::Overflow"),
        Err(Error::Inexact) => panic!("sety::Error::Inexact"),
        Err(Error::Reversed) => panic!("sety::Error::Reversed"),
        Err(Error::NoGridPoint) => panic!("sety::Error::NoGridPoint"),
        Err(Error::ZeroDivisor) => panic!("sety::Error::ZeroDivisor"),
        Err(Error::InvalidRatio) => panic!("sety::Error::InvalidRatio"),
        Err(Error::EmptySymbol) => panic!("sety::Error::EmptySymbol"),
        Err(Error::NonFinite) => panic!("sety::Error::NonFinite"),
        Err(Error::ScaleTooWide) => panic!("sety::Error::ScaleTooWide"),
        Err(Error::InvalidValue) => panic!("sety::Error::InvalidValue"),
        Err(Error::InvalidOrdinal) => panic!("sety::Error::InvalidOrdinal"),
    }
}

/// A content check on a borrowed input, independent of its storage.
pub trait Validate<R: ?Sized> {
    /// The error returned unchanged by checked construction.
    type Error;

    /// Accept the complete input or report why it is invalid.
    fn validate(input: &R) -> Result<(), Self::Error>;
}
