use super::*;
use typenum::{NInt, PInt};

#[doc(hidden)]
pub enum Information {}

#[doc(hidden)]
pub enum Time {}

impl seal::Atom for Information {
    const CATALOG: u8 = 1;
}

impl Atom for Information {
    type Key = typenum::U0;

    const SYMBOL: Option<Symbol> = Some(unwrap(Symbol::try_new("bit")));

    fn name(f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.write_str("Bit")
    }
}

impl seal::Atom for Time {
    const CATALOG: u8 = 2;
}

impl Atom for Time {
    type Key = typenum::U1;

    const SYMBOL: Option<Symbol> = Some(unwrap(Symbol::try_new("s")));

    fn name(f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
        f.write_str("Second")
    }
}

include!("catalog_generated.rs");

pub(super) const fn catalog_entry(id: u8, r: Ratio) -> Option<(&'static str, &'static str)> {
    match (id, r.numerator(), r.denominator()) {
        (1, 8, 1) => Some(("Byte", "B")),
        (2, 60, 1) => Some(("Minute", "min")),
        (2, 3600, 1) => Some(("Hour", "h")),
        (2, 86400, 1) => Some(("Day", "d")),
        _ => None,
    }
}

pub(super) const fn byte_prefix(id: u8, r: Ratio) -> Option<(Ratio, SymbolText, &'static str)> {
    if id == 1
        && let Some(v) = r.checked_div(unwrap(Ratio::try_from_integer(8)))
        && let Some((text, name)) = prefix::descriptor(v)
    {
        return Some((v, text, name));
    }

    None
}

pub(super) const fn catalog_symbol(
    atom: Option<(u8, Option<Symbol>)>,
    pair: Option<Ratio>,
) -> Option<Symbol> {
    let (Some((id, own)), Some(r)) = (atom, pair) else {
        return None;
    };

    let (n, d) = (r.numerator(), r.denominator());

    if n == 1 && d == 1 {
        return own;
    }

    if let Some((_, text)) = catalog_entry(id, r) {
        return Some(unwrap(Symbol::try_new(text)));
    }

    if let Some((v, p, _)) = byte_prefix(id, r) {
        return Some(Symbol(Node::Prefix(p, Some(v), SymbolText("B"))));
    }

    match (own, prefix::lookup(r)) {
        (Some(Symbol(Node::Name(t))), Some(p)) => Some(Symbol(Node::Prefix(p, Some(r), t))),
        _ => None,
    }
}
