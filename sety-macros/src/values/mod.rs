//! Resolve value declarations and emit their operations and trait
//! implementations.
mod alias;
pub(super) mod family;
mod methods;
mod traits;

use super::*;
use selection::{Profile, Selection};
use std::cell::RefCell;
use syn::Path;

fn field(item: &mut DeriveInput) -> Result<&mut Type> {
    let span = item.ident.span();

    if let Fields::Unnamed(fields) = struct_fields_mut(item)?
        && fields.unnamed.len() == 1
        && matches!(fields.unnamed[0].vis, Visibility::Inherited)
        && matches!(fields.unnamed[0].ty, Type::Path(_))
    {
        return Ok(&mut fields.unnamed[0].ty);
    }

    Err(Error::new(
        span,
        "expected one private tuple field with a type path",
    ))
}

pub enum Kind {
    Quantity { unit: Tokens },
    Position { frame: Tokens, delta: Tokens },
    Rate { amount: Tokens, per: Tokens },
    Span { point: Tokens },
}

pub struct Value<'a> {
    pub lib: &'a Path,
    pub args: &'a Arguments,
    pub name: Ident,
    pub generics: Tokens,
    pub local: Tokens,
    pub core: Tokens,
    pub kind: Kind,
    pub profile: Profile,
    pub scalar: Tokens,
    pub set: Selection,
    pub opaque: bool,
    pub common: Tokens,
    pub bound: Tokens,
    names: RefCell<Names>,
    pub parameter: Option<Ident>,
    checks: Tokens,
    pub wrap: Ident,
}

