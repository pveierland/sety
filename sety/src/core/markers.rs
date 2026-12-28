//! The dimension and scale maps are implementation details. Public unit
//! operations expose only their normalized output and semantic bounds.
mod canonical;
mod catalog;
mod labels;
mod scale;
mod symbol;

use super::{Error, Quantity, Ratio, numerator, unwrap};
use canonical as maps;
use catalog::{byte_prefix, catalog_entry, catalog_symbol};
use maps::{By, End, Form, ScaleMap, Term};
use symbol::Node;
use typenum::U;

pub use catalog::{prefix, unit};
pub use labels::{Displayed, Label, Name, Spelling};
pub use scale::*;
pub use symbol::{Symbol, SymbolText};

// The library owns the representation and catalog dispatch.
mod seal {
    pub trait Normal {
        type Raw: super::maps::ScaleMap;
        const SCALAR: bool;
    }

    pub trait Atom {
        const CATALOG: u8 = 0;
    }
}

type Raw<U> = <U as seal::Normal>::Raw;

pub(crate) const fn terms<K: Unit>() -> (Option<u128>, Option<u128>) {
    (Raw::<K>::NUM, Raw::<K>::DEN)
}

/// A canonical dimension and exact positive scale.
///
/// Use this bound for a generic unit parameter. The trait is sealed.
/// Declare a new unit with [`#[sety::unit]`](macro@crate::unit) or combine
/// units with [`Product`](crate::unit::Product) and [`Per`](crate::unit::Per).
/// The internal types shown in expanded aliases can change between releases.
pub trait Unit:
    seal::Normal
    + Copy
    + Default
    + core::fmt::Debug
    + Ord
    + core::hash::Hash
    + Send
    + Sync
    + Unpin
    + core::panic::UnwindSafe
    + core::panic::RefUnwindSafe
    + 'static
{
    /// The same dimensions with a scale of one.
    type Base: BaseUnit<Scale = One>;

    /// Dimensionless factor relative to the base.
    type Scale: Unit<Base = One, Scale = Self::Scale>;

    /// Reduced factor when both terms fit in a `u128`.
    const RATIO: Option<Ratio> = match (Raw::<Self>::NUM, Raw::<Self>::DEN) {
        (Some(n), Some(d)) => Some(unwrap(numerator(n).over(d).try_ratio())),
        _ => None,
    };

    /// Canonical display symbol, if the complete unit has a default.
    const SYMBOL: Option<Symbol>;
}

/// A unit whose scale is exactly one.
pub trait BaseUnit: Unit<Base = Self> {}

impl<U: Unit<Base = Self>> BaseUnit for U {}

// Definition is the declaration expander's extension point. The library
// wraps it in an atom. No external definition can select a catalog entry.
#[doc(hidden)]
pub trait Definition: 'static {
    fn name(f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result;
    type Key: maps::UserKey;
    const SYMBOL: Option<Symbol> = None;
}

#[doc(hidden)]
pub struct Declared<T>(core::marker::PhantomData<fn(T) -> T>);

impl<T: Definition> seal::Atom for Declared<T> {}

#[doc(hidden)]
pub trait Atom: seal::Atom + 'static {
    fn name(f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result;
    type Key: maps::Key;
    const SYMBOL: Option<Symbol> = None;
}

impl<T: Definition> Atom for Declared<T> {
    type Key = T::Key;

    const SYMBOL: Option<Symbol> = T::SYMBOL;

    fn name(f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        T::name(f)
    }
}

/// The dimensionless unit with scale one.
pub type One = Form<End, End>;

impl<D: maps::DimensionList, M: maps::ScaleMap> seal::Normal for Form<D, M> {
    type Raw = M;

    const SCALAR: bool = D::EMPTY;
}

impl<D: maps::DimensionList, M: maps::ScaleMap> Unit for Form<D, M> {
    type Base = Form<D, End>;
    type Scale = Form<End, M>;

    const SYMBOL: Option<Symbol> = catalog_symbol(D::ATOM, Self::RATIO);
}

// Force validation on both original maps, even if their relative scale cancels.
pub(crate) const fn validate_inputs<A: Unit, B: Unit>() {
    let () = Raw::<A>::VALID;
    let () = Raw::<B>::VALID;
}

