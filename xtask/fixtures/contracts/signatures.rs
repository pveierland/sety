//! V7 method inventory. Check signatures by calling the actual declarations
//! inside functions with the specified inputs, return types and constness.
//! Each primitive is exercised directly, through a field alias and as a
//! family member. Integer members also use both signs in the same family.
#![no_std]
#![allow(dead_code)]

use core::cmp::Ordering;
use sety::{Difference, Error, Position, Quantity, Rate, Rounding, Span, Terms, span};

macro_rules! shared {
    () => {
        // Quantities
        const _: () = {
            const fn into_core(this: Q) -> Quantity<U, T> {
                Q::into_core(this)
            }

            const fn from_core(x: Quantity<U, T>) -> Q {
                Q::from_core(x)
            }

            const fn new(x: T) -> Q {
                Q::new(x)
            }

            const fn raw(this: Q) -> T {
                Q::raw(this)
            }

            const fn min(this: Q, rhs: Q) -> Q {
                Q::min(this, rhs)
            }

            const fn max(this: Q, rhs: Q) -> Q {
                Q::max(this, rhs)
            }

            const fn is_zero(this: Q) -> bool {
                Q::is_zero(this)
            }
        };

        // Positions
        const _: () = {
            const fn into_core(this: P) -> Position<F, U, T> {
                P::into_core(this)
            }

            const fn from_core(x: Position<F, U, T>) -> P {
                P::from_core(x)
            }

            const fn new(x: T) -> P {
                P::new(x)
            }

            const fn raw(this: P) -> T {
                P::raw(this)
            }

            const fn min(this: P, rhs: P) -> P {
                P::min(this, rhs)
            }

            const fn max(this: P, rhs: P) -> P {
                P::max(this, rhs)
            }

            const fn from_offset(d: Q) -> P {
                P::from_offset(d)
            }

            const fn offset(this: P) -> Q {
                P::offset(this)
            }

            const fn is_origin(this: P) -> bool {
                P::is_origin(this)
            }
        };

        // Rates
        const _: () = {
            const fn into_core(this: R) -> Rate<U, Den, T> {
                R::into_core(this)
            }

            const fn from_core(x: Rate<U, Den, T>) -> R {
                R::from_core(x)
            }

            const fn new(x: T) -> R {
                R::new(x)
            }

            const fn raw(this: R) -> T {
                R::raw(this)
            }

            const fn min(this: R, rhs: R) -> R {
                R::min(this, rhs)
            }

            const fn max(this: R, rhs: R) -> R {
                R::max(this, rhs)
            }

            const fn from_amount_per_one(x: Amount) -> R {
                R::from_amount_per_one(x)
            }

            const fn amount_per_one(this: R) -> Amount {
                R::amount_per_one(this)
            }

            const fn is_zero(this: R) -> bool {
                R::is_zero(this)
            }
        };
    };
}

