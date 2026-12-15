use super::dispatch;
use crate::{Error, Rounding, unwrap, value::Value};

macro_rules! relations {
    ([$($c:tt)*] [$($b:tt)*]) => {
        /// An exact conversion is defined, with fractional or out-of-range results reported as errors.
        pub $($c)* trait ExactInto<D: Value>: $($b)* dispatch::ExactDispatch<D> {}
        #[diagnostic::do_not_recommend]
        $($c)* impl<D: Value, S: $($b)* dispatch::ExactDispatch<D>> ExactInto<D> for S {}
        /// Exact conversion with a portable scalar widening. The scale must also fit for total conversion.
        pub $($c)* trait WideningInto<D: Value>:
            $($b)* ExactInto<D> + $($b)* dispatch::WideDispatch<D>
        {
        }
        #[diagnostic::do_not_recommend]
        $($c)* impl<D: Value, S: $($b)* ExactInto<D> + $($b)* dispatch::WideDispatch<D>> WideningInto<D>
            for S
        {
        }
        /// Integer quantities or positions on compatible grids.
        pub $($c)* trait RoundInto<D: Value>: $($b)* dispatch::RoundDispatch<D> {}
        #[diagnostic::do_not_recommend]
        $($c)* impl<D: Value, S: $($b)* dispatch::RoundDispatch<D>> RoundInto<D> for S {}
        /// Half-open intervals in the same frame on compatible grids.
        pub $($c)* trait SpanGridInto<D: Value>: $($b)* dispatch::GridDispatch<D> {}
        #[diagnostic::do_not_recommend]
        $($c)* impl<D: Value, S: $($b)* dispatch::GridDispatch<D>> SpanGridInto<D> for S {}
        /// Compatible floating-point values of the same precision.
        pub $($c)* trait ApproxInto<D: Value>: $($b)* dispatch::ApproxDispatch<D> {}
        #[diagnostic::do_not_recommend]
        $($c)* impl<D: Value, S: $($b)* dispatch::ApproxDispatch<D>> ApproxInto<D> for S {}

        /// Prove that both types have valid metadata and every input converts exactly.
        #[inline]
        pub const fn assert_total<S: WideningInto<D>, D: Value>() {
            <S as dispatch::WideDispatch<D>>::TOTAL
        }
        /// Prove valid metadata and representability for every input and rounding mode.
        #[inline]
        pub const fn assert_total_round<S: RoundInto<D>, D: Value>() {
            <S as dispatch::RoundDispatch<D>>::TOTAL_ROUND
        }
        /// Reject a fractional result or a value outside the destination range.
        #[inline]
        pub $($c)* fn try_exact<D: $($b)* Value>(source: impl $($b)* ExactInto<D>) -> Result<D, Error> {
            dispatch::ExactDispatch::exact(source)
        }
        #[must_use]
        /// Convert exactly after proving that every source value fits.
        #[inline]
        pub $($c)* fn total<D: $($b)* Value>(source: impl $($b)* WideningInto<D>) -> D {
            dispatch::WideDispatch::widened(source)
        }
        /// Round once on the destination grid and check the final range.
        #[inline]
        pub $($c)* fn try_round<D: $($b)* Value>(
            source: impl $($b)* RoundInto<D>,
            mode: Rounding,
        ) -> Result<D, Error> {
            dispatch::RoundDispatch::rounded(source, mode)
        }
        #[inline]
        const fn prove_total_round<S: RoundInto<D>, D: Value>(_: &S) {
            assert_total_round::<S, D>()
        }
        #[must_use]
        /// Round after proving that every mode fits for every input.
        #[inline]
        pub $($c)* fn total_round<D: $($b)* Value>(source: impl $($b)* RoundInto<D>, mode: Rounding) -> D {
            prove_total_round::<_, D>(&source);
            unwrap(dispatch::RoundDispatch::rounded(source, mode))
        }
        #[must_use]
        /// Round once and clamp to the destination range.
        #[inline]
        pub $($c)* fn saturating_round<D: $($b)* Value>(
            source: impl $($b)* RoundInto<D>,
            mode: Rounding,
        ) -> D {
            dispatch::RoundDispatch::clamped(source, mode)
        }
        /// Cover the input on the new grid. Empty cursors round down.
        #[inline]
        pub $($c)* fn try_outer<D: $($b)* Value>(source: impl $($b)* SpanGridInto<D>) -> Result<D, Error> {
            dispatch::GridDispatch::outer(source)
        }
        /// Select the largest contained interval, failing if there is no grid point.
        #[inline]
        pub $($c)* fn try_inner<D: $($b)* Value>(source: impl $($b)* SpanGridInto<D>) -> Result<D, Error> {
            dispatch::GridDispatch::inner(source)
        }
        #[must_use]
        /// Change units at the same floating-point precision.
        #[inline]
        pub $($c)* fn approx<D: $($b)* Value>(source: impl $($b)* ApproxInto<D>) -> D {
            dispatch::ApproxDispatch::approximate(source)
        }
        /// Method syntax for the free conversion functions.
        pub $($c)* trait ConvertExt: Value {
            /// Convert exactly using [`try_exact`].
            #[inline]
            fn try_exact_into<D: $($b)* Value>(self) -> Result<D, Error>
            where
                Self: $($b)* ExactInto<D>,
            {
                try_exact(self)
            }
            /// Convert every representable input using [`total`].
            #[must_use]
            #[inline]
            fn total_into<D: $($b)* Value>(self) -> D
            where
                Self: $($b)* WideningInto<D>,
            {
                total(self)
            }
            /// Round and check the result using [`try_round`].
            #[inline]
            fn try_round_into<D: $($b)* Value>(self, mode: Rounding) -> Result<D, Error>
            where
                Self: $($b)* RoundInto<D>,
            {
                try_round(self, mode)
            }
            /// Round with a static range proof using [`total_round`].
            #[must_use]
            #[inline]
            fn total_round_into<D: $($b)* Value>(self, mode: Rounding) -> D
            where
                Self: $($b)* RoundInto<D>,
            {
                total_round(self, mode)
            }
            /// Round and clamp using [`saturating_round`].
            #[must_use]
            #[inline]
            fn saturating_round_into<D: $($b)* Value>(self, mode: Rounding) -> D
            where
                Self: $($b)* RoundInto<D>,
            {
                saturating_round(self, mode)
            }
            /// Cover this span using [`try_outer`].
            #[inline]
            fn try_outer_into<D: $($b)* Value>(self) -> Result<D, Error>
            where
                Self: $($b)* SpanGridInto<D>,
            {
                try_outer(self)
            }
            /// Select a contained span using [`try_inner`].
            #[inline]
            fn try_inner_into<D: $($b)* Value>(self) -> Result<D, Error>
            where
                Self: $($b)* SpanGridInto<D>,
            {
                try_inner(self)
            }
            /// Convert a floating-point value using [`approx`].
            #[must_use]
            #[inline]
            fn approx_into<D: $($b)* Value>(self) -> D
            where
                Self: $($b)* ApproxInto<D>,
            {
                approx(self)
            }
        }
        $($c)* impl<S: Value> ConvertExt for S {}
    };
}

super::super::conditional::conditional!(relations);
