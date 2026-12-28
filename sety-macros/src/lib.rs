//! Procedural macros for sety. Use the re-exports in `sety` to declare types
//! and compose units. Add only [`sety`](https://docs.rs/sety/) as a dependency.
//! The [declaration guide](https://pveierland.github.io/sety/declarations.html)
//! explains how the attributes link types across modules and crates.
#![forbid(unsafe_code)]
#![warn(missing_docs)]
#![cfg_attr(
    not(test),
    warn(
        clippy::panic_in_result_fn,
        clippy::let_underscore_must_use,
        clippy::unwrap_in_result,
        clippy::unwrap_used
    )
)]

use proc_macro::TokenStream;
use proc_macro2::{Ident, TokenStream as Tokens};
use quote::{ToTokens, format_ident, quote};
use syn::{
    DeriveInput, Error, Fields, Result, Type, Visibility, ext::IdentExt, parse::Parser, parse_quote,
};

mod arguments;
mod names;
mod selection;
mod strings;
mod units;
mod values;

use arguments::Arguments;
use names::Names;
use values::{Value, family};

/// Expand an expression passed by one of sety's hygienic macro_rules! wrappers.
#[doc(hidden)]
#[proc_macro]
pub fn fold(input: TokenStream) -> TokenStream {
    units::fold
        .parse(input)
        .unwrap_or_else(Error::into_compile_error)
        .into()
}

#[doc(hidden)]
#[proc_macro_derive(ProjectString, attributes(__sety_projection))]
pub fn project_string(item: TokenStream) -> TokenStream {
    strings::projection::derive(syn::parse_macro_input!(item as DeriveInput))
        .unwrap_or_else(Error::into_compile_error)
        .into()
}

#[doc(hidden)]
#[proc_macro]
pub fn type_set(input: TokenStream) -> TokenStream {
    syn::parse_macro_input!(input as selection::Declaration)
        .expand()
        .into()
}

#[doc(hidden)]
#[proc_macro]
pub fn member_callbacks(_: TokenStream) -> TokenStream {
    selection::callbacks().into()
}

