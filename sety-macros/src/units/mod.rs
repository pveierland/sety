//! Fold literal-only subtrees on the host. Rust resolves every unit leaf.
mod declaration;
mod literal;
mod math;
mod prime;

pub(super) use declaration::{frame, independent, prefix, unit};

use math::{Map, hybrid};
use num_bigint::BigInt;
use num_traits::{Signed, Zero};
use proc_macro2::TokenStream as Tokens;
use quote::{ToTokens, quote};
use syn::{Path, Result, Token, parse::ParseStream};

fn binary(root: &Tokens, digits: &str) -> Tokens {
    let mut ty = quote!(#root::__support::UTerm);

    for b in digits.bytes() {
        let bit = if b == b'0' {
            quote!(#root::__support::B0)
        } else {
            quote!(#root::__support::B1)
        };

        ty = quote!(#root::__support::UInt<#ty,#bit>);
    }

    ty
}

fn exponent_type(root: &Tokens, e: &BigInt) -> Tokens {
    if e.is_zero() {
        return quote!(#root::__support::Z0);
    }

    let n = binary(root, &e.magnitude().to_str_radix(2));

    if e.is_positive() {
        quote!(#root::__support::PInt<#n>)
    } else {
        quote!(#root::__support::NInt<#n>)
    }
}

fn magnitude(root: &Tokens, m: Map) -> Tokens {
    let mut ty = quote!(#root::__support::End);

    for (p, e) in m.into_iter().rev() {
        let key = binary(root, &format!("{p:b}"));
        let exponent = exponent_type(root, &e);
        ty = quote!(#root::__support::Term<#key,#exponent,#ty>);
    }

    quote!(#root::__support::Form<#root::__support::End,#ty>)
}

// Both prefix descriptors and derived units need only the canonical type.
fn factor_type(root: &Path, list: &syn::MetaList) -> Result<Tokens> {
    let (n, d) = list.parse_args_with(|input: ParseStream<'_>| {
        let terms = literal::factor(input)?;
        input.parse::<Option<Token![,]>>()?;

        if !input.is_empty() {
            return Err(input.error("factor needs one or two terms"));
        }

        Ok(terms)
    })?;

    Ok(magnitude(
        &quote!(#root),
        hybrid(&[(n, 1.into()), (d, (-1).into())]),
    ))
}

struct Expr {
    // Preserve grouping around Rust paths, including under a zero power.
    ty: Option<Tokens>,

    terms: Vec<(u64, BigInt)>,
    symbol: Tokens,
}

impl Expr {
    fn factor(root: &Tokens, n: u64, d: u64) -> Self {
        Self {
            ty: None,
            terms: vec![(n, 1.into()), (d, (-1).into())],
            symbol: quote!(#root::__support::coefficient(#n,#d)),
        }
    }

    fn emit(self, root: &Tokens) -> Tokens {
        self.ty
            .unwrap_or_else(|| magnitude(root, hybrid(&self.terms)))
    }

    fn raise(mut self, root: &Tokens, k: i32) -> Self {
        let s = self.symbol;
        self.symbol = quote!(#root::__support::power(&const{#s},#k));

        if let Some(ty) = self.ty {
            let e = exponent_type(root, &k.into());
            self.ty = Some(quote!(<#ty as #root::__support::RaiseBy<#e>>::Output));
        } else {
            for (_, e) in &mut self.terms {
                *e *= k;
            }
        }

        self
    }

    fn product(mut self, root: &Tokens, rhs: Self) -> Self {
        let a = &self.symbol;
        let b = &rhs.symbol;
        let symbol = quote!(#root::__support::product(&const{#a},&const{#b}));

        if self.ty.is_none() && rhs.ty.is_none() {
            self.terms.extend(rhs.terms);
            self.symbol = symbol;
            self
        } else {
            let a = self.emit(root);
            let b = rhs.emit(root);

            Self {
                ty: Some(quote!(#root::unit::Product<#a,#b>)),
                terms: vec![],
                symbol,
            }
        }
    }
}

fn expression(t: ParseStream<'_>, root: &Tokens) -> Result<Expr> {
    let path = t.call(Path::parse_mod_style)?;

    if !t.peek(Token![<]) {
        return Ok(Expr {
            ty: Some(quote!(#path)),
            terms: vec![],
            symbol: quote!(#root::__support::leaf::<#path>()),
        });
    }

    let Some(id) = path.get_ident() else {
        return Err(t.error("use an alias for an instantiated Rust path"));
    };

    t.parse::<Token![<]>()?;

    let x = match id.to_string().as_str() {
        "Factor" => {
            let (n, d) = literal::factor(t)?;
            Expr::factor(root, n, d)
        }
        "Product" | "Per" => {
            let a = expression(t, root)?;
            t.parse::<Token![,]>()?;
            let b = expression(t, root)?;
            a.product(root, if id == "Per" { b.raise(root, -1) } else { b })
        }
        "Power" | "Inverse" | "Square" | "Cube" => {
            let x = expression(t, root)?;

            let k = match id.to_string().as_str() {
                "Inverse" => -1,
                "Square" => 2,
                "Cube" => 3,
                _ => {
                    t.parse::<Token![,]>()?;
                    literal::exponent(t)?
                }
            };

            x.raise(root, k)
        }
        _ => {
            let descriptor = if id == "Prefixed" {
                let p = t.call(Path::parse_mod_style)?;
                t.parse::<Token![,]>()?;
                p.to_token_stream()
            } else if matches!(
                id.to_string().as_str(),
                "Kilo"
                    | "Mega"
                    | "Giga"
                    | "Tera"
                    | "Peta"
                    | "Exa"
                    | "Milli"
                    | "Micro"
                    | "Nano"
                    | "Pico"
                    | "Femto"
                    | "Atto"
                    | "Kibi"
                    | "Mebi"
                    | "Gibi"
                    | "Tebi"
                    | "Pebi"
                    | "Exbi"
            ) {
                quote!(#root::prefix::#id)
            } else {
                return Err(syn::Error::new(
                    id.span(),
                    "unknown constructor, use an alias for a generic unit",
                ));
            };

            let x = expression(t, root)?;
            let s = &x.symbol;
            let symbol = quote!(#root::__support::prefix::<#descriptor>(&const{#s}));
            let u = x.emit(root);

            Expr {
                ty: Some(quote!(#root::unit::Prefixed<#descriptor,#u>)),
                terms: vec![],
                symbol,
            }
        }
    };

    t.parse::<Option<Token![,]>>()?;
    t.parse::<Token![>]>()?;
    Ok(x)
}

// The wrapper supplies its hygienic crate token in a separate group.
pub(super) fn fold(t: ParseStream<'_>) -> Result<Tokens> {
    let content;
    syn::bracketed!(content in t);
    let root: Tokens = content.parse()?;
    let kind: syn::Ident = t.parse()?;

    let x = match kind.to_string().as_str() {
        "factor" => {
            let (n, d) = literal::factor(t)?;
            Expr::factor(&root, n, d)
        }
        "power" => {
            let u: syn::Type = t.parse()?;
            t.parse::<Token![,]>()?;
            let e = exponent_type(&root, &literal::exponent(t)?.into());
            t.parse::<Option<Token![,]>>()?;
            return Ok(quote!(<#u as #root::__support::RaiseBy<#e>>::Output));
        }
        "unit_expr" | "unit_label" => expression(t, &root)?,
        _ => return Err(t.error("unknown expansion")),
    };

    t.parse::<Option<Token![,]>>()?;
    let symbol = x.symbol.clone();
    let ty = x.emit(&root);

    if kind == "unit_label" {
        Ok(quote!(#root::Spelling::<#ty>::new(#symbol)))
    } else {
        Ok(ty)
    }
}