macro_rules! integer {
    () => {
        // Quantities
        const _: () = {
            const fn const_cmp(this: Q, rhs: Q) -> Ordering {
                Q::const_cmp(this, rhs)
            }

            const fn checked_clamp(this: Q, lo: Q, hi: Q) -> Option<Q> {
                Q::checked_clamp(this, lo, hi)
            }

            const fn checked_add(this: Q, d: Q) -> Option<Q> {
                Q::checked_add(this, d)
            }

            const fn checked_sub(this: Q, d: Q) -> Option<Q> {
                Q::checked_sub(this, d)
            }

            const fn saturating_add(this: Q, d: Q) -> Q {
                Q::saturating_add(this, d)
            }

            const fn saturating_sub(this: Q, d: Q) -> Q {
                Q::saturating_sub(this, d)
            }

            const fn checked_add_signed(this: Q, d: SignedDelta) -> Option<Q> {
                Q::checked_add_signed(this, d)
            }

            const fn checked_sub_signed(this: Q, d: SignedDelta) -> Option<Q> {
                Q::checked_sub_signed(this, d)
            }

            const fn saturating_add_signed(this: Q, d: SignedDelta) -> Q {
                Q::saturating_add_signed(this, d)
            }

            const fn saturating_sub_signed(this: Q, d: SignedDelta) -> Q {
                Q::saturating_sub_signed(this, d)
            }

            const fn checked_add_unsigned(this: Q, d: Extent) -> Option<Q> {
                Q::checked_add_unsigned(this, d)
            }

            const fn checked_sub_unsigned(this: Q, d: Extent) -> Option<Q> {
                Q::checked_sub_unsigned(this, d)
            }

            const fn saturating_add_unsigned(this: Q, d: Extent) -> Q {
                Q::saturating_add_unsigned(this, d)
            }

            const fn saturating_sub_unsigned(this: Q, d: Extent) -> Q {
                Q::saturating_sub_unsigned(this, d)
            }

            const fn abs_diff(this: Q, rhs: Q) -> Extent {
                Q::abs_diff(this, rhs)
            }

            const fn midpoint(this: Q, rhs: Q, mode: Rounding) -> Q {
                Q::midpoint(this, rhs, mode)
            }

            const fn checked_align(this: Q, step: Q, mode: Rounding) -> Option<Q> {
                Q::checked_align(this, step, mode)
            }

            const fn try_to_usize(this: Q) -> Result<usize, Error> {
                Q::try_to_usize(this)
            }

            const fn try_from_usize(n: usize) -> Result<Q, Error> {
                Q::try_from_usize(n)
            }

            fn checked_sum(iter: [Q; 1]) -> Option<Q> {
                Q::checked_sum(iter)
            }

            const fn checked_proportion<D: sety::Unit, S: sety::Int>(
                this: Q,
                fraction: Terms<Quantity<D, S>>,
                mode: Rounding,
            ) -> Option<Q> {
                Q::checked_proportion(this, fraction, mode)
            }

            const fn checked_signed_diff(this: Q, rhs: Q) -> Option<SignedDelta> {
                Q::checked_signed_diff(this, rhs)
            }

            const fn checked_mul(this: Q, k: T) -> Option<Q> {
                Q::checked_mul(this, k)
            }

            const fn saturating_mul(this: Q, k: T) -> Q {
                Q::saturating_mul(this, k)
            }

            const fn checked_div(this: Q, k: T, mode: Rounding) -> Option<Q> {
                Q::checked_div(this, k, mode)
            }

            const fn checked_count(this: Q, d: Q, mode: Rounding) -> Option<T> {
                Q::checked_count(this, d, mode)
            }

            const fn checked_rem_floor(this: Q, d: Q) -> Option<Q> {
                Q::checked_rem_floor(this, d)
            }

            const fn checked_rem_toward_zero(this: Q, d: Q) -> Option<Q> {
                Q::checked_rem_toward_zero(this, d)
            }

            const fn checked_scale(this: Q, factor: Terms<T>, mode: Rounding) -> Option<Q> {
                Q::checked_scale(this, factor, mode)
            }

            const fn is_multiple_of(this: Q, step: Q) -> bool {
                Q::is_multiple_of(this, step)
            }
        };

        // Positions
        const _: () = {
            const fn const_cmp(this: P, rhs: P) -> Ordering {
                P::const_cmp(this, rhs)
            }

            const fn checked_clamp(this: P, lo: P, hi: P) -> Option<P> {
                P::checked_clamp(this, lo, hi)
            }

            const fn checked_add(this: P, d: Q) -> Option<P> {
                P::checked_add(this, d)
            }

            const fn checked_sub(this: P, d: Q) -> Option<P> {
                P::checked_sub(this, d)
            }

            const fn saturating_add(this: P, d: Q) -> P {
                P::saturating_add(this, d)
            }

            const fn saturating_sub(this: P, d: Q) -> P {
                P::saturating_sub(this, d)
            }

            const fn checked_add_signed(this: P, d: SignedDelta) -> Option<P> {
                P::checked_add_signed(this, d)
            }

            const fn checked_sub_signed(this: P, d: SignedDelta) -> Option<P> {
                P::checked_sub_signed(this, d)
            }

            const fn saturating_add_signed(this: P, d: SignedDelta) -> P {
                P::saturating_add_signed(this, d)
            }

            const fn saturating_sub_signed(this: P, d: SignedDelta) -> P {
                P::saturating_sub_signed(this, d)
            }

            const fn checked_add_unsigned(this: P, d: Extent) -> Option<P> {
                P::checked_add_unsigned(this, d)
            }

            const fn checked_sub_unsigned(this: P, d: Extent) -> Option<P> {
                P::checked_sub_unsigned(this, d)
            }

            const fn saturating_add_unsigned(this: P, d: Extent) -> P {
                P::saturating_add_unsigned(this, d)
            }

            const fn saturating_sub_unsigned(this: P, d: Extent) -> P {
                P::saturating_sub_unsigned(this, d)
            }

            const fn abs_diff(this: P, rhs: P) -> Extent {
                P::abs_diff(this, rhs)
            }

            const fn midpoint(this: P, rhs: P, mode: Rounding) -> P {
                P::midpoint(this, rhs, mode)
            }

            const fn checked_align(this: P, step: Q, mode: Rounding) -> Option<P> {
                P::checked_align(this, step, mode)
            }

            const fn try_to_usize(this: P) -> Result<usize, Error> {
                P::try_to_usize(this)
            }

            const fn try_from_usize(n: usize) -> Result<P, Error> {
                P::try_from_usize(n)
            }

            const fn checked_range(this: P, length: Extent) -> Option<::core::ops::Range<P>> {
                P::checked_range(this, length)
            }

            const fn checked_offset_from(this: P, origin: P) -> Option<Q> {
                P::checked_offset_from(this, origin)
            }

            const fn saturating_offset_from(this: P, origin: P) -> Q {
                P::saturating_offset_from(this, origin)
            }

            const fn checked_signed_offset_from(this: P, origin: P) -> Option<SignedDelta> {
                P::checked_signed_offset_from(this, origin)
            }

            const fn checked_distance_from(this: P, start: P) -> Option<Extent> {
                P::checked_distance_from(this, start)
            }

            const fn saturating_distance_from(this: P, start: P) -> Extent {
                P::saturating_distance_from(this, start)
            }

            const fn is_aligned(this: P, step: Q) -> bool {
                P::is_aligned(this, step)
            }
        };

        // Spans
        const _: () = {
            const fn into_core(this: H) -> sety::CoreSpanOf<P> {
                H::into_core(this)
            }

            const fn from_core(x: sety::CoreSpanOf<P>) -> H {
                H::from_core(x)
            }

            const fn span(this: H) -> Span<P> {
                H::span(this)
            }

            const fn raw_range(this: H) -> ::core::ops::Range<T> {
                H::raw_range(this)
            }

            const fn position_range(this: H) -> ::core::ops::Range<P> {
                H::position_range(this)
            }

            const fn try_new(bounds: ::core::ops::Range<P>) -> Result<H, Error> {
                H::try_new(bounds)
            }

            const fn empty_at(p: P) -> H {
                H::empty_at(p)
            }

            const fn try_from_start_len(a: P, n: Extent) -> Result<H, Error> {
                H::try_from_start_len(a, n)
            }

            const fn start(this: H) -> P {
                H::start(this)
            }

            const fn end(this: H) -> P {
                H::end(this)
            }

            const fn len(this: H) -> Extent {
                H::len(this)
            }

            const fn is_empty(this: H) -> bool {
                H::is_empty(this)
            }

            const fn first(this: H) -> Option<P> {
                H::first(this)
            }

            const fn last(this: H) -> Option<P> {
                H::last(this)
            }

            const fn const_cmp(this: H, other: H) -> Ordering {
                H::const_cmp(this, other)
            }

            const fn checked_align_outer(this: H, step: Q) -> Option<H> {
                H::checked_align_outer(this, step)
            }

            const fn checked_align_inner(this: H, step: Q) -> Option<H> {
                H::checked_align_inner(this, step)
            }

            const fn contains(this: H, p: P) -> bool {
                H::contains(this, p)
            }

            const fn contains_span(this: H, other: H) -> bool {
                H::contains_span(this, other)
            }

            const fn overlaps(this: H, other: H) -> bool {
                H::overlaps(this, other)
            }

            const fn intersection(this: H, other: H) -> Option<H> {
                H::intersection(this, other)
            }

            const fn hull(this: H, other: H) -> H {
                H::hull(this, other)
            }

            const fn merge(this: H, other: H) -> Option<H> {
                H::merge(this, other)
            }

            const fn split_at(this: H, p: P) -> Option<(H, H)> {
                H::split_at(this, p)
            }

            const fn split_at_offset(this: H, n: Extent) -> Option<(H, H)> {
                H::split_at_offset(this, n)
            }

            const fn difference(this: H, other: H) -> Difference<H> {
                H::difference(this, other)
            }

            const fn checked_add(this: H, d: Q) -> Option<H> {
                H::checked_add(this, d)
            }

            const fn checked_sub(this: H, d: Q) -> Option<H> {
                H::checked_sub(this, d)
            }

            const fn checked_add_signed(this: H, d: SignedDelta) -> Option<H> {
                H::checked_add_signed(this, d)
            }

            const fn checked_sub_signed(this: H, d: SignedDelta) -> Option<H> {
                H::checked_sub_signed(this, d)
            }

            const fn checked_add_unsigned(this: H, d: Extent) -> Option<H> {
                H::checked_add_unsigned(this, d)
            }

            const fn checked_sub_unsigned(this: H, d: Extent) -> Option<H> {
                H::checked_sub_unsigned(this, d)
            }

            const fn try_to_usize_range(this: H) -> Result<::core::ops::Range<usize>, Error> {
                H::try_to_usize_range(this)
            }

            fn relative_range(this: H, child: H) -> Option<::core::ops::Range<usize>> {
                H::relative_range(this, child)
            }

            fn iter(this: H) -> span::Iter<P> {
                H::iter(this)
            }

            fn checked_chunks(this: H, n: Extent) -> Option<span::Chunks<H>> {
                H::checked_chunks(this, n)
            }
        };

        // Rates
        const _: () = {
            const fn const_cmp(this: R, rhs: R) -> Ordering {
                R::const_cmp(this, rhs)
            }

            const fn checked_clamp(this: R, lo: R, hi: R) -> Option<R> {
                R::checked_clamp(this, lo, hi)
            }

            const fn checked_apply(this: R, count: Basis) -> Option<Amount> {
                R::checked_apply(this, count)
            }

            const fn saturating_apply(this: R, count: Basis) -> Amount {
                R::saturating_apply(this, count)
            }

            const fn checked_inverse(this: R, amount: Amount, mode: Rounding) -> Option<Basis> {
                R::checked_inverse(this, amount, mode)
            }

            const fn checked_inverse_split(this: R, amount: Amount) -> Option<(Basis, Amount)> {
                R::checked_inverse_split(this, amount)
            }
        };
    };
}

