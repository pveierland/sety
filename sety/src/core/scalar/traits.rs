use ::core::{
    fmt::{Binary, Debug, Display, LowerExp, LowerHex, Octal, UpperExp, UpperHex},
    hash::Hash,
};

use super::{membership::Rows, seal};

/// A primitive integer or floating-point storage type.
///
/// This sealed trait covers Rust’s signed and unsigned integers, `f32` and
/// `f64`. Use [`ReprFor`](crate::ReprFor) when a declaration restricts which
/// of these types it accepts. To adapt an existing wrapper, implement
/// [`Value`](crate::value::Value) if it can round-trip through a core value.
pub trait Scalar:
    seal::Primitive
    + Rows
    + Copy
    + Default
    + PartialOrd
    + Debug
    + Display
    + Send
    + Sync
    + Unpin
    + ::core::panic::UnwindSafe
    + ::core::panic::RefUnwindSafe
    + 'static
{
    /// The additive identity.
    const ZERO: Self;

    /// The multiplicative identity.
    const ONE: Self;

    /// The unsigned counterpart for integers, or the same type for floats.
    type Magnitude: Scalar<Magnitude = Self::Magnitude>;
}

/// A signed integer or floating-point primitive.
pub trait SignedScalar: Scalar + Rows<Positive = ()> {}

/// A primitive integer, including pointer-sized integers.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is outside this Int family",
    note = "select a family member explicitly or suffix the literal, for example `1i64`"
)]
pub trait Int:
    seal::Integer
    + Rows<F32 = (), F64 = ()>
    + Scalar<Magnitude = Self::Unsigned>
    + Ord
    + Hash
    + LowerHex
    + UpperHex
    + Octal
    + Binary
{
    /// The unsigned integer with the same storage width.
    type Unsigned: UnsignedInt<Signed = Self::Signed>;

    /// The signed integer with the same storage width.
    type Signed: SignedInt<Unsigned = Self::Unsigned>
        + Rows<Negative = <Self::Unsigned as Rows>::Positive>;

    /// The least representable integer.
    const MIN: Self;

    /// The greatest representable integer.
    const MAX: Self;

    /// The number of bits in the stored integer.
    const BITS: u32;
}

/// A primitive unsigned integer.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is outside this UnsignedInt family",
    note = "select a family member explicitly or suffix the literal, for example `1u32`. Unsuffixed integers can fall back to `i32`"
)]
pub trait UnsignedInt: Int<Unsigned = Self> + Rows<Negative = ()> {}

/// A primitive signed integer.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is outside this SignedInt family",
    note = "select a family member explicitly or suffix the literal, for example `1i32`"
)]
pub trait SignedInt: Int<Signed = Self> + SignedScalar {}

/// A binary floating-point primitive, either f32 or f64.
#[diagnostic::on_unimplemented(
    message = "`{Self}` is outside this Float family",
    note = "select a family member explicitly or suffix the literal, for example `1f64`. Unsuffixed integers can fall back to `i32`"
)]
pub trait Float:
    SignedScalar<Magnitude = Self> + Rows<Negative = ()> + LowerExp + UpperExp
{
}

/// Every value of this integer type fits in D on every supported target.
pub trait WidensTo<D: Int>: Int + Into<D> {}
