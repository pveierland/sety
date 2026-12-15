//! Generic access to scalar representations and their domain partners.

macro_rules! single {
    ([$($c:tt)*] $core:ty; $($params:tt)*) => {
        $($c)* impl<$($params)*> Single for $core {
            type Repr = T;
            #[inline]
            fn attach(x: T) -> Self { Self::new(x) }
            #[inline]
            fn detach(self) -> T { self.raw() }
        }
    };
}

macro_rules! bridges {
    ([$($c:tt)*] [$($b:tt)*]) => {
        use super::*;
        /// A domain value that can be converted to and from its core representation.
        pub $($c)* trait Value: Copy {
            /// The corresponding core representation, unchanged by another conversion.
            type Core: Value<Core = Self::Core>;
            /// Remove the domain wrapper.
            #[must_use]
            fn into_core(self) -> Self::Core;
            /// Restore the domain wrapper.
            #[must_use]
            fn from_core(x: Self::Core) -> Self;
        }

        // These witnesses belong to the core. A wrapper supplies only the Value bridge.
        mod repr {
            use super::super::{Frame, Position, Quantity, Rate, Scalar, Unit};

            // Value::Core already enforces idempotence. Keep this witness independent.
            pub $($c)* trait Single: Copy {
                type Repr: Scalar;
                fn attach(x: Self::Repr) -> Self;
                fn detach(self) -> Self::Repr;
            }

            single!([$($c)*] Quantity<U, T>; U: Unit, T: Scalar);
            single!([$($c)*] Position<F, U, T>; F: Frame, U: Unit<Base = F::Base>, T: Scalar);
            single!([$($c)*] Rate<AmountUnit, PerUnit, T>; AmountUnit: Unit, PerUnit: Unit, T: Scalar);

            pub trait HasUnit<U: Unit>: Single {}
            impl<U: Unit, T: Scalar> HasUnit<U> for Quantity<U, T> {}
            impl<F: Frame, U: Unit<Base = F::Base>, T: Scalar> HasUnit<U> for Position<F, U, T> {}
        }

        /// A value represented by a single primitive scalar.
        pub $($c)* trait ScalarValue: Value<Core: repr::Single<Repr = Self::Scalar>> {
            /// The primitive storage type.
            type Scalar: Scalar;
            /// Construct a value from its scalar.
            #[must_use]
            fn new(x: Self::Scalar) -> Self;
            /// Extract the scalar without changing units.
            #[must_use]
            fn raw(self) -> Self::Scalar;
        }

        $($c)* impl<V: $($b)* Value<Core: $($b)* repr::Single>> ScalarValue for V {
            /// The primitive storage type.
            type Scalar = <V::Core as repr::Single>::Repr;

            #[inline]
            fn new(x: Self::Scalar) -> Self {
                V::from_core(repr::Single::attach(x))
            }

            #[inline]
            fn raw(self) -> Self::Scalar {
                repr::Single::detach(self.into_core())
            }
        }

    };
}

super::conditional::conditional!(bridges);

/// A quantity or position with an associated displacement type.
pub trait Affine: ScalarValue<Core: repr::HasUnit<Self::Unit>> {
    /// The unit used for both coordinates and displacements.
    type Unit: Unit;

    /// The displacement that can be added to this value.
    type Delta: Quantity<Unit = Self::Unit, Scalar = Self::Scalar>;
}

/// A displacement that also acts as its own delta.
pub trait Quantity:
    Affine<Delta = Self, Core = super::Quantity<<Self as Affine>::Unit, <Self as ScalarValue>::Scalar>>
{
    /// The value with scalar zero.
    const ZERO: Self;

    /// The value with scalar one.
    const ONE: Self;
}

/// An integer displacement and its signed and unsigned counterparts.
pub trait IntQuantity: Quantity<Scalar: Int> {
    /// The smallest representable value.
    const MIN: Self;

    /// The largest representable value.
    const MAX: Self;

    /// The unsigned quantity used for distances.
    type Extent: IntQuantity<
            Unit = Self::Unit,
            Scalar = <Self::Scalar as Int>::Unsigned,
            Extent = Self::Extent,
        >;