macro_rules! unsigned {
    () => {
        // Quantities
        const _: () = {
            const fn split<V: sety::unit::IntegralMultipleOf<U>>(this: Q) -> (Quantity<V, T>, Q) {
                Q::split::<V>(this)
            }
        };

        // Positions
        const _: () = {
            const fn split<V: sety::unit::IntegralMultipleOf<U>>(
                this: P,
            ) -> (Position<F, V, T>, Q) {
                P::split::<V>(this)
            }
        };
    };
}

macro_rules! to_host {
    () => {
        // Quantities
        const _: () = {
            const fn to_usize(this: Q) -> usize {
                Q::to_usize(this)
            }
        };

        // Positions
        const _: () = {
            const fn to_usize(this: P) -> usize {
                P::to_usize(this)
            }
        };

        // Spans
        const _: () = {
            const _: fn(H) -> core::ops::Range<usize> = H::to_usize_range;
        };
    };
}

macro_rules! from_host {
    () => {
        // Quantities
        const _: () = {
            const fn from_usize(n: usize) -> Q {
                Q::from_usize(n)
            }
        };

        // Positions
        const _: () = {
            const fn from_usize(n: usize) -> P {
                P::from_usize(n)
            }
        };
    };
}

macro_rules! signed {
    () => {
        // Quantities
        const _: () = {
            const fn checked_neg(this: Q) -> Option<Q> {
                Q::checked_neg(this)
            }

            const fn checked_abs(this: Q) -> Option<Q> {
                Q::checked_abs(this)
            }

            const fn unsigned_abs(this: Q) -> Extent {
                Q::unsigned_abs(this)
            }

            const fn is_negative(this: Q) -> bool {
                Q::is_negative(this)
            }

            const fn checked_split<V: sety::unit::IntegralMultipleOf<U>>(
                this: Q,
            ) -> Option<(Quantity<V, T>, Extent)> {
                Q::checked_split::<V>(this)
            }
        };

        // Positions
        const _: () = {
            const fn checked_split<V: sety::unit::IntegralMultipleOf<U>>(
                this: P,
            ) -> Option<(Position<F, V, T>, Extent)> {
                P::checked_split::<V>(this)
            }
        };

        // Rates
        const _: () = {
            const fn checked_neg(this: R) -> Option<R> {
                R::checked_neg(this)
            }

            const fn checked_abs(this: R) -> Option<R> {
                R::checked_abs(this)
            }

            const fn is_negative(this: R) -> bool {
                R::is_negative(this)
            }
        };
    };
}

