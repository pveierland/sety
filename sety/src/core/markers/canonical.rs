// Sparse type-level merge, scaling and rational meet.
use ::core::{
    marker::PhantomData,
    ops::{Add, Mul},
};

use core::fmt;
use typenum::*;

#[path = "prime.rs"]
mod prime;

#[doc(hidden)]
pub struct End;

#[doc(hidden)]
pub struct Term<K, E, T = End>(PhantomData<(K, E, T)>);

pub trait Prepend<K, T> {
    type Out;
}

impl<K, T> Prepend<K, T> for Z0 {
    type Out = T;
}

impl<K, T, N: Unsigned + NonZero> Prepend<K, T> for PInt<N> {
    type Out = Term<K, Self, T>;
}

impl<K, T, N: Unsigned + NonZero> Prepend<K, T> for NInt<N> {
    type Out = Term<K, Self, T>;
}

// Compute the comparison separately so each step uses a single nested
// trait obligation. Alternating Merge and Step would exhaust rustc's
// default recursion limit on a product of 64 independent declarations.
pub trait Heads<R> {
    type Order;
}

pub struct Stop;

impl<R> Heads<R> for End {
    type Order = Stop;
}

impl<K, E, T> Heads<End> for Term<K, E, T> {
    type Order = Stop;
}

impl<K: Ordered, E, T, J: Ordered, F, U> Heads<Term<J, F, U>> for Term<K, E, T>
where
    K::Key: CompareKey<J::Key>,
{
    type Order = <K::Key as CompareKey<J::Key>>::Out;
}

pub trait Merge<R, O = <Self as Heads<R>>::Order>: Heads<R> {
    type Out;
}

impl<R> Merge<R, Stop> for End {
    type Out = R;
}

impl<K, E, T> Merge<End, Stop> for Term<K, E, T> {
    type Out = Self;
}

impl<K, E, T, R> Merge<R, Less> for Term<K, E, T>
where
    Self: Heads<R, Order = Less>,
    T: Heads<R> + Merge<R>,
{
    type Out = Term<K, E, T::Out>;
}

impl<K, E, T, J, F, U> Merge<Term<J, F, U>, Greater> for Term<K, E, T>
where
    Self: Heads<Term<J, F, U>, Order = Greater> + Heads<U> + Merge<U>,
{
    type Out = Term<J, F, <Self as Merge<U>>::Out>;
}

#[diagnostic::on_unimplemented(
    message = "unit ordering collision between {Self} and {R}",
    note = "import one shared declaration, give distinct units different namespaces, or use named units for different element models"
)]
pub trait SameAtom<R> {}

impl<K> SameAtom<K> for K {}

impl<K, E, T, J, F, U> Merge<Term<J, F, U>, Equal> for Term<K, E, T>
where
    Self: Heads<Term<J, F, U>, Order = Equal>,
    K: SameAtom<J>,
    T: Heads<U> + Merge<U>,
    E: Add<F>,
    Sum<E, F>: Prepend<K, T::Out>,
{
    type Out = <Sum<E, F> as Prepend<K, T::Out>>::Out;
}

pub trait ScaleExponents<N> {
    type Out;
}

impl<N> ScaleExponents<N> for End {
    type Out = End;
}

impl<K, E, T, N> ScaleExponents<N> for Term<K, E, T>
where
    T: ScaleExponents<N>,
    E: Mul<N>,
    Prod<E, N>: Prepend<K, T::Out>,
{
    type Out = <Prod<E, N> as Prepend<K, T::Out>>::Out;
}

#[expect(
    clippy::type_complexity,
    reason = "The marker must be invariant in both maps"
)]
#[must_use]
#[doc(hidden)]
pub struct Form<D, M>(PhantomData<fn(D, M) -> (D, M)>);

pub trait Times<R> {
    type Out;
}

impl<D, M, E, N> Times<Form<E, N>> for Form<D, M>
where
    D: Merge<E>,
    M: Merge<N>,
{
    type Out = Form<D::Out, M::Out>;
}

pub trait Raise<N> {
    type Out;
}

impl<D, M, N> Raise<N> for Form<D, M>
where
    D: ScaleExponents<N>,
    M: ScaleExponents<N>,
{
    type Out = Form<D::Out, M::Out>;
}

pub type Power<A, N> = <A as Raise<N>>::Out;

pub trait Negative {
    type Out;
}

impl Negative for End {
    type Out = End;
}

impl<K, U: Unsigned + NonZero, T: Negative> Negative for Term<K, PInt<U>, T> {
    type Out = T::Out;
}

impl<K, U: Unsigned + NonZero, T: Negative> Negative for Term<K, NInt<U>, T> {
    type Out = Term<K, NInt<U>, T::Out>;
}

// Per prime, min(a,b) = b + min(a-b,0). The impl requires equal dimensions.
pub trait Meet<R> {
    type Out;
}

