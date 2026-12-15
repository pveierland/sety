//! Downstream declarations. A tag's key is evaluated at its definition site.
use crate::{Arguments, Names};
use proc_macro2::{Ident, TokenStream};
use quote::{format_ident, quote};
use syn::{DeriveInput, Fields, LitStr, Path, Result, Type, ext::IdentExt};

// Require the fn(M) -> M shape and let Rust resolve the imported field
// constructor. A local lookalike named PhantomData must fail the witness.
fn marker<'a>(item: &'a DeriveInput, names: &mut Names) -> Result<(&'a Fields, TokenStream)> {
    let reject = |msg| syn::Error::new_spanned(&item.ident, msg);

    let syn::Data::Struct(data) = &item.data else {
        return Err(reject("expected a struct for the marker"));
    };

    if item.generics.where_clause.is_some() {
        return Err(reject("marker cannot have a where clause"));
    }

    if item.generics.params.is_empty() {
        return if matches!(data.fields, Fields::Unit) {
            Ok((&data.fields, TokenStream::new()))
        } else {
            Err(reject("expected a unit struct"))
        };
    }

    let Some(syn::GenericParam::Type(t)) = item.generics.params.first() else {
        return Err(reject(
            "expected one static type parameter without a default",
        ));
    };

    if item.generics.params.len() != 1
        || t.default.is_some()
        || t.bounds.len() != 1
        || !matches!(t.bounds.first(), Some(syn::TypeParamBound::Lifetime(l)) if l.ident=="static")
    {
        return Err(reject(
            "expected one static type parameter without a default",
        ));
    }

    let id = &t.ident;
    let bad = || reject("expected invariant PhantomData<fn(M) -> M> in one private field");

    let Fields::Unnamed(fields) = &data.fields else {
        return Err(bad());
    };

    let field = fields.unnamed.first().ok_or_else(bad)?;

    if fields.unnamed.len() != 1 || !matches!(field.vis, syn::Visibility::Inherited) {
        return Err(bad());
    }

    let ty = &field.ty;

    let Type::Path(path) = ty else {
        return Err(bad());
    };

    let last = path.path.segments.last().ok_or_else(bad)?;

    let syn::PathArguments::AngleBracketed(args) = &last.arguments else {
        return Err(bad());
    };

    let Some(syn::GenericArgument::Type(Type::BareFn(signature))) = args.args.first() else {
        return Err(bad());
    };

    let parameter =
        |ty: &Type| matches!(ty, Type::Path(p) if p.qself.is_none() && p.path.is_ident(id));

    if args.args.len() != 1
        || signature.inputs.len() != 1
        || !parameter(&signature.inputs[0].ty)
        || !matches!(&signature.output, syn::ReturnType::Type(_, ty) if parameter(ty))
        || signature.abi.is_some()
        || signature.lifetimes.is_some()
        || signature.unsafety.is_some()
        || signature.variadic.is_some()
    {
        return Err(bad());
    }

    let check = names.fresh("__sety_field");
    let value = names.fresh("__sety_value");

    Ok((
        &data.fields,
        quote! {
            const _: () = {
                fn #check<#id: 'static>(#value: #ty) -> ::core::marker::PhantomData<fn(#id) -> #id> {
                    #value
                }
                let _ = #check::<()>;
            };
        },
    ))
}

pub(crate) fn prefix(lib: &Path, args: &Arguments, item: &DeriveInput) -> Result<TokenStream> {
    let name = &item.ident;

    if !item.generics.params.is_empty() || !matches!(crate::struct_fields(item)?, Fields::Unit) {
        return Err(syn::Error::new_spanned(
            item,
            "expected a nongeneric prefix marker",
        ));
    }

    let factor = args
        .get("factor")
        .ok_or_else(|| syn::Error::new(name.span(), "expected factor(N) or factor(N,D)"))?;

    let factor = super::factor_type(lib, factor)?;

    let label = args
        .text("symbol")?
        .ok_or_else(|| syn::Error::new(name.span(), "expected a nonempty symbol"))?;

    Ok(quote! {
        impl #lib::Prefix for #name {
            type Factor = #factor;
            const TEXT: #lib::SymbolText = #lib::unwrap(#lib::SymbolText::try_new(#label));
        }
    })
}