macro_rules! float {
    () => {
        // Quantities
        const _: () = {
            const fn is_nan(this: Q) -> bool {
                Q::is_nan(this)
            }

            const fn is_finite(this: Q) -> bool {
                Q::is_finite(this)
            }

            const fn total_cmp(this: Q, rhs: Q) -> Ordering {
                Q::total_cmp(this, rhs)
            }

            const fn abs(this: Q) -> Q {
                Q::abs(this)
            }

            const fn add(this: Q, rhs: Q) -> Q {
                Q::add(this, rhs)
            }

            const fn sub(this: Q, rhs: Q) -> Q {
                Q::sub(this, rhs)
            }

            const fn neg(this: Q) -> Q {
                Q::neg(this)
            }

            const fn mul(this: Q, factor: T) -> Q {
                Q::mul(this, factor)
            }

            const fn div(this: Q, divisor: T) -> Q {
                Q::div(this, divisor)
            }

            const fn count(this: Q, step: Q) -> T {
                Q::count(this, step)
            }

            const fn rem(this: Q, step: Q) -> Q {
                Q::rem(this, step)
            }

            const fn abs_diff(this: Q, other: Q) -> Q {
                Q::abs_diff(this, other)
            }

            const fn float_midpoint(this: Q, other: Q) -> Q {
                Q::float_midpoint(this, other)
            }
        };

        // Positions
        const _: () = {
            const fn is_nan(this: P) -> bool {
                P::is_nan(this)
            }

            const fn is_finite(this: P) -> bool {
                P::is_finite(this)
            }

            const fn total_cmp(this: P, rhs: P) -> Ordering {
                P::total_cmp(this, rhs)
            }

            const fn add(this: P, d: Q) -> P {
                P::add(this, d)
            }

            const fn sub(this: P, d: Q) -> P {
                P::sub(this, d)
            }

            const fn offset_from(this: P, origin: P) -> Q {
                P::offset_from(this, origin)
            }

            const fn abs_diff(this: P, other: P) -> Q {
                P::abs_diff(this, other)
            }

            const fn float_midpoint(this: P, other: P) -> P {
                P::float_midpoint(this, other)
            }
        };

        // Rates
        const _: () = {
            const fn is_nan(this: R) -> bool {
                R::is_nan(this)
            }

            const fn is_finite(this: R) -> bool {
                R::is_finite(this)
            }

            const fn total_cmp(this: R, rhs: R) -> Ordering {
                R::total_cmp(this, rhs)
            }

            const fn abs(this: R) -> R {
                R::abs(this)
            }

            const fn from_pair(amount: Amount, count: Basis) -> R {
                R::from_pair(amount, count)
            }

            const fn apply(this: R, count: Basis) -> Amount {
                R::apply(this, count)
            }

            const fn inverse(this: R, amount: Amount) -> Basis {
                R::inverse(this, amount)
            }
        };
    };
}