/// A coordinate system with a fixed origin and dimensions.
pub trait Frame: Sized + 'static {
    /// Dimensions of displacements in this frame.
    type Base: BaseUnit;
}

/// A positive scale with a label that attaches to a unit symbol.
pub trait Prefix: 'static {
    /// Dimensionless unit that multiplies the tick size.
    type Factor: Unit<Base = One>;

    /// Static text used when attaching this prefix.
    const TEXT: SymbolText;
}

/// The product of the prefix factor and the underlying unit.
pub type Prefixed<P, U> = Product<<P as Prefix>::Factor, U>;

// The marker carries identity only. Its type argument is invariant.
#[doc(hidden)]
pub struct ElementTag<T: 'static>(::core::marker::PhantomData<fn(T) -> T>);

impl<T: 'static> seal::Atom for ElementTag<T> {}

impl<T: 'static> Atom for ElementTag<T> {
    type Key = U<2>;

    fn name(f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        write!(f, "Element<{}>", ::core::any::type_name::<T>())
    }
}

#[doc(hidden)]
pub trait ElementAtom: Atom {
    type Element: 'static;
}

impl<T: 'static> ElementAtom for ElementTag<T> {
    type Element = T;
}

/// One element of type `T` in a sequence.
pub type Element<T> = Form<Term<By<ElementTag<T>>, typenum::P1>, End>;

/// A scale-one unit tied to a specific sequence element.
pub trait ElementUnit: BaseUnit {
    /// The element addressed by each step.
    type Element: 'static;
}

impl<A: ElementAtom> ElementUnit for Form<Term<By<A>, typenum::P1>, End>
where
    Self: BaseUnit,
{
    type Element = A::Element;
}

#[doc(hidden)]
pub trait Model: Definition {
    type Element: 'static;
}

impl<D: Model> ElementAtom for Declared<D> {
    type Element = D::Element;
}

#[doc(hidden)]
pub(super) mod support {
    pub use super::RaiseBy;
    use super::{Prefix, Symbol, Unit, numerator, unwrap};
    pub use typenum::U;

    #[must_use]
    pub const fn leaf<U: Unit>() -> Option<Symbol> {
        if U::SCALAR && matches!(U::RATIO, Some(crate::Ratio::ONE)) {
            Some(Symbol::factor(crate::Ratio::ONE))
        } else {
            U::SYMBOL
        }
    }

    pub use super::{
        Declared, Definition, Model,
        maps::{Nil, Word},
    };

    pub type UnitOf<T> = Form<Term<By<Declared<T>>, P1>, End>;

    // This fingerprint orders tags. Only type equality permits cancellation.
    #[must_use]
    pub const fn key(path: &str) -> u128 {
        append(1442695040888963407u128, path)
    }

    #[must_use]
    pub const fn package_key(
        package: Option<&str>,
        version: Option<&str>,
        path: &str,
        id: &str,
    ) -> u128 {
        let scope = match (package, version) {
            (Some(p), Some(v)) => append(append(append(append(key(p), "@"), v), "::"), path),
            _ => key(path),
        };

        append(append(scope, "::"), id)
    }

    const fn append(mut key: u128, path: &str) -> u128 {
        let mut i = 0;

        while i < path.len() {
            key = key
                .wrapping_mul(6364136223846793005)
                .wrapping_add(path.as_bytes()[i] as u128);

            i += 1;
        }

        key
    }

    #[must_use]
    pub const fn product(a: &'static Option<Symbol>, b: &'static Option<Symbol>) -> Option<Symbol> {
        Symbol::product(a, b)
    }

    #[must_use]
    pub const fn power(a: &'static Option<Symbol>, e: i32) -> Option<Symbol> {
        Symbol::power(a, e)
    }

    #[must_use]
    pub const fn prefix<P: Prefix>(a: &'static Option<Symbol>) -> Option<Symbol> {
        Symbol::prefixed(P::TEXT, P::Factor::RATIO, a)
    }

    #[must_use]
    pub const fn coefficient(n: u64, d: u64) -> Option<Symbol> {
        Some(Symbol::factor(unwrap(
            numerator(n as u128).over(d as u128).try_ratio(),
        )))
    }

    pub use super::maps::{By, End, Form, Term};
    pub use typenum::{B0, B1, NInt, P1, PInt, UInt, UTerm, Z0};
}
