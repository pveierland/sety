use ::core::{
    cmp::Ordering,
    ops::{Div, Mul},
};

use super::{
    Error, Float, Frame, Int, Position, Quantity, Rate, Rounding, Scalar, Unit,
    convert::{Factor, Projection, factor},
    scalar,
    unit::{Multiply, Per, SameDimension},
};

macro_rules! floating {
    ($kind:ident<$($marker:ident),+>; $($bounds:tt)*) => {
        impl<$($bounds)* T: Scalar> $kind<$($marker,)+ T> {
            /// Convert the scalar to single precision using a primitive cast.
            #[inline]
            pub const fn approx_to_f32(self) -> $kind<$($marker,)+ f32> {
                $kind::new(scalar::to_f32(self.0))
            }
            /// Convert the scalar to double precision using a primitive cast.
            #[inline]
            pub const fn approx_to_f64(self) -> $kind<$($marker,)+ f64> {
                $kind::new(scalar::to_f64(self.0))
            }
        }
        impl<$($bounds)* T: Float> $kind<$($marker,)+ T> {
            /// Test for a NaN representation.
            #[must_use]
            #[inline]
            pub const fn is_nan(self) -> bool {
                scalar::to_f64(self.0).is_nan()
            }
            /// Test whether the scalar is neither infinite nor NaN.
            #[must_use]
            #[inline]
            pub const fn is_finite(self) -> bool {
                scalar::to_f64(self.0).is_finite()
            }
            /// Compare using IEEE 754 total order, including signed zeros and NaNs.
            #[must_use]
            #[inline]
            pub const fn total_cmp(self, rhs: Self) -> Ordering {
                scalar::total_cmp(self.0, rhs.0)
            }
            /// Quantize the exact binary value before checking the destination range.
            #[inline]
            pub const fn try_round<S: Int>(
                self,
                mode: Rounding,
            ) -> Result<$kind<$($marker,)+ S>, Error> {
                match scalar::quantize(scalar::to_f64(self.0), mode) {
                    Ok(v) => Ok($kind::new(v)),
                    Err(e) => Err(e),
                }
            }
        }
    };
}

floating!(Quantity<U>;U:Unit,);
floating!(Position<F,U>;F:Frame,U:Unit<Base=F::Base>,);
floating!(Rate<N,D>;N:Unit,D:Unit,);

// Choose the operation during monomorphization. A reciprocal multiply
// would round differently from a division by an integral scale.
enum ApproxScale {
    Identity,
    Mul(f64),
    Div(f64),
}

impl ApproxScale {
    const fn new(mul: f64, div: f64) -> Self {
        if mul == 1.0 && div == 1.0 {
            Self::Identity
        } else if mul == 1.0 {
            Self::Div(div)
        } else if div == 1.0 {
            Self::Mul(mul)
        } else {
            Self::Mul(mul / div)
        }
    }

    const fn units(f: Factor) -> Self {
        Self::new(f.mul as f64, f.div as f64)
    }

    // Let debug builds share the match across unit pairs of the same precision.
    #[inline]
    const fn apply<T: Float>(self, x: T) -> T {
        match self {
            Self::Identity => x,
            Self::Mul(m) => scalar::float(scalar::to_f64(x) * m),
            Self::Div(d) => scalar::float(scalar::to_f64(x) / d),
        }
    }
}

macro_rules! affine {
    ($kind:ident<$($marker:ident,)*>; $($bounds:tt)*) => {
        impl<$($bounds)* T: Float> $kind<$($marker,)* U, T> {
            /// Add a displacement using floating-point arithmetic.
            #[inline]
            pub const fn add(self, d: Quantity<U, T>) -> Self {
                Self::new(scalar::add(self.0, d.0))
            }
            /// Subtract a displacement using floating-point arithmetic.
            #[inline]
            pub const fn sub(self, d: Quantity<U, T>) -> Self {
                Self::new(scalar::sub(self.0, d.0))
            }
            /// Compute the floating-point midpoint without overflowing a finite result.
            #[inline]
            pub const fn float_midpoint(self, other: Self) -> Self {
                Self::new(scalar::float_midpoint(self.0, other.0))
            }
            /// Change units using a double-precision scale and return the original precision.
            #[inline]
            pub const fn approx_to<V: Unit>(self) -> $kind<$($marker,)* V, T> where U: SameDimension<V> {
                let scale = const { ApproxScale::units(factor::<U, V>()) };
                $kind::new(scale.apply(self.0))
            }
        }
    }
}

