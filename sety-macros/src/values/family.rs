//! Resolve representation metadata through ordinary Rust paths. We verify
//! what the callback reported against the type in the caller's type namespace.
use super::*;
use syn::{GenericArgument, Path, PathArguments, TypePath};

pub enum Resolution {
    Fixed,
    Defer(Path),
    Family(Family),
}

pub struct Family {
    pub set: Selection,
    pub(super) profile: Profile,
    proof: Tokens,
}

pub fn span_point(ty: &Type) -> Result<TypePath> {
    let invalid = || Error::new_spanned(ty, "expected Span<P> with an integer position P");

    let Type::Path(path) = ty else {
        return Err(invalid());
    };

    let mut segments = path.path.segments.iter();
    let last = segments.next_back().ok_or_else(invalid)?;

    if path.qself.is_some() || last.ident != "Span" || segments.any(|s| !s.arguments.is_empty()) {
        return Err(invalid());
    }

    if let PathArguments::AngleBracketed(a) = &last.arguments
        && a.args.len() == 1
        && let GenericArgument::Type(Type::Path(point)) = &a.args[0]
    {
        return Ok(point.clone());
    }

    Err(invalid())
}

fn source(kind: &str, args: &Arguments, item: &DeriveInput) -> Result<(TypePath, Option<Profile>)> {
    Ok(match kind {
        "position" => (args.link(kind, "delta")?, None),
        "span" => {
            let field = struct_fields(item)?
                .iter()
                .next()
                .ok_or_else(|| Error::new_spanned(item, "expected Span<P>"))?;

            (span_point(&field.ty)?, None)
        }
        "rate" => (args.link(kind, "amount")?, None),
        "quantity" if args.get("extent").is_some() => {
            (args.link(kind, "extent")?, Some(Profile::Unsigned))
        }
        "quantity" if args.get("signed_delta").is_some() => {
            (args.link(kind, "signed_delta")?, Some(Profile::Signed))
        }
        _ => {
            return Err(Error::new_spanned(
                &item.ident,
                "repr = inherit requires a varying partner, select an explicit representation set",
            ));
        }
    })
}

