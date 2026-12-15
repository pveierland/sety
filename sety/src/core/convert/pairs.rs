use super::factor;
use crate::{
    CoreSpan, Error, Float, Frame, Int, Position, Quantity, Rate, Rounding, Unit, WidensTo,
    unit::{IntegralMultipleOf, Multiply, Per, SameDimension},
};

macro_rules! pairs {
    ([$($c:tt)*] [$($b:tt)*]) => {
        pub $($c)* trait Exact<D> {
            fn exact(self) -> Result<D, Error>;
        }
        pub $($c)* trait Wide<D> {
            const TOTAL: ();
            fn widened(self) -> D;
        }
        pub $($c)* trait Round<D> {
            const TOTAL_ROUND: ();
            fn rounded(self, m: Rounding) -> Result<D, Error>;
            fn clamped(self, m: Rounding) -> D;
        }
        pub $($c)* trait Grid<D> {
            fn outer(self) -> Result<D, Error>;
            fn inner(self) -> Result<D, Error>;
        }
        pub $($c)* trait Approx<D> {
            fn approximate(self) -> D;
        }
        $($c)* impl<U: SameDimension<V>, V: Unit, T: Int, S: Int> Exact<Quantity<V, S>>
            for Quantity<U, T>
        {
            #[inline]
            fn exact(self) -> Result<Quantity<V, S>, Error> {
                self.try_to()
            }
        }
        $($c)* impl<U: IntegralMultipleOf<V>, V: Unit, T: WidensTo<S>, S: Int> Wide<Quantity<V, S>>
            for Quantity<U, T>
        {
            const TOTAL: () = factor::<U, V>().exact::<T, S>();
            #[inline]
            fn widened(self) -> Quantity<V, S> {
                self.to()
            }
        }
        $($c)* impl<U: SameDimension<V>, V: Unit, T: Int, S: Int> Round<Quantity<V, S>>
            for Quantity<U, T>
        {
            const TOTAL_ROUND: () = factor::<U, V>().check::<T, S>();
            #[inline]
            fn rounded(self, m: Rounding) -> Result<Quantity<V, S>, Error> {
                self.try_round_to(m)
            }
            #[inline]
            fn clamped(self, m: Rounding) -> Quantity<V, S> {
                self.saturating_round_to(m)
            }
        }
        $($c)* impl<U: SameDimension<V>, V: Unit, T: Float> Approx<Quantity<V, T>> for Quantity<U, T> {
            #[inline]
            fn approximate(self) -> Quantity<V, T> {
                self.approx_to()
            }
        }
        $($c)* impl<F: Frame, U: SameDimension<V>, V: Unit<Base = F::Base>, T: Int, S: Int>
            Exact<Position<F, V, S>> for Position<F, U, T>
        {
            #[inline]
            fn exact(self) -> Result<Position<F, V, S>, Error> {
                self.try_to()
            }
        }
        $($c)* impl<F: Frame, U: IntegralMultipleOf<V>, V: Unit<Base = F::Base>, T: WidensTo<S>, S: Int>
            Wide<Position<F, V, S>> for Position<F, U, T>
        {
            const TOTAL: () = {
                factor::<U, V>().exact::<T, S>();
            };
            #[inline]
            fn widened(self) -> Position<F, V, S> {
                self.to()
            }
        }
        $($c)* impl<F: Frame, U: SameDimension<V>, V: Unit<Base = F::Base>, T: Int, S: Int>
            Round<Position<F, V, S>> for Position<F, U, T>
        {
            const TOTAL_ROUND: () = {
                factor::<U, V>().check::<T, S>();
            };
            #[inline]
            fn rounded(self, m: Rounding) -> Result<Position<F, V, S>, Error> {
                self.try_round_to(m)
            }
            #[inline]
            fn clamped(self, m: Rounding) -> Position<F, V, S> {
                self.saturating_round_to(m)
            }
        }
        $($c)* impl<F: Frame, U: SameDimension<V>, V: Unit<Base = F::Base>, T: Float>
            Approx<Position<F, V, T>> for Position<F, U, T>
        {
            #[inline]
            fn approximate(self) -> Position<F, V, T> {
                self.approx_to()
            }
        }
        $($c)* impl<F: Frame, U: SameDimension<V>, V: Unit<Base = F::Base>, T: Int, S: Int>
            Exact<CoreSpan<F, V, S>> for CoreSpan<F, U, T>
        {
            #[inline]
            fn exact(self) -> Result<CoreSpan<F, V, S>, Error> {
                self.try_to()
            }
        }
        $($c)* impl<F: Frame, U: IntegralMultipleOf<V>, V: Unit<Base = F::Base>, T: WidensTo<S>, S: Int>
            Wide<CoreSpan<F, V, S>> for CoreSpan<F, U, T>
        {
            const TOTAL: () = {
                factor::<U, V>().exact::<T, S>();
            };
            #[inline]
            fn widened(self) -> CoreSpan<F, V, S> {
                self.to()
            }
        }
        $($c)* impl<N: Unit, D: Unit, T: Int, S: Int> Exact<Rate<N, D, S>> for Rate<N, D, T> {
            #[inline]
            fn exact(self) -> Result<Rate<N, D, S>, Error> {
                self.try_cast()
            }
        }
        $($c)* impl<N: Unit, D: Unit, T: WidensTo<S>, S: Int> Wide<Rate<N, D, S>> for Rate<N, D, T> {
            const TOTAL: () = ();
            #[inline]
            fn widened(self) -> Rate<N, D, S> {
                self.cast()
            }
        }
        $($c)* impl<N: SameDimension<A>, D: Unit, A: Unit, B: SameDimension<D>, T: Float>
            Approx<Rate<A, B, T>> for Rate<N, D, T> where Per<N,A>: Multiply<Per<B,D>>
        {
            #[inline]
            fn approximate(self) -> Rate<A, B, T> {
                self.approx_to()
            }
        }
        $($c)* impl<F: Frame, U: SameDimension<V>, V: Unit<Base = F::Base>, T: Int, S: Int>
            Grid<CoreSpan<F, V, S>> for CoreSpan<F, U, T>
        {
            #[inline]
            fn outer(self) -> Result<CoreSpan<F, V, S>, Error> {
                self.try_outer_to()
            }
            #[inline]
            fn inner(self) -> Result<CoreSpan<F, V, S>, Error> {
                self.try_inner_to()
            }
        }
    };
}

super::super::conditional::conditional!(pairs);