macro_rules! domain {
    ($module:ident, $ty:ident, $field:ident, $count:ident, $($extra:tt)*) => {
        mod $module {
            use super::*;
            type T = $ty;
            type U = sety::unit::Bit;
            type Den = sety::unit::Second;
            type Amount = Q;

            #[sety::frame(of = U)]
            struct F;
            #[sety::quantity(unit = U)]
            struct Q($field);
            #[sety::position(frame = F, delta = Q)]
            struct P($field);
            #[sety::quantity(unit = Den)]
            struct Basis($count);
            #[sety::rate(amount = Q, per = Basis)]
            struct R($field);

            shared!();
            $($extra)*
        }
    };
}

macro_rules! check {
    ($ty:ident, $alias:ident, $count:ident, $($extra:tt)*) => {
        mod $alias {
            use super::*;
            domain!(direct, $ty, $ty, $count, $($extra)*);
            domain!(alias, $ty, T, $count, $($extra)*);
        }
    };
}

macro_rules! integers {
    ($unsigned:ident, $ua:ident, $signed:ident, $sa:ident, $($host:ident),*) => {
        check!($unsigned, $ua, u32,
            #[sety::span] struct H(Span<P>);
            type Extent = Q;
            type SignedDelta = Quantity<U, $signed>;
            integer!();
            unsigned!();
            $($host!();)*
        );
        check!($signed, $sa, u32,
            #[sety::span] struct H(Span<P>);
            type Extent = Quantity<U, $unsigned>;
            type SignedDelta = Q;
            integer!();
            signed!();
        );
    };
}