impl<D, M, N> Meet<Form<D, N>> for Form<D, M>
where
    N: ScaleExponents<N1>,
    M: Merge<<N as ScaleExponents<N1>>::Out>,
    M::Out: Negative,
    N: Merge<<M::Out as Negative>::Out>,
{
    type Out = Form<D, <N as Merge<<M::Out as Negative>::Out>>::Out>;
}

// Keep the signed type for all arithmetic. Clamp only for the optional
// projection. Reject leading zeroes even in hand-written support types.
pub trait Canonical: Unsigned + NonZero {
    fn bits(f: &mut fmt::Formatter<'_>) -> fmt::Result;
}

impl Canonical for U1 {
    fn bits(f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("1")
    }
}

impl<N: Canonical, B: Bit> Canonical for UInt<N, B> {
    fn bits(f: &mut fmt::Formatter<'_>) -> fmt::Result {
        N::bits(f)?;
        f.write_str(if B::BOOL { "1" } else { "0" })
    }
}

fn exponent<N: Canonical + Len>(f: &mut fmt::Formatter<'_>, negative: bool) -> fmt::Result {
    if !negative && Length::<N>::USIZE == 1 {
        return Ok(());
    }

    f.write_str(if negative { "^-" } else { "^" })?;

    if Length::<N>::USIZE <= 128 {
        write!(f, "{}", N::U128)
    } else {
        f.write_str("0b")?;
        N::bits(f)
    }
}

pub trait Exponent: Integer {
    fn write(f: &mut fmt::Formatter<'_>) -> fmt::Result;
    const FOR_PROJECTION: i128;
}

impl<N: Canonical + Len> Exponent for PInt<N> {
    const FOR_PROJECTION: i128 = if Length::<N>::USIZE > 7 {
        128
    } else {
        N::U8 as i128
    };

    fn write(f: &mut fmt::Formatter<'_>) -> fmt::Result {
        exponent::<N>(f, false)
    }
}

impl<N: Canonical + Len> Exponent for NInt<N> {
    const FOR_PROJECTION: i128 = if Length::<N>::USIZE > 7 {
        -128
    } else {
        -(N::U8 as i128)
    };

    fn write(f: &mut fmt::Formatter<'_>) -> fmt::Result {
        exponent::<N>(f, true)
    }
}

pub trait PositivePowers {}
impl PositivePowers for End {}
impl<K, N: Unsigned + NonZero, T: PositivePowers> PositivePowers for Term<K, PInt<N>, T> {}

// A key determines ordering only. Equal keys with unequal tags cannot
// select the Equal step. The marker remains in the normalized dimension.
pub trait Ordered {
    type Key: Key;
}

impl<U: Unsigned, B: Bit> Ordered for UInt<U, B> {
    type Key = Self;
}

#[doc(hidden)]
pub struct By<A>(PhantomData<fn(A) -> A>);

impl<A: super::Atom> Ordered for By<A> {
    type Key = A::Key;
}

// Project each side independently. A denominator or numerator outside u128
// still provides enough information to decide every exact integer conversion.
// Each adjacent pair must be strictly increasing. This also rejects
// duplicate keys whose nominal tags happen to differ.
pub trait After<K> {}

impl<K> After<K> for End {}

impl<K: Ordered, J: Ordered, E, T> After<K> for Term<J, E, T> where
    K::Key: CompareKey<J::Key, Out = Less>
{
}

pub trait ScaleMap: 'static {
    const VALID: ();
    fn factors(f: &mut fmt::Formatter<'_>) -> fmt::Result;
    const NUM: Option<u128>;
    const DEN: Option<u128>;
}

impl ScaleMap for End {
    const DEN: Option<u128> = Some(1);
    const NUM: Option<u128> = Some(1);
    const VALID: () = ();

    fn factors(_: &mut fmt::Formatter<'_>) -> fmt::Result {
        Ok(())
    }
}

const fn extend(x: Option<u128>, base: u128, p: u128) -> Option<u128> {
    let Some(x) = x else { return None };

    if p >= 128 {
        return None;
    }

    match base.checked_pow(p as u32) {
        Some(v) => x.checked_mul(v),
        None => None,
    }
}

impl<
    K: Canonical + Cmp<U1, Output = Greater> + Len<Output: IsLessOrEqual<U64, Output = B1>>,
    E: Exponent,
    T: ScaleMap + After<K>,
> ScaleMap for Term<K, E, T>
{
    const DEN: Option<u128> = {
        let () = Self::VALID;

        if E::FOR_PROJECTION < 0 {
            extend(T::DEN, K::U128, E::FOR_PROJECTION.unsigned_abs())
        } else {
            T::DEN
        }
    };

    const NUM: Option<u128> = {
        let () = Self::VALID;

        if E::FOR_PROJECTION > 0 {
            extend(T::NUM, K::U128, E::FOR_PROJECTION as u128)
        } else {
            T::NUM
        }
    };

    const VALID: () = {
        assert!(prime::is_prime(K::U64), "sety: scale key must be prime");
        let () = T::VALID;
    };

    fn factors(f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", K::U64)?;
        E::write(f)?;

        if T::NUM != Some(1) || T::DEN != Some(1) {
            f.write_str(" × ")?
        }

        T::factors(f)
    }
}

pub trait DimensionList: 'static {
    fn atoms(f: &mut fmt::Formatter<'_>) -> fmt::Result;
    const EMPTY: bool;
    const ATOM: Option<(u8, Option<super::Symbol>)>;
}

impl DimensionList for End {
    const ATOM: Option<(u8, Option<super::Symbol>)> = None;
    const EMPTY: bool = true;