affine!(Quantity<>;U:Unit,);
affine!(Position<F,>;F:Frame<Base=U::Base>,U:Unit,);

impl<U: Unit, T: Float> Quantity<U, T> {
    /// Reverse the sign of the scalar.
    #[inline]
    pub const fn neg(self) -> Self {
        Self::new(scalar::neg(self.0))
    }

    /// Return the magnitude by clearing the sign bit.
    #[inline]
    pub const fn abs(self) -> Self {
        Self::new(scalar::float_abs(self.0))
    }

    /// Multiply by a scalar.
    #[inline]
    pub const fn mul(self, k: T) -> Self {
        Self::new(scalar::mul(self.0, k))
    }

    /// Divide by a scalar using IEEE 754 division.
    #[inline]
    pub const fn div(self, k: T) -> Self {
        Self::new(scalar::div(self.0, k))
    }

    /// Return the floating-point remainder of truncating division.
    #[inline]
    pub const fn rem(self, rhs: Self) -> Self {
        Self::new(scalar::rem(self.0, rhs.0))
    }

    /// Return the ratio of two quantities in the same unit.
    #[must_use]
    #[inline]
    pub const fn count(self, rhs: Self) -> T {
        scalar::div(self.0, rhs.0)
    }
}

impl<F: Frame, U: Unit<Base = F::Base>, T: Float> Position<F, U, T> {
    /// Return the displacement from the given origin.
    #[inline]
    pub const fn offset_from(self, origin: Self) -> Quantity<U, T> {
        self.offset().sub(origin.offset())
    }

    /// Translate into a frame whose origin is at `anchor`.
    #[inline]
    pub const fn relative_to<G: Frame<Base = F::Base>>(self, anchor: Self) -> Position<G, U, T> {
        Position::from_offset(self.offset_from(anchor))
    }

    /// Translate into the frame in which this origin is at `anchor`.
    #[inline]
    pub const fn anchored_at<G: Frame<Base = F::Base>>(
        self,
        anchor: Position<G, U, T>,
    ) -> Position<G, U, T> {
        Position::from_offset(self.offset().add(anchor.offset()))
    }
}

impl<N: Unit, D: Unit, T: Float> Rate<N, D, T> {
    /// Return the magnitude by clearing the sign bit.
    #[inline]
    pub const fn abs(self) -> Self {
        Self::new(scalar::float_abs(self.0))
    }

    /// Divide an amount by a count to form a rate.
    #[inline]
    pub const fn from_pair(amount: Quantity<N, T>, count: Quantity<D, T>) -> Self {
        Self::new(scalar::div(amount.0, count.0))
    }

    /// Multiply the rate by a count to obtain an amount.
    #[inline]
    pub const fn apply(self, count: Quantity<D, T>) -> Quantity<N, T> {
        Quantity::new(scalar::mul(self.0, count.0))
    }

    /// Divide an amount by this rate to obtain a count.
    #[inline]
    pub const fn inverse(self, amount: Quantity<N, T>) -> Quantity<D, T> {
        Quantity::new(scalar::div(amount.0, self.0))
    }

    /// Change units using a double-precision scale and return the original
    /// precision.
    #[inline]
    pub const fn approx_to<A: Unit, P: SameDimension<D>>(self) -> Rate<A, P, T>
    where
        N: SameDimension<A>,
        Per<N, A>: Multiply<Per<P, D>>,
    {
        let scale = const { ApproxScale::units(Projection::endpoints::<N, D, A, P>().require()) };
        Rate::new(scale.apply(self.0))
    }
}

impl<N: Unit, D: Unit, T: Float> Mul<Quantity<D, T>> for Rate<N, D, T> {
    type Output = Quantity<N, T>;

    #[inline]
    fn mul(self, count: Quantity<D, T>) -> Self::Output {
        self.apply(count)
    }
}

impl<N: Unit, D: Unit, T: Float> Div<Rate<N, D, T>> for Quantity<N, T> {
    type Output = Quantity<D, T>;

    #[inline]
    fn div(self, rate: Rate<N, D, T>) -> Self::Output {
        rate.inverse(self)
    }
}