integers!(u8, alias_u8, i8, alias_i8, to_host);
integers!(u16, alias_u16, i16, alias_i16, to_host);
integers!(u32, alias_u32, i32, alias_i32,);
integers!(u64, alias_u64, i64, alias_i64,);
integers!(u128, alias_u128, i128, alias_i128,);
integers!(usize, alias_usize, isize, alias_isize, to_host, from_host);
check!(f32, alias_f32, f32, float!(););
check!(f64, alias_f64, f64, float!(););

macro_rules! casts {
    ($name:ident) => {
        const _: () = {
            const fn widen<T, D>(x: $name<T>) -> $name<D>
            where
                T: sety::Int + sety::ReprFor<$name<T>> + sety::WidensTo<D>,
                D: sety::Int + sety::ReprFor<$name<D>>,
            {
                x.cast::<D>()
            }

            const fn checked<T, D>(x: $name<T>) -> Result<$name<D>, Error>
            where
                T: sety::Int + sety::ReprFor<$name<T>>,
                D: sety::Int + sety::ReprFor<$name<D>>,
            {
                x.try_cast::<D>()
            }
        };
    };
}

macro_rules! member {
    ($width:ident, $ty:ident, $($extra:tt)*) => {
        mod $width {
            use super::*;
            type T = $ty;
            type Q = Count<T>;
            type P = Point<T>;
            type R = Speed<T>;
            type Amount = Q;
            type Basis = Time<T>;
            shared!();
            $($extra)*
        }
    };
}

macro_rules! numeric_family {
    ($selection:ident, $($extra:tt)*) => {
        mod $selection {
            use super::*;
            type U = sety::unit::Bit;
            type Den = sety::unit::Second;
            #[sety::frame(of = U)] struct F;
            #[sety::quantity(unit = U, repr = $selection)] struct Count<X>(X);
            #[sety::quantity(unit = Den, repr = $selection)] struct Time<X>(X);
            #[sety::position(frame = F, delta = Count<X>, repr = inherit)]
            struct Point<X>(X);
            #[sety::rate(amount = Count<X>, per = Time<X>, repr = inherit)]
            struct Speed<X>(X);
            $($extra)*
        }
    };
}

macro_rules! integer_member {
    ($module:ident, $ty:ident, $sign:ident, $($host:ident),*) => {
        member!($module, $ty,
            type H = Area<T>;
            type Extent = <Q as sety::value::IntQuantity>::Extent;
            type SignedDelta = <Q as sety::value::IntQuantity>::SignedDelta;
            integer!();
            $sign!();
            $($host!();)*
        );
    };
}

macro_rules! unsigned_members {
    () => {
        integer_member!(a8, u8, unsigned, to_host);
        integer_member!(a16, u16, unsigned, to_host);
        integer_member!(a32, u32, unsigned,);
        integer_member!(a64, u64, unsigned,);
        integer_member!(a128, u128, unsigned,);
        integer_member!(aptr, usize, unsigned, to_host, from_host);
    };
}

macro_rules! signed_members {
    () => {
        integer_member!(s8, i8, signed,);
        integer_member!(s16, i16, signed,);
        integer_member!(s32, i32, signed,);
        integer_member!(s64, i64, signed,);
        integer_member!(s128, i128, signed,);
        integer_member!(sptr, isize, signed,);
    };
}

macro_rules! integer_family {
    ($selection:ident, $($members:ident),+) => {
        numeric_family!($selection,
            #[sety::span(repr = inherit)]
            struct Area<X>(Span<Point<X>>);
            casts!(Count);
            casts!(Point);
            casts!(Area);
            casts!(Speed);
            $($members!();)*
        );
    };
}

integer_family!(unsigned_int, unsigned_members);
integer_family!(signed_int, signed_members);
integer_family!(int, unsigned_members, signed_members);

numeric_family!(float,
    member!(single, f32, float!(););
    member!(double, f64, float!(););
);