macro_rules! attributes {
    ($($(#[$doc:meta])* $kind:ident),* $(,)?) => {
        fn is_declaration(name: &str) -> bool {
            matches!(name, $(stringify!($kind))|*)
        }

        $(
            $( #[$doc] )*
            #[proc_macro_attribute]
            pub fn $kind(args: TokenStream, item: TokenStream) -> TokenStream {
                expand(stringify!($kind), args.into(), syn::parse_macro_input!(item as DeriveInput), None)
                    .unwrap_or_else(Error::into_compile_error).into()
            }
        )*
    };
}

attributes! {
    /// Declare an independent unit or a scaled alias of an existing unit.
    ///
    /// A symbol controls display. A unit declared with `of` and a factor shares the base unit’s dimension.
    ///
    /// [Guide and examples](https://pveierland.github.io/sety/units.html)
    unit,

    /// Declare a coordinate system for positions and spans.
    ///
    /// Choose the base dimension with `of`. Positions in different frames require an explicit mapping.
    ///
    /// [Guide and examples](https://pveierland.github.io/sety/positions.html)
    frame,

    /// Declare a scale factor and its symbol for use with any unit.
    ///
    /// Use `factor` for the exact scale and `symbol` for its text in a label.
    ///
    /// [Guide and examples](https://pveierland.github.io/sety/catalog.html)
    prefix,

    /// Declare a quantity measured in a given unit.
    ///
    /// The field stores the scalar. Set `unit = Self` to count a new kind of item.
    ///
    /// [Guide and examples](https://pveierland.github.io/sety/quantities.html)
    quantity,

    /// Declare a position in a frame and identify its displacement type.
    ///
    /// Choose a `frame` for the origin and a `delta` quantity for displacements.
    ///
    /// [Guide and examples](https://pveierland.github.io/sety/positions.html)
    position,

    /// Declare a half-open interval between two positions.
    ///
    /// The field is `sety::Span<P>` for your position type `P`. Construction rejects reversed endpoints.
    ///
    /// [Guide and examples](https://pveierland.github.io/sety/spans.html)
    span,

    /// Declare an amount per unit of a basis quantity.
    ///
    /// Link the two quantities with `amount` and `per`. Applying a rate to the basis yields the amount.
    ///
    /// [Guide and examples](https://pveierland.github.io/sety/rates.html)
    rate,

    /// Declare a borrowed or owned UTF-8 string type.
    ///
    /// Wrap `str` for a borrowed view. Enable `alloc` for owners. Checked storage must keep its validated contents stable.
    ///
    /// [Guide and examples](https://pveierland.github.io/sety/strings.html)
    text,

    /// Declare a borrowed or owned byte string type.
    ///
    /// Wrap `[u8]` for a borrowed view. Enable `alloc` for owners. Checked storage must keep its validated contents stable.
    ///
    /// [Guide and examples](https://pveierland.github.io/sety/strings.html)
    byte_string,
}

#[doc(hidden)]
/// Resume after the named set or linked family supplied its selection.
#[proc_macro]
pub fn resume(input: TokenStream) -> TokenStream {
    let parse = |stream: syn::parse::ParseStream<'_>| {
        let mask = stream.parse::<syn::LitInt>()?.base10_parse()?;
        let kind = stream.parse::<syn::LitStr>()?.value();
        let args;
        syn::parenthesized!(args in stream);

        expand(
            &kind,
            args.parse()?,
            stream.parse()?,
            Some(selection::Selection(mask)),
        )
    };

    parse
        .parse(input)
        .unwrap_or_else(Error::into_compile_error)
        .into()
}

fn expand(
    kind: &str,
    input: Tokens,
    mut item: DeriveInput,
    resumed: Option<selection::Selection>,
) -> Result<Tokens> {
    let args = Arguments::parse(kind, input.clone())?;
    let lib = args.library()?;

    for attr in &item.attrs {
        let mut path = attr.path().segments.iter().rev();

        if let (Some(annotation), Some(module)) = (path.next(), path.next())
            && (module.ident == "sety"
                || lib.segments.last().is_some_and(|s| module.ident == s.ident))
            && is_declaration(&annotation.ident.to_string())
        {
            return Err(Error::new_spanned(
                attr,
                "multiple sety declarations on the same type",
            ));
        }
    }

    if !matches!(kind, "unit" | "frame")
        && (item.generics.where_clause.is_some() || item.generics.params.len() > 1)
    {
        return Err(Error::new_spanned(
            &item.generics,
            "expected at most one unbounded type parameter and no where clause",
        ));
    }

    let mut export = None;

    let names = || {
        let mut names = Names::default();
        names.collect(quote!(#input #item));
        names
    };

    let body = match kind {
        "unit" => return units::unit(&lib, &args, &item, &mut names()),
        "frame" => return units::frame(&lib, &args, &item, &mut names()),
        "text" | "byte_string" => return strings::expand(kind, &args, names(), item, lib),
        "prefix" => units::prefix(&lib, &args, &item)?,
        _ => {
            let family = match family::resolve(kind, &args, &item, resumed)? {
                family::Resolution::Fixed => None,
                family::Resolution::Defer(driver) => {
                    return Ok(quote! {
                        #driver! { #lib::__support::resume, #kind (#input) #item }
                    });
                }
                family::Resolution::Family(f) => {
                    export = Some(f.set.export(&lib.to_token_stream(), &item.vis, &item.ident));
                    Some(f)
                }
            };

            let names = names();
            Value::parse(kind, &lib, &args, &mut item, family, names)?.expand(&mut item)?
        }
    };

    let cfg: Vec<_> = item
        .attrs
        .iter()
        .filter(|a| a.path().is_ident("cfg"))
        .collect();

    let metadata = export.map(|e| quote! { #(#cfg)* #e });

    Ok(quote! {
        #item
        #metadata
        #(#cfg)*
        #[allow(deprecated, unused_qualifications)]
        const _: () = { #body };
    })
}

// Every declaration requires a struct, including the final layout witness.
fn struct_fields(item: &DeriveInput) -> Result<&Fields> {
    match &item.data {
        syn::Data::Struct(data) => Ok(&data.fields),
        _ => Err(Error::new_spanned(&item.ident, "expected a struct")),
    }
}

fn struct_fields_mut(item: &mut DeriveInput) -> Result<&mut Fields> {
    match &mut item.data {
        syn::Data::Struct(data) => Ok(&mut data.fields),
        _ => Err(Error::new_spanned(&item.ident, "expected a struct")),
    }
}

fn transparent(item: &mut DeriveInput) -> Result<()> {
    for key in ["repr", "must_use"] {
        let mut attrs = item.attrs.iter().filter(|a| a.path().is_ident(key));

        if let Some(first) = attrs.next() {
            if let Some(next) = attrs.next() {
                return Err(Error::new_spanned(next, format!("duplicate {key}")));
            }

            if key == "repr"
                && !first
                    .parse_args::<Ident>()
                    .is_ok_and(|id| id == "transparent")
            {
                return Err(Error::new_spanned(first, "expected repr(transparent)"));
            }
        } else if key == "repr" {
            item.attrs.push(parse_quote!(#[repr(transparent)]))
        } else {
            item.attrs.push(parse_quote!(#[must_use]))
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rejected(kind: &str, args: Tokens, item: DeriveInput, reason: &str) {
        let error = expand(kind, args, item, None).unwrap_err();
        assert!(error.to_string().contains(reason), "{error}");
    }

    #[test]
    fn prefix_requires_factor_and_text() {
        let prefix: DeriveInput = parse_quote!(
            struct Half;
        );

        rejected(
            "prefix",
            quote!(factor(1, 2)),
            prefix.clone(),
            "nonempty symbol",
        );

        rejected("prefix", quote!(symbol = "h"), prefix.clone(), "factor(N)");

        rejected(
            "prefix",
            quote!(factor(1, 2), symbol = ""),
            prefix.clone(),
            "nonempty",
        );

        rejected(
            "prefix",
            quote!(factor(1), factor(2)),
            prefix.clone(),
            "duplicate",
        );

        rejected("prefix", quote!(factor = 12), prefix, "factor(N)");
    }

    #[test]
    fn value_validation() {
        let count: DeriveInput = parse_quote!(
            struct Count(u8);
        );

        for (args, reason) in [
            (quote!(unit(U)), "unit = value"),
            (quote!(unit = U, extent = S), "signed"),
            (quote!(unit = U, symbol = "x"), "unit = Self"),
            (quote!(unit = U, namespace = "x"), "unit = Self"),
            (
                quote!(unit = U, format(display = core, display = raw)),
                "duplicate format.display",
            ),
            (
                quote!(unit = U, traits = explicit, format(debug = manual)),
                "traits = explicit",
            ),
            (quote!(unit = U, index(element = u8)), "quantity.index"),
            (quote!(unit = U, scalar = u16), "quantity.scalar"),
            (quote!(unit = U, repr = unsigned_int), "field supplies"),
            (quote!(unit = U, conversion_traits = none), "integer family"),
            (
                quote!(unit = U, format[numeric = manual]),
                "format(display = raw)",
            ),
        ] {
            rejected("quantity", args, count.clone(), reason)
        }

        rejected(
            "position",
            quote!(frame = F),
            count.clone(),
            "position.delta",
        );

        rejected(
            "rate",
            quote!(amount = Count, per = Seconds, ops = add),
            count,
            "expected ops",
        );

        for (item, reason) in [
            (
                parse_quote!(
                    #[sety::quantity(unit=V)]
                    struct X(u8);
                ),
                "multiple sety",
            ),
            (
                parse_quote!(
                    struct X(pub u8);
                ),
                "private",
            ),
            (
                parse_quote!(
                    #[repr(C)]
                    struct X(u8);
                ),
                "transparent",
            ),
            (
                parse_quote!(
                    struct X<T: Int>(T);
                ),
                "unbounded type parameter",
            ),
            (
                parse_quote!(
                    struct X<T>(T);
                ),
                "missing repr",
            ),
        ] {
            rejected("quantity", quote!(unit = U), item, reason)
        }

        rejected(
            "span",
            quote!(),
            parse_quote!(
                struct H(Range<P>);
            ),
            "Span<P>",
        );

        rejected(
            "span",
            quote!(repr = float),
            parse_quote!(
                struct H<T>(Span<P<T>>);
            ),
            "integer",
        );

        rejected(
            "span",
            quote!(format(numeric = core)),
            parse_quote!(
                struct H(Span<P>);
            ),
            "numeric",
        );
    }

    #[test]
    fn family_validation() {
        let family: DeriveInput = parse_quote!(
            struct Count<T>(T);
        );

        for (args, reason) in [
            (quote!(unit = Self, repr = int), "shared"),
            (quote!(unit = U, repr = []), "nonempty"),
            (quote!(unit = U, repr = [u8, u8]), "duplicate"),
            (quote!(unit = U, repr = [Storage]), "primitive"),
            (quote!(unit = U, repr = [u8, i16]), "pair"),
            (quote!(unit = U, repr = [u8, f64]), "floats"),
            (quote!(unit = U, repr = inherit), "varying partner"),
            (
                quote!(unit = U, repr = float, conversion_traits = all),
                "integer family",
            ),
        ] {
            rejected("quantity", args, family.clone(), reason)
        }

        rejected(
            "position",
            quote!(frame = F, delta = Count, repr = inherit),
            family,
            "varying partner",
        );

        rejected(
            "quantity",
            quote!(unit = U, repr = [u64]),
            parse_quote!(
                struct X<T = u32>(T);
            ),
            "default",
        );
    }
}