    fn atoms(_: &mut fmt::Formatter<'_>) -> fmt::Result {
        Ok(())
    }
}

impl<A: super::Atom, E: Exponent, T: DimensionList + After<By<A>>> DimensionList
    for Term<By<A>, E, T>
{
    const ATOM: Option<(u8, Option<super::Symbol>)> = if E::FOR_PROJECTION == 1 && T::EMPTY {
        Some((<A as super::seal::Atom>::CATALOG, A::SYMBOL))
    } else {
        None
    };

    const EMPTY: bool = false;

    fn atoms(f: &mut fmt::Formatter<'_>) -> fmt::Result {
        A::name(f)?;
        E::write(f)?;

        if !T::EMPTY {
            f.write_str(" × ")?
        }

        T::atoms(f)
    }
}

// Keep each fingerprint byte as a const until the comparison reaches
// that byte. Most comparisons only need the first byte. A declaration
// alone needs no type-level binary expansion of its fingerprint.
pub trait Key: 'static {}

pub trait UserKey: Key {}
impl<const N: usize, T: Key> UserKey for Word<N, T> {}
impl<N: Unsigned> Key for N {}

#[doc(hidden)]
pub struct Word<const N: usize, T>(PhantomData<T>);

#[doc(hidden)]
pub struct Nil;

impl Key for Nil {}
impl<const N: usize, T: Key> Key for Word<N, T> {}

pub trait CompareKey<R> {
    type Out;
}

impl<A: Unsigned + Cmp<B>, B: Unsigned> CompareKey<B> for A {
    type Out = Compare<A, B>;
}

impl<const N: usize, T: Key, B: Unsigned> CompareKey<B> for Word<N, T> {
    type Out = Greater;
}

impl<A: Unsigned, const N: usize, T: Key> CompareKey<Word<N, T>> for A {
    type Out = Less;
}

impl CompareKey<Nil> for Nil {
    type Out = Equal;
}

pub trait More<L, R> {
    type Out;
}

impl<L, R> More<L, R> for Greater {
    type Out = Greater;
}

impl<L, R> More<L, R> for Less {
    type Out = Less;
}

impl<L: CompareKey<R>, R> More<L, R> for Equal {
    type Out = L::Out;
}

impl<const N: usize, T: Key, const M: usize, Tail: Key> CompareKey<Word<M, Tail>> for Word<N, T>
where
    Const<N>: ToUInt,
    Const<M>: ToUInt,
    U<N>: Cmp<U<M>>,
    Compare<U<N>, U<M>>: More<T, Tail>,
{
    type Out = <Compare<U<N>, U<M>> as More<T, Tail>>::Out;
}

impl<D, M> Copy for Form<D, M> {}

impl<D, M> Clone for Form<D, M> {
    fn clone(&self) -> Self {
        *self
    }
}

impl<D, M> Default for Form<D, M> {
    fn default() -> Self {
        Self(PhantomData)
    }
}

impl<D: DimensionList, M: ScaleMap> fmt::Debug for Form<D, M> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let ratio = <Self as super::Unit>::RATIO;

        if let (Some((id, _)), Some(r)) = (D::ATOM, ratio) {
            if let Some((name, _)) = super::catalog_entry(id, r) {
                return f.write_str(name);
            }

            if let Some((_, _, p)) = super::byte_prefix(id, r) {
                return write!(f, "{p}<Byte>");
            }

            if let Some((_, p)) = super::prefix::descriptor(r) {
                write!(f, "{p}<")?;
                D::atoms(f)?;
                return f.write_str(">");
            }
        }

        match ratio {
            Some(super::Ratio::ONE) if D::EMPTY => return f.write_str("One"),
            Some(super::Ratio::ONE) => return D::atoms(f),
            Some(r) => write!(f, "{r}")?,
            None => M::factors(f)?,
        }

        if !D::EMPTY {
            f.write_str(" × ")?
        }

        D::atoms(f)
    }
}

impl<D, M> PartialEq for Form<D, M> {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}

impl<D, M> core::cmp::Eq for Form<D, M> {}

impl<D, M> PartialOrd for Form<D, M> {
    fn partial_cmp(&self, other: &Self) -> Option<core::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl<D, M> core::cmp::Ord for Form<D, M> {
    fn cmp(&self, _: &Self) -> core::cmp::Ordering {
        core::cmp::Ordering::Equal
    }
}

impl<D, M> core::hash::Hash for Form<D, M> {
    fn hash<H: core::hash::Hasher>(&self, _: &mut H) {}
}