    /// The signed quantity used for differences.
    type SignedDelta: IntQuantity<
            Unit = Self::Unit,
            Scalar = <Self::Scalar as Int>::Signed,
            SignedDelta = Self::SignedDelta,
        >;
}

/// A coordinate with a distinguished origin.
pub trait Position:
    Affine<
        Core = super::Position<Self::Frame, <Self as Affine>::Unit, <Self as ScalarValue>::Scalar>,
        Unit: Unit<Base = <Self::Frame as Frame>::Base>,
    >
{
    /// The coordinate at zero.
    const ORIGIN: Self;

    /// The coordinate system containing the origin.
    type Frame: Frame;

    // Diagnostic only. The core override renders its unit structurally.
    #[doc(hidden)]
    fn __sety_fmt_position(f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.write_str(::core::any::type_name::<Self>())
    }
}

/// A position with an integer coordinate and integer displacement.
pub trait IntPosition: Position<Scalar: Int, Delta: IntQuantity> {
    /// The smallest representable coordinate.
    const MIN: Self;

    /// The greatest representable coordinate.
    const MAX: Self;
}

/// The unsigned distance type selected by the point's displacement.
pub type ExtentOf<P> = <<P as Affine>::Delta as IntQuantity>::Extent;

/// The signed difference type selected by the point's displacement.
pub type SignedDeltaOf<P> = <<P as Affine>::Delta as IntQuantity>::SignedDelta;

/// A validated half-open interval with a designated point type.
pub trait Span: Value<Core = CoreSpanOf<Self::Position>> {
    /// The nominal role of both endpoints.
    type Position: IntPosition;
}

/// A mapping between a basis quantity and an amount.
pub trait Rate:
    ScalarValue<
    Core = super::Rate<
        <Self::Amount as Affine>::Unit,
        <Self::Basis as Affine>::Unit,
        <Self as ScalarValue>::Scalar,
    >,
>
{
    /// Result of applying this rate to one basis tick.
    type Amount: Quantity<Scalar = Self::Scalar>;

    /// Input quantity accepted by this rate.
    type Basis: Quantity;

    /// Rate with zero amount per tick.
    const ZERO: Self;

    /// Rate with unit amount per tick.
    const ONE: Self;
}

/// An integer mapping whose basis may have an independent width.
pub trait IntRate: Rate<Scalar: Int, Amount: IntQuantity, Basis: IntQuantity> {
    /// The smallest representable rate.
    const MIN: Self;

    /// The greatest representable rate.
    const MAX: Self;
}

/// A floating-point mapping whose input and output share one scalar.
pub trait FloatRate:
    Rate<Scalar: Float, Basis: Quantity<Scalar = <Self as ScalarValue>::Scalar>>
{
}

impl<R> FloatRate for R where
    R: Rate<Scalar: Float, Basis: Quantity<Scalar = <R as ScalarValue>::Scalar>>
{
}

/// An unsigned position whose length and displacement are interchangeable.
pub trait UnsignedPosition:
    IntPosition<Scalar: UnsignedInt, Delta: IntQuantity<Extent = <Self as Affine>::Delta>>
{
}

impl<P> UnsignedPosition for P where
    P: IntPosition<Scalar: UnsignedInt, Delta: IntQuantity<Extent = <P as Affine>::Delta>>
{
}

/// A semantic UTF-8 string and its local borrowed type.
pub trait Text {
    /// Canonical owner, or the view itself for a standalone view.
    type Domain: ?Sized + Text<Domain = Self::Domain, View = Self::View>;

    /// Unsized type shared by every representation in this domain.
    type View: ?Sized + Text<Domain = Self::Domain, View = Self::View>;

    /// Borrow the same text without allocating or changing its domain.
    #[must_use]
    fn as_view(&self) -> &Self::View;
}

/// A semantic string of arbitrary bytes and its local borrowed type.
pub trait ByteString {
    /// Canonical owner, or the view itself for a standalone view.
    type Domain: ?Sized + ByteString<Domain = Self::Domain, View = Self::View>;

    /// Unsized type shared by every representation in this domain.
    type View: ?Sized + ByteString<Domain = Self::Domain, View = Self::View>;

    /// Borrow the same bytes without allocating or changing their domain.
    #[must_use]
    fn as_view(&self) -> &Self::View;
}
