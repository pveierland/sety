/// Convert a concrete value in a constant expression.
///
/// Use `const_convert!(source => Destination, operation)` with an optional
/// trailing comma. The source is evaluated once, followed by the
/// [`Rounding`](crate::Rounding) mode once when present. The source and
/// destination need inherent const bridges to their [core](crate::value::Value)
/// representations. Core values and sety declarations provide these.
///
/// | Operation | Result | Behavior |
/// |---|---|---|
/// | `try_exact` | `Result<Destination, Error>` | Reject fractions and overflow |
/// | `total` | `Destination` | Prove every input converts exactly |
/// | `try_round(mode)` | `Result<Destination, Error>` | Round and check the result |
/// | `total_round(mode)` | `Destination` | Prove every rounded result fits |
/// | `saturating_round(mode)` | `Destination` | Round and clamp to the destination range |
/// | `try_outer` | `Result<Destination, Error>` | Cover a span on the destination grid |
/// | `try_inner` | `Result<Destination, Error>` | Select a contained span on the destination grid |
/// | `approx` | `Destination` | Change units at the same floating-point precision |
///
/// See [`convert`](crate::convert) for the corresponding generic functions.
///
/// ```
/// use sety::{
///     Quantity, Rounding,
///     unit::{Byte, Kibi},
/// };
///
/// type Bytes = Quantity<Byte, u64>;
/// type Pages = Quantity<Kibi<Byte>, u32>;
/// const SIZE: Bytes = sety::const_convert!(Pages::new(2) => Bytes, total);
///
/// const COUNT: Result<Pages, sety::Error> =
///     sety::const_convert!(Bytes::new(1025) => Pages, try_round(Rounding::Ceil));
///
/// assert_eq!(SIZE.raw(), 2048);
/// assert_eq!(COUNT.unwrap().raw(), 2);
/// ```
#[macro_export]
macro_rules! const_convert {
    ($src:expr => $dst:ty, try_exact $(,)?) => {{
        let source = $src;
        let core = $crate::__support::require_exact::<_, $dst>(&source, source.into_core());
        let converted: ::core::result::Result<<$dst as $crate::value::Value>::Core, $crate::Error> =
            core.try_to();
        match converted {
            ::core::result::Result::Ok(x) => {
                let value: $dst = <$dst>::from_core(x);
                ::core::result::Result::Ok(value)
            }
            ::core::result::Result::Err(e) => ::core::result::Result::Err(e),
        }
    }};
    ($src:expr => $dst:ty, total $(,)?) => {{
        let source = $src;
        let core = $crate::__support::require_wide::<_, $dst>(&source, source.into_core());
        let converted: <$dst as $crate::value::Value>::Core = core.to();
        let value: $dst = <$dst>::from_core(converted);
        value
    }};
    ($src:expr => $dst:ty, try_round($mode:expr) $(,)?) => {{
        let source = $src;
        let mode: $crate::Rounding = $mode;
        let core = $crate::__support::require_round::<_, $dst>(&source, source.into_core());
        let converted: ::core::result::Result<<$dst as $crate::value::Value>::Core, $crate::Error> =
            core.try_round_to(mode);
        match converted {
            ::core::result::Result::Ok(x) => {
                let value: $dst = <$dst>::from_core(x);
                ::core::result::Result::Ok(value)
            }
            ::core::result::Result::Err(e) => ::core::result::Result::Err(e),
        }
    }};
    ($src:expr => $dst:ty, total_round($mode:expr) $(,)?) => {{
        let source = $src;
        let mode: $crate::Rounding = $mode;
        let core = $crate::__support::require_round::<_, $dst>(&source, source.into_core());
        let converted: <$dst as $crate::value::Value>::Core = core.total_round_to(mode);
        let value: $dst = <$dst>::from_core(converted);
        value
    }};
    ($src:expr => $dst:ty, saturating_round($mode:expr) $(,)?) => {{
        let source = $src;
        let mode: $crate::Rounding = $mode;
        let core = $crate::__support::require_round::<_, $dst>(&source, source.into_core());
        let converted: <$dst as $crate::value::Value>::Core = core.saturating_round_to(mode);
        let value: $dst = <$dst>::from_core(converted);
        value
    }};
    ($src:expr => $dst:ty, try_outer $(,)?) => {{
        let source = $src;
        let core = $crate::__support::require_grid::<_, $dst>(&source, source.into_core());
        let converted: ::core::result::Result<<$dst as $crate::value::Value>::Core, $crate::Error> =
            core.try_outer_to();
        match converted {
            ::core::result::Result::Ok(x) => {
                let value: $dst = <$dst>::from_core(x);
                ::core::result::Result::Ok(value)
            }
            ::core::result::Result::Err(e) => ::core::result::Result::Err(e),
        }
    }};
    ($src:expr => $dst:ty, try_inner $(,)?) => {{
        let source = $src;
        let core = $crate::__support::require_grid::<_, $dst>(&source, source.into_core());
        let converted: ::core::result::Result<<$dst as $crate::value::Value>::Core, $crate::Error> =
            core.try_inner_to();
        match converted {
            ::core::result::Result::Ok(x) => {
                let value: $dst = <$dst>::from_core(x);
                ::core::result::Result::Ok(value)
            }
            ::core::result::Result::Err(e) => ::core::result::Result::Err(e),
        }
    }};
    ($src:expr => $dst:ty, approx $(,)?) => {{
        let source = $src;
        let core = $crate::__support::require_approx::<_, $dst>(&source, source.into_core());
        let converted: <$dst as $crate::value::Value>::Core = core.approx_to();
        let value: $dst = <$dst>::from_core(converted);
        value
    }};
    ($($invalid:tt)*) => {
        ::core::compile_error!(
            "expected const_convert!(source => Destination, operation) with try_exact, total, \
             try_round(mode), total_round(mode), saturating_round(mode), try_outer, try_inner or approx"
        )
    };
}