pub fn resolve(
    kind: &str,
    args: &Arguments,
    item: &DeriveInput,
    resumed: Option<Selection>,
) -> Result<Resolution> {
    if item.generics.params.is_empty() {
        args.forbid(
            "repr",
            "repr is only used for a family, the field supplies the representation",
        )?;

        args.forbid(
            "conversion_traits",
            "conversion_traits requires an integer family",
        )?;

        return Ok(Resolution::Fixed);
    }

    let Some(param) = item
        .generics
        .type_params()
        .next()
        .filter(|p| p.bounds.is_empty())
    else {
        return Err(Error::new_spanned(
            &item.generics,
            "use one unbounded type parameter and select its members with repr = ...",
        ));
    };

    let t = &param.ident;

    let repr = args.get("repr").ok_or_else(|| {
        Error::new(
            t.span(),
            "missing repr = unsigned_int, signed_int, int, float, a list, a named set or inherit",
        )
    })?;

    let lib = args.library()?;
    let mut proof = Tokens::new();

    let set = if let Ok(path) = repr.parse_args_with(Path::parse_mod_style) {
        match path.get_ident().map(ToString::to_string).as_deref() {
            Some("int") => Selection::INT,
            Some("unsigned_int") => Selection::UNSIGNED,
            Some("signed_int") => Selection::SIGNED,
            Some("float") => Selection::FLOAT,
            Some("inherit") => {
                let (source, sign) = source(kind, args, item)?;
                let mut driver = source.path.clone();

                let invalid = || {
                    Error::new_spanned(
                        &source,
                        "inherit requires a varying partner with one explicit type argument",
                    )
                };

                let last = driver.segments.last_mut().ok_or_else(invalid)?;

                let PathArguments::AngleBracketed(arguments) = std::mem::take(&mut last.arguments)
                else {
                    return Err(invalid());
                };

                if source.qself.is_some()
                    || driver.segments.iter().any(|s| !s.arguments.is_empty())
                    || arguments.args.len() != 1
                {
                    return Err(invalid());
                }

                let GenericArgument::Type(a) = &arguments.args[0] else {
                    return Err(invalid());
                };

                let Some(original) = resumed else {
                    return Ok(Resolution::Defer(driver));
                };

                let descriptor = original.descriptor(&lib.to_token_stream());

                let (expected, selection) = match sign {
                    None => (quote!(#t), original),
                    Some(Profile::Unsigned) if original.profile() == sign => (
                        quote!(<#t as #lib::Int>::Unsigned),
                        Selection(original.0 << 1),
                    ),
                    Some(Profile::Signed) if original.profile() == sign => (
                        quote!(<#t as #lib::Int>::Signed),
                        Selection(original.0 >> 1),
                    ),
                    Some(_) => {
                        return Err(Error::new_spanned(
                            source,
                            "the immediate partner must select only the opposite sign",
                        ));
                    }
                };

                proof = quote! {
                    let _: ::core::marker::PhantomData<#expected> = ::core::marker::PhantomData::<#a>;
                    let _: ::core::marker::PhantomData<#descriptor> =
                        ::core::marker::PhantomData::<<#source as #lib::__support::Selector>::Members>;
                };

                selection
            }
            _ => {
                let Some(set) = resumed else {
                    return Ok(Resolution::Defer(path));
                };

                let descriptor = set.descriptor(&lib.to_token_stream());

                proof = quote! {
                    let _: ::core::marker::PhantomData<#path> =
                        ::core::marker::PhantomData::<#lib::__support::Set<#descriptor>>;
                };

                set
            }
        }
    } else {
        repr.parse_args_with(Selection::list)?
    };

    let profile = set.profile().ok_or_else(|| {
        Error::new_spanned(
            repr,
            "expected one numeric profile, separate floats and pair every mixed-sign width",
        )
    })?;

    if profile == Profile::Float {
        if kind == "span" {
            return Err(Error::new_spanned(repr, "span requires integer positions"));
        }

        args.forbid(
            "conversion_traits",
            "conversion_traits requires an integer family",
        )?;
    }

    Ok(Resolution::Family(Family {
        set,
        profile,
        proof,
    }))
}

impl Family {
    // ReprFor is the caller's evidence. Repeating the full descriptor
    // and all its projections on every generated item is expensive.
    // Lower it to the actual exclusions, including the sign projections.
    pub fn bound(&self, lib: &Path) -> Tokens {
        let set = self.set;

        let (profile, full) = match self.profile {
            Profile::Int => (quote!(#lib::__support::Integers), Selection::INT),
            Profile::Unsigned => (quote!(#lib::__support::Unsigned), Selection::UNSIGNED),
            Profile::Signed => (quote!(#lib::__support::Signed), Selection::SIGNED),
            Profile::Float => (quote!(#lib::__support::Floats), Selection::FLOAT),
        };

        if set == full {
            return profile;
        }

        let missing = Selection(full.0 & !set.0);

        let slot = |p: &str| {
            let id = format_ident!("{}{}", p[..1].to_ascii_uppercase(), &p[1..]);
            quote!(#id: #lib::__support::Pass)
        };

        let absent = missing.members().map(slot);

        if full == Selection::FLOAT {
            return quote!(#profile<#(#absent), *>);
        }

        let widths = Selection((missing.0 | missing.0 >> 1) & Selection::UNSIGNED.0);

        let magnitude = widths.members().map(|p| {
            let width = if p == "usize" { "Pointer" } else { &p[1..] };
            let name = format_ident!("No{}", width);
            quote!(#lib::__support::#name)
        });

        let excluded = widths.members().map(|p| {
            let id = if p == "usize" {
                format_ident!("Pointer")
            } else {
                format_ident!("Width{}", &p[1..])
            };

            quote!(#id: #lib::__support::Pass)
        });

        let row = quote!(#lib::__support::Width<#(#excluded), *>);
        let positive = (full != Selection::SIGNED).then(|| quote!(Positive: #row,));
        let negative = (full != Selection::UNSIGNED).then(|| quote!(Negative: #row,));
        quote!(#profile<#positive #negative> #(+ #magnitude)*)
    }

    pub fn bind(&self, item: &mut DeriveInput, lib: &Path, span: bool) -> Result<Ident> {
        let param =
            item.generics.type_params_mut().next().ok_or_else(|| {
                Error::new_spanned(&item.ident, "expected a family type parameter")
            })?;

        if let Some(default) = &mut param.default {
            let spelling = default.to_token_stream().to_string();

            if !self.set.members().any(|m| m == spelling) {
                return Err(Error::new_spanned(
                    default,
                    "default must be a primitive member of the declared family",
                ));
            }

            *default = parse_quote!(::core::primitive::#default);
        }

        let bound = self.bound(lib);
        param.bounds = parse_quote!(#bound);

        if span {
            param.bounds.push(parse_quote!(#lib::Int));
        }

        Ok(param.ident.clone())
    }

    pub fn checks(&self, value: &Value<'_>, t: &Ident) -> Result<Tokens> {
        let Value {
            lib: l,
            local: n,
            generics: ops,
            kind,
            ..
        } = value;

        let desc = self.set.descriptor(&l.to_token_stream());
        let proof = &self.proof;
        let check = value.binder("check_members");

        let first = self
            .set
            .types()
            .next()
            .ok_or_else(|| Error::new_spanned(t, "expected a nonempty representation set"))?;

        let shared = match kind {
            Kind::Quantity { .. } => quote!(<#n as #l::value::Affine>::Unit),
            Kind::Position { .. } => {
                quote!((<#n as #l::value::Position>::Frame, <#n as #l::value::Affine>::Unit))
            }
            Kind::Rate { .. } => quote!((
                <<#n as #l::value::Rate>::Amount as #l::value::Affine>::Unit,
                <<#n as #l::value::Rate>::Basis as #l::value::Affine>::Unit
            )),
            Kind::Span { .. } => quote!((
                <<#n as #l::value::Span>::Position as #l::value::Position>::Frame,
                <<#n as #l::value::Span>::Position as #l::value::Affine>::Unit
            )),
        };

        let point = match kind {
            Kind::Span { point } => quote! {
                let _: ::core::marker::PhantomData<#t> =
                    ::core::marker::PhantomData::<<#point as #l::value::ScalarValue>::Scalar>;
            },
            _ => Tokens::new(),
        };

        let int = matches!(kind, Kind::Span { .. }).then(|| quote!(+ #l::Int));
        let member = self.set.types();
        let projection = value.binder("Shared");
        let scalar = value.binder("S");
        let members = self.bound(l);

        Ok(quote! {
            impl<#t: #l::ReprFor<#n> #int> #l::__support::Selector for #n { type Members = #desc; }
            impl<#t: #members #int, #scalar: #members>
                #l::__support::Accepts<#scalar> for #n {}
            type #projection<#t> = #shared;
            fn #check #ops () {
                #point
                #proof
                let _: ::core::marker::PhantomData<#projection<#first>> =
                    ::core::marker::PhantomData::<#projection<#t>>;
            }
            #(let _ = #check::<#member>;)*
        })
    }

    pub fn pairs(&self, lib: &Path, name: &Ident) -> Tokens {
        let group = match self.set {
            Selection::FLOAT => Some(quote!(Float)),
            Selection::UNSIGNED => Some(quote!(UnsignedInt)),
            Selection::SIGNED => Some(quote!(SignedInt)),
            Selection::INT => Some(quote!(Int)),
            _ => None,
        };

        if let Some(group) = group {
            return quote!(#lib::__sety_width_pairs!(#name #group););
        }

        let mut out = Tokens::new();

        for src in self.set.members() {
            for dst in self.set.members() {
                if src == dst {
                    continue;
                }

                let (a, b) = (Ident::new(src, name.span()), Ident::new(dst, name.span()));
                out.extend(quote!(#lib::__sety_width_pairs!(#name #a #b);));
            }
        }

        out
    }
}