pub(crate) fn frame(
    root: &Path,
    args: &Arguments,
    item: &DeriveInput,
    names: &mut Names,
) -> Result<TokenStream> {
    let name = &item.ident;
    let of = args.link("frame", "of")?;
    let (_, witness) = marker(item, names)?;
    let (params, types, _) = item.generics.split_for_impl();

    Ok(quote! {
        #item
        #witness
        impl #params #root::Frame for #name #types {
            type Base = <#of as #root::Unit>::Base;
        }
    })
}

pub(crate) fn unit(
    root: &Path,
    args: &Arguments,
    item: &DeriveInput,
    names: &mut Names,
) -> Result<TokenStream> {
    let of = args.get("of").map(|arg| &arg.tokens);
    let element = args.get("element").map(|arg| &arg.tokens);
    let namespace = args.text("namespace")?;
    let symbol = args.text("symbol")?;
    let factor = args.get("factor");
    let name = &item.ident;
    let vis = &item.vis;
    let attrs = &item.attrs;
    let reject = |msg| syn::Error::new_spanned(name, msg);

    if attrs
        .iter()
        .any(|a| a.path().is_ident("derive") || a.path().is_ident("repr"))
    {
        return Err(reject("a unit alias cannot own derives or repr"));
    }

    let label = symbol.as_ref().map(|s| {
        quote! {
            #[allow(non_upper_case_globals)]
            #vis const #name:#root::Name<#name>=#root::unwrap(#root::Name::try_new(#s));
        }
    });

    let (fields, witness) = marker(item, names)?;

    if let Some(param) = item.generics.type_params().next() {
        if of.is_some() || factor.is_some() || symbol.is_some() {
            return Err(reject(
                "generic unit accepts only namespace, element and crate_path",
            ));
        }

        if let Some(model) = element
            && !syn::parse2::<syn::TypePath>(model.clone())
                .is_ok_and(|p| p.qself.is_none() && p.path.is_ident(&param.ident))
        {
            return Err(syn::Error::new_spanned(
                model,
                format!("use element = {}", param.ident),
            ));
        }
    }

    if let Some(u) = of {
        if namespace.is_some() || element.is_some() {
            return Err(reject(
                "only a base can declare a namespace, model or type parameter",
            ));
        }

        let unit = names.fresh("U");
        let check = names.fresh("__sety_unit");

        let ty = if let Some(list) = factor {
            let factor = super::factor_type(root, list)?;
            quote!(#root::unit::Product<#factor,#u>)
        } else {
            quote!(#u)
        };

        return Ok(quote! {
            #(#attrs)* #vis type #name=#ty;
            const _:()={fn #check<#unit:#root::Unit>(){} let _=#check::<#name>;};
            #label
        });
    }

    if factor.is_some() {
        return Err(reject("factor requires of"));
    }

    let tag = format_ident!("__Sety{}Definition", name.unraw());
    let definition = definition(root, name, &tag, &item.generics, namespace, symbol);
    let (params, types, where_) = item.generics.split_for_impl();

    let model = element.map(|t| {
        quote! {
            impl #params #root::__support::Model for #tag #types #where_ {type Element=#t;}
        }
    });

    Ok(quote! {
        #[doc(hidden)]
        #vis struct #tag #params #fields #where_;
        #witness
        #definition
        #model
        #(#attrs)*
        #vis type #name #types = #root::__support::Form<
            #root::__support::Term<
                #root::__support::By<#root::__support::Declared<#tag #types>>,
                #root::__support::P1,
            >,
            #root::__support::End,
        >;
        #label
    })
}

pub(crate) fn independent(lib: &Path, args: &Arguments, name: &Ident) -> Result<TokenStream> {
    let namespace = args.text("namespace")?;
    let symbol = args.text("symbol")?;

    Ok(definition(
        lib,
        name,
        name,
        &syn::Generics::default(),
        namespace,
        symbol,
    ))
}

// Both base units and self quantities own an independent atom. Compute
// its fingerprint once at the declaration site. Repeating package_key in
// each octet bloats downstream metadata and const evaluation work.
fn definition(
    root: &Path,
    name: &Ident,
    tag: &Ident,
    generics: &syn::Generics,
    namespace: Option<LitStr>,
    symbol: Option<LitStr>,
) -> TokenStream {
    let mut names = Names::default();
    names.collect(quote!(#root #name #tag #generics));
    let hash = names.fresh("__SETY_KEY");
    let fmt = names.fresh("f");
    let (params, types, _) = generics.split_for_impl();

    let arguments = generics.type_params().map(|p| {
        let arg = &p.ident;

        quote! {
            #fmt.write_str("<")?;
            #fmt.write_str(::core::any::type_name::<#arg>())?;
            #fmt.write_str(">")?;
        }
    });

    let sym = symbol.map(|s| {
        quote! {
            const SYMBOL: ::core::option::Option<#root::Symbol> =
                ::core::option::Option::Some(#root::unwrap(#root::Symbol::try_new(#s)));
        }
    });

    let id = name.unraw().to_string();

    let scope = match namespace {
        Some(s) => quote!(#root::__support::key(::core::concat!(#s,"::",#id))),
        None => {
            quote!(#root::__support::package_key(::core::option_env!("CARGO_PKG_NAME"),::core::option_env!("CARGO_PKG_VERSION"),::core::module_path!(),#id))
        }
    };

    let mut key = quote!(#root::__support::Nil);

    for shift in (0..16).rev().map(|i| i * 8) {
        key = quote!(#root::__support::Word<{
            ((#hash >> #shift) & 255) as ::core::primitive::usize
        },#key>);
    }

    quote! {
        const _: () = {
            const #hash: ::core::primitive::u128 = #scope;
            impl #params #root::__support::Definition for #tag #types {
                type Key = #key;
                fn name(#fmt: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                    #fmt.write_str(::core::concat!(::core::module_path!(), "::", #id))?;
                    #(#arguments)*
                    ::core::result::Result::Ok(())
                }
                #sym
            }
        };
    }
}

#[cfg(test)]
mod tests {
    use crate::expand;
    use quote::quote;
    use syn::{DeriveInput, parse_quote};

    #[test]
    fn invalid_markers_and_factors() {
        let item: DeriveInput = parse_quote!(
            struct Tick;
        );

        for (attr, reason) in [
            (quote!(symbol = ""), "nonempty"),
            (quote!(of = Byte, element = E), "base"),
            (quote!(factor(4)), "requires of"),
            (quote!(of = Byte, factor(4u32)), "u64"),
            (quote!(of = Byte, factor(1, 0)), "positive"),
            (quote!(of = Byte, factor(2), factor(3)), "duplicate"),
            (quote!(of = Byte, factor(1, 2, 3)), "one or two"),
        ] {
            let err = expand("unit", attr, item.clone(), None).unwrap_err();
            assert!(err.to_string().contains(reason), "{err}");
        }

        assert!(expand("unit", quote!(crate_path=::sety::), item.clone(), None).is_err());

        assert!(
            expand("frame", quote!(), item, None)
                .unwrap_err()
                .to_string()
                .contains("frame.of")
        );

        let generic: DeriveInput = parse_quote!(
            struct Slot<T: 'static>(core::marker::PhantomData<fn(T) -> T>);
        );

        for attr in [
            quote!(symbol = "s"),
            quote!(element = Other),
            quote!(of = Byte),
            quote!(factor(2)),
        ] {
            assert!(expand("unit", attr, generic.clone(), None).is_err());
        }
    }
}
