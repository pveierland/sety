use super::*;

// All inference-facing bounds hide merge, scale and projection requirements.
/// Evidence that the product with `B` is defined.
pub trait Multiply<B: Unit>: Unit {
    /// Normalized product.
    type Output: Unit;
}

impl<A: Unit + maps::Times<B, Out: Unit>, B: Unit> Multiply<B> for A {
    type Output = <A as maps::Times<B>>::Out;
}

/// Multiplies the scales and adds exponents of matching atoms.
pub type Product<A, B> = <A as Multiply<B>>::Output;

/// Evidence that division by `B` is defined.
pub trait Divide<B: Unit>: Unit {
    // Name the projection once. SameDimension can then constrain it
    // even for a generic dividend and a concrete, scaled divisor.
    #[doc(hidden)]
    type QuotientBase: BaseUnit;

    /// Normalized quotient.
    type Output: Unit<Base = Self::QuotientBase>;
}

impl<A: Unit, B: Unit + maps::Raise<typenum::N1>> Divide<B> for A
where
    A: maps::Times<maps::Power<B, typenum::N1>, Out: Unit>,
{
    type Output = <A as maps::Times<maps::Power<B, typenum::N1>>>::Out;
    type QuotientBase = <Self::Output as Unit>::Base;
}

/// Divides the scales and subtracts the denominator's atom exponents.
pub type Per<A, B> = <A as Divide<B>>::Output;

/// Evidence that a catalog exponent can be applied to this unit.
pub trait Raise<const N: i32>: Unit {
    /// Normalized power.
    type Output: Unit;
}

#[doc(hidden)]
pub struct Exp<const N: i32>;

#[diagnostic::on_unimplemented(note = "use sety::power!(U, k) for a literal outside the catalog")]
#[doc(hidden)]
pub trait HasExponent {
    type Value;
}

macro_rules! exponents {
    ($($n:expr => $t:ident),+ $(,)?) => {$(
        impl HasExponent for Exp<{ $n }> {
            type Value = typenum::$t;
        }
    )+};
}

exponents! {
    -16 => N16, -15 => N15, -14 => N14, -13 => N13,
    -12 => N12, -11 => N11, -10 => N10, -9 => N9,
    -8 => N8, -7 => N7, -6 => N6, -5 => N5,
    -4 => N4, -3 => N3, -2 => N2, -1 => N1,
    0 => Z0,
    1 => P1, 2 => P2, 3 => P3, 4 => P4,
    5 => P5, 6 => P6, 7 => P7, 8 => P8,
    9 => P9, 10 => P10, 11 => P11, 12 => P12,
    13 => P13, 14 => P14, 15 => P15, 16 => P16,
    32 => P32, 64 => P64, 128 => P128,
}

impl<A: Unit, const N: i32> Raise<N> for A
where
    Exp<N>: HasExponent,
    A: maps::Raise<<Exp<N> as HasExponent>::Value, Out: Unit>,
{
    type Output = maps::Power<A, <Exp<N> as HasExponent>::Value>;
}

#[doc(hidden)]
pub trait RaiseBy<E>: Unit {
    type Output: Unit;
}

impl<A: Unit + maps::Raise<E, Out: Unit>, E> RaiseBy<E> for A {
    type Output = maps::Power<A, E>;
}

#[macro_export]
/// Raises a unit to a signed integer literal, including exponents outside
/// `Power`'s lookup table.
macro_rules! power {
    ($($tokens:tt)*) => { $crate::__support::fold!([$crate] power $($tokens)*) };
}

#[macro_export]
/// Constructs a dimensionless unit from one or two positive `u64` literals.
macro_rules! factor {
    ($($tokens:tt)*) => { $crate::__support::fold!([$crate] factor $($tokens)*) };
}

#[macro_export]
/// Normalizes a unit expression, folding literal factors on the host.
macro_rules! unit_expr {
    ($($tokens:tt)*) => { $crate::__support::fold!([$crate] unit_expr $($tokens)*) };
}

#[macro_export]
/// Builds a typed display label while preserving the spelling of a unit
/// expression.
macro_rules! unit_label {
    ($($tokens:tt)*) => { $crate::__support::fold!([$crate] unit_label $($tokens)*) };
}

/// A unit raised to a catalog exponent. Use `power!` for other literals.
pub type Power<A, const N: i32> = <A as Raise<N>>::Output;

/// The reciprocal unit.
pub type Inverse<A> = Power<A, -1>;

/// The product of a unit with itself.
pub type Square<A> = Power<A, 2>;

/// The third power of a unit.
pub type Cube<A> = Power<A, 3>;

/// Two units with the same canonical base and a defined quotient.
pub trait SameDimension<B: Unit>: Unit<Base = B::Base> + Divide<B, QuotientBase = One> {}

impl<A: Unit<Base = B::Base> + Divide<B, QuotientBase = One>, B: Unit> SameDimension<B> for A {}

/// A unit whose tick is a positive whole number of `B` ticks.
pub trait IntegralMultipleOf<B: Unit>: SameDimension<B> {}

impl<A: SameDimension<B>, B: Unit> IntegralMultipleOf<B> for A where
    Raw<Per<A, B>>: maps::PositivePowers
{
}

/// Evidence that two units have a common tick.
pub trait CommonWith<B: Unit>: SameDimension<B> {
    /// The greatest tick that divides both input ticks.
    type Output: Unit<Base = B::Base>;
}

impl<A: SameDimension<B> + maps::Meet<B, Out: Unit<Base = B::Base>>, B: Unit> CommonWith<B> for A {
    type Output = <A as maps::Meet<B>>::Out;
}

/// The greatest tick dividing both `A` and `B`.
pub type Common<A, B> = <A as CommonWith<B>>::Output;

#[doc(hidden)]
pub struct Literal<const N: u64>;

#[diagnostic::on_unimplemented(
    message = "no direct factor for {Self}",
    note = "use sety::factor!(n, d) for a literal outside the catalog"
)]
/// A factor available from the direct constant lookup table.
pub trait KnownFactor {
    /// Dimensionless unit for the reduced fraction.
    type Value: Unit<Base = One>;
}

/// Lookup key for a positive rational factor.
pub struct Fraction<const N: u64, const D: u64 = 1>;

impl<const N: u64, const D: u64> KnownFactor for Fraction<N, D>
where
    Literal<N>: KnownFactor,
    Literal<D>: KnownFactor,
    <Literal<N> as KnownFactor>::Value:
        Divide<<Literal<D> as KnownFactor>::Value, Output: Unit<Base = One>>,
{
    type Value = Per<<Literal<N> as KnownFactor>::Value, <Literal<D> as KnownFactor>::Value>;
}

/// Dimensionless tick of size `N / D`. Use `factor!` outside the lookup table.
pub type Factor<const N: u64, const D: u64 = 1> = <Fraction<N, D> as KnownFactor>::Value;
