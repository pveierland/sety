use super::pairs::*;
use crate::{Error, Rounding, value::Value};

macro_rules! dispatch {
    ([$($c:tt)*] [$($b:tt)*]) => {
        pub $($c)* trait ExactDispatch<D>: Value {
            fn exact(self) -> Result<D, Error>;
        }
        $($c)* impl<D: $($b)* Value, S: $($b)* Value<Core: $($b)* Exact<D::Core>>> ExactDispatch<D>
            for S
        {
            #[inline]
            fn exact(self) -> Result<D, Error> {
                match Exact::exact(self.into_core()) {
                    Ok(x) => Ok(D::from_core(x)),
                    Err(e) => Err(e),
                }
            }
        }
        pub $($c)* trait WideDispatch<D>: Value {
            const TOTAL: ();
            fn widened(self) -> D;
        }
        $($c)* impl<D: $($b)* Value, S: $($b)* Value<Core: $($b)* Wide<D::Core>>> WideDispatch<D> for S {
            const TOTAL: () = <S::Core as Wide<D::Core>>::TOTAL;
            #[inline]
            fn widened(self) -> D {
                D::from_core(Wide::widened(self.into_core()))
            }
        }
        pub $($c)* trait RoundDispatch<D>: Value {
            fn rounded(self, mode: Rounding) -> Result<D, Error>;
            fn clamped(self, mode: Rounding) -> D;
            const TOTAL_ROUND: ();
        }
        $($c)* impl<D: $($b)* Value, S: $($b)* Value<Core: $($b)* Round<D::Core>>> RoundDispatch<D>
            for S
        {
            #[inline]
            fn rounded(self, mode: Rounding) -> Result<D, Error> {
                match Round::rounded(self.into_core(), mode) {
                    Ok(x) => Ok(D::from_core(x)),
                    Err(e) => Err(e),
                }
            }
            #[inline]
            fn clamped(self, mode: Rounding) -> D {
                D::from_core(Round::clamped(self.into_core(), mode))
            }
            const TOTAL_ROUND: () = <S::Core as Round<D::Core>>::TOTAL_ROUND;
        }
        pub $($c)* trait GridDispatch<D>: Value {
            fn inner(self) -> Result<D, Error>;
            fn outer(self) -> Result<D, Error>;
        }
        $($c)* impl<D: $($b)* Value, S: $($b)* Value<Core: $($b)* Grid<D::Core>>> GridDispatch<D> for S {
            #[inline]
            fn inner(self) -> Result<D, Error> {
                match Grid::inner(self.into_core()) {
                    Ok(x) => Ok(D::from_core(x)),
                    Err(e) => Err(e),
                }
            }
            #[inline]
            fn outer(self) -> Result<D, Error> {
                match Grid::outer(self.into_core()) {
                    Ok(x) => Ok(D::from_core(x)),
                    Err(e) => Err(e),
                }
            }
        }
        pub $($c)* trait ApproxDispatch<D>: Value {
            fn approximate(self) -> D;
        }
        $($c)* impl<D: $($b)* Value, S: $($b)* Value<Core: $($b)* Approx<D::Core>>> ApproxDispatch<D>
            for S
        {
            #[inline]
            fn approximate(self) -> D {
                D::from_core(Approx::approximate(self.into_core()))
            }
        }
    };
}

super::super::conditional::conditional!(dispatch);