impl<'a> Value<'a> {
    pub fn parse(
        kind: &str,
        lib: &'a Path,
        args: &'a Arguments,
        item: &mut DeriveInput,
        family: Option<family::Family>,
        mut names: Names,
    ) -> Result<Self> {
        let name = item.ident.clone();
        let mut checks = Tokens::new();
        let mut param = None;
        let mut opaque = false;

        let point = if kind == "span" {
            Some(family::span_point(field(item)?)?)
        } else {
            None
        };

        let scalar;
        let set;
        let mut bound = Tokens::new();
        let mut generics = Tokens::new();

        if let Some(family) = &family {
            set = family.set;
            let t = family.bind(item, lib, point.is_some())?;

            if point.is_none()
                && !matches!(field(item)?, Type::Path(path) if path.path.is_ident(&t))
            {
                return Err(Error::new_spanned(
                    struct_fields(item)?,
                    "field must be the scalar parameter",
                ));
            }

            let capability = if family.profile == Profile::Float {
                quote!(#lib::Float)
            } else {
                quote!(#lib::Int)
            };

            let members = family.bound(lib);

            bound = if matches!(set, Selection::INT | Selection::FLOAT) {
                capability
            } else {
                quote!(#members + #capability)
            };

            generics = quote!(<#t: #bound>);
            scalar = quote!(#t);
            param = Some(t);
        } else if let Some(pt) = &point {
            set = Selection::INT;
            scalar = quote!(<#pt as #lib::value::ScalarValue>::Scalar);
        } else {
            let ty = field(item)?;
            let spelling = ty.to_token_stream().to_string();

            if let Some(member) = Selection::single(&spelling) {
                set = member;
                *ty = parse_quote!(::core::primitive::#ty);
            } else {
                set = Selection::INT;
                opaque = true;
            }

            scalar = ty.to_token_stream();
        }

        let profile = set
            .profile()
            .ok_or_else(|| Error::new_spanned(&name, "expected a numeric representation"))?;

        let (g, ty, _) = item.generics.split_for_impl();
        let local = quote!(#name #ty);

        let mut marker = |key: &str| -> Result<Tokens> {
            let path = args.link(kind, key)?;

            if !path.path.is_ident("Self") {
                args.forbid("symbol", "only unit = Self owns the symbol")?;
                args.forbid("namespace", "only unit = Self owns the namespace")?;
                return Ok(quote!(#path));
            }

            if param.is_some() {
                return Err(Error::new_spanned(
                    path,
                    "families require a shared unit or frame",
                ));
            }

            if key == "unit" {
                checks.extend(units::independent(lib, args, &name)?);
                return Ok(quote!(#lib::__support::UnitOf<#name>));
            } else {
                let delta = args.link(kind, "delta")?;

                checks.extend(quote! {
                    impl #lib::Frame for #name { type Base = <<#delta as #lib::value::Affine>::Unit as #lib::Unit>::Base; }
                });
            }

            Ok(quote!(#name))
        };

        let core;

        let kind = match kind {
            "quantity" => {
                let unit = marker("unit")?;
                core = quote!(#lib::Quantity<#unit, #scalar>);
                Kind::Quantity { unit }
            }
            "position" => {
                let frame = marker("frame")?;
                let d = args.link(kind, "delta")?;
                core = quote!(#lib::Position<#frame, <#d as #lib::value::Affine>::Unit, #scalar>);

                Kind::Position {
                    frame,
                    delta: quote!(#d),
                }
            }
            "rate" => {
                let a = args.link(kind, "amount")?;
                let d = args.link(kind, "per")?;
                core = quote!(#lib::Rate<<#a as #lib::value::Affine>::Unit, <#d as #lib::value::Affine>::Unit, #scalar>);

                Kind::Rate {
                    amount: quote!(#a),
                    per: quote!(#d),
                }
            }
            _ => {
                let Some(point) = point else {
                    return Err(Error::new_spanned(&name, "unknown value declaration kind"));
                };

                let point = point.into_token_stream();
                core = quote!(#lib::CoreSpanOf<#point>);
                Kind::Span { point }
            }
        };

        let mut value = Self {
            lib,
            args,
            name,
            common: quote!(#g),
            generics,
            bound,
            wrap: names.fresh("__sety_wrap"),
            names: RefCell::new(names),
            local,
            core,
            kind,
            profile,
            scalar,
            set,
            opaque,
            parameter: param,
            checks,
        };

        if let (Some(f), Some(t)) = (family, &value.parameter) {
            value.checks.extend(f.checks(&value, t)?);

            if args.choice("conversion_traits", &["all", "none"])? == "all" {
                value.checks.extend(f.pairs(lib, &value.name));
            }
        }

        Ok(value)
    }

    pub fn expand(&self, item: &mut DeriveInput) -> Result<Tokens> {
        self.decorate(item)?;
        let checks = &self.checks;

        if self.opaque {
            let alias = alias::expand(self)?;
            return Ok(quote!(#checks #alias));
        }

        let links = self.links()?;
        let methods = self.methods();
        let traits = self.traits()?;
        Ok(quote!(#checks #links #methods #traits))
    }

    pub fn binder(&self, name: &str) -> Ident {
        self.names.borrow_mut().fresh(name)
    }

    fn links(&self) -> Result<Tokens> {
        let Self {
            lib: l,
            common: g,
            generics: int_g,
            local: n,
            core: c,
            scalar: t,
            args,
            profile,
            name,
            ..
        } = self;

        let int = *profile != Profile::Float;
        let limits = quote! { const MIN: Self = Self::MIN; const MAX: Self = Self::MAX; };
        let zero_one = quote! { const ZERO: Self = Self::ZERO; const ONE: Self = Self::ONE; };

        let mut out = quote! {
            #l::__sety_impl!{ #g #l::value::Value for #n {
                type Core = #c;
                #[inline] fn into_core(self) -> Self::Core { self.into_core() }
                #[inline] fn from_core(value: Self::Core) -> Self { Self::from_core(value) } }
            }
        };

        match &self.kind {
            Kind::Quantity { unit: u } => {
                out.extend(quote! {
                    impl #g #l::value::Affine for #n { type Unit = #u; type Delta = Self; }
                    impl #g #l::value::Quantity for #n { #zero_one }
                });

                if *profile != Profile::Signed {
                    args.forbid("extent", "extent requires a signed quantity")?;
                }

                if *profile != Profile::Unsigned {
                    args.forbid("signed_delta", "signed_delta requires an unsigned quantity")?;
                }

                if int {
                    let mut e = quote!(#n);
                    let mut d = quote!(#n);

                    if self.parameter.is_some() {
                        e = quote!(#name<<#t as #l::Int>::Unsigned>);
                        d = quote!(#name<<#t as #l::Int>::Signed>);
                    }

                    match profile {
                        Profile::Int => {
                            e = quote!(#name<<#t as #l::Int>::Unsigned>);
                            d = quote!(#name<<#t as #l::Int>::Signed>);
                        }
                        Profile::Unsigned if args.get("signed_delta").is_none() => {
                            d = quote!(#l::Quantity<#u, <#t as #l::Int>::Signed>)
                        }
                        Profile::Signed if args.get("extent").is_none() => {
                            e = quote!(#l::Quantity<#u, <#t as #l::Int>::Unsigned>)
                        }
                        _ => {
                            if *profile == Profile::Unsigned {
                                d = args.link("quantity", "signed_delta")?.to_token_stream()
                            } else {
                                e = args.link("quantity", "extent")?.to_token_stream()
                            }

                            let reciprocal = self.binder("reciprocal");
                            let partners = self.binder("partners");
                            let a = self.binder("A");
                            let b = self.binder("B");

                            out.extend(quote! {
                                fn #reciprocal<#a: #l::value::IntQuantity<Extent = #a, SignedDelta = #b>, #b: #l::value::IntQuantity<Extent = #a, SignedDelta = #b>>() {}
                                fn #partners #int_g () { #reciprocal::<#e, #d>(); }

                            });
                        }
                    }

                    out.extend(quote! { impl #int_g #l::value::IntQuantity for #n { #limits type Extent = #e; type SignedDelta = #d; } });
                }
            }
            Kind::Position { frame: f, delta: d } => {
                out.extend(quote! {
                    impl #g #l::value::Affine for #n { type Unit = <#d as #l::value::Affine>::Unit; type Delta = #d; }
                    impl #g #l::value::Position for #n { type Frame = #f; const ORIGIN: Self = Self::ORIGIN; }
                });

                if int {
                    out.extend(quote! {
                        impl #int_g #l::value::IntPosition for #n {
                            #limits
                        }
                    })
                }
            }
            Kind::Rate { amount: a, per: p } => {
                out.extend(
                    quote!(impl #g #l::value::Rate for #n { type Amount = #a; type Basis = #p; #zero_one }),
                );

                if int {
                    out.extend(quote!(impl #int_g #l::value::IntRate for #n { #limits }))
                }
            }
            Kind::Span { point: p } => {
                out.extend(quote!(impl #g #l::value::Span for #n { type Position = #p; }))
            }
        }

        Ok(out)
    }
}
