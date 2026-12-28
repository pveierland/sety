//! Nominal string views and owners. Owners always borrow a real raw slice
//! through AsRef. The projection derive handles the transparent view only.
pub(super) mod projection;

use super::*;
use syn::{
    Attribute, Meta, Path, Token, TypePath,
    visit_mut::{self, VisitMut},
};

struct ChildScope;

impl VisitMut for ChildScope {
    fn visit_path_mut(&mut self, p: &mut Path) {
        if p.leading_colon.is_none() && !p.segments.is_empty() {
            if p.segments[0].ident == "self" {
                p.segments[0].ident = Ident::new("super", p.segments[0].ident.span());
            } else if p.segments[0].ident == "super" {
                p.segments.insert(0, parse_quote!(super));
            }
        }

        visit_mut::visit_path_mut(self, p);
    }
}

fn inert(meta: &Meta, field: bool) -> Result<()> {
    let path = meta.path();

    if path.is_ident("cfg_attr") {
        let Meta::List(list) = meta else {
            return Err(Error::new_spanned(meta, "expected cfg_attr(...)"));
        };

        let nested =
            list.parse_args_with(syn::punctuated::Punctuated::<Meta, Token![,]>::parse_terminated)?;

        for m in nested.iter().skip(1) {
            inert(m, field)?
        }

        return Ok(());
    }

    if [
        "doc",
        "allow",
        "expect",
        "warn",
        "deny",
        "forbid",
        "deprecated",
    ]
    .iter()
    .any(|k| path.is_ident(k))
        || (!field && ["cfg", "must_use", "repr"].iter().any(|k| path.is_ident(k)))
    {
        return Ok(());
    }

    Err(Error::new_spanned(
        meta,
        "checked strings cannot use derives or transformations, use an external impl or field adapter",
    ))
}

struct Validator {
    error: Tokens,
    function: Tokens,
}

impl Validator {
    fn parse(
        args: &Arguments,
        lib: &Path,
        raw: &Tokens,
        domain: &Tokens,
        param: Option<&Ident>,
    ) -> Result<Option<Self>> {
        let mut validators = ["validate", "validate_as", "validate_with"]
            .into_iter()
            .filter_map(|key| args.get(key).map(|arg| (key, arg)));

        let first = validators.next();

        if let (Some((key, _)), Some((next, arg))) = (first, validators.next()) {
            return Err(Error::new_spanned(
                arg,
                format!("choose one validator, {next} conflicts with {key}"),
            ));
        }

        if !matches!(first, Some(("validate", _))) {
            args.forbid(
                "validate_error",
                "validate_error requires validate = function_path",
            )?;
        }

        let Some((key, arg)) = first else {
            return Ok(None);
        };

        let path = |key: &str| -> Result<TypePath> {
            let mut path = args.link("string", key)?;
            let mut names = Names::default();
            names.collect(path.to_token_stream());

            if names.contains("Self")
                || param.is_some_and(|id| names.contains(&id.unraw().to_string()))
            {
                return Err(Error::new_spanned(
                    path,
                    "choose one provider and error per domain, Self is allowed only as validate_as = Self",
                ));
            }

            ChildScope.visit_type_path_mut(&mut path);
            Ok(path)
        };

        let (function, error) = match key {
            "validate_as" => {
                let provider = if arg.tokens.to_string() == "Self" {
                    domain.clone()
                } else {
                    path(key)?.into_token_stream()
                };

                (
                    quote!(<#provider as #lib::Validate<#raw>>::validate),
                    quote!(<#provider as #lib::Validate<#raw>>::Error),
                )
            }
            "validate_with" => {
                let module = path(key)?;
                (quote!(#module::validate), quote!(#module::Error))
            }
            _ => {
                let f = path(key)?;

                let e = if args.get("validate_error").is_some() {
                    path("validate_error")?.into_token_stream()
                } else {
                    quote!(#lib::Error)
                };

                (quote!(#f), e)
            }
        };

        Ok(Some(Self { error, function }))
    }

    fn check(&self, raw: &Tokens, input: Tokens) -> Tokens {
        let Self { error, function } = self;

        quote! {
            let check: fn(&#raw) -> ::core::result::Result<(), #error>=#function;
            let result: ::core::result::Result<(), #error>=check(#input);
            result?;
        }
    }
}

fn comparisons(g: &Tokens, role: &Tokens, read: &Ident, hasher: &Ident) -> Tokens {
    quote! {
        impl #g ::core::cmp::PartialEq for #role {
            #[inline] fn eq(&self, other: &Self) -> ::core::primitive::bool {
                self.#read()==other.#read()
            }
        }
        impl #g ::core::cmp::Eq for #role {}
        impl #g ::core::cmp::PartialOrd for #role {
            #[inline] fn partial_cmp(&self, other: &Self) -> ::core::option::Option<::core::cmp::Ordering> {
                ::core::option::Option::Some(::core::cmp::Ord::cmp(self, other))
            }
        }
        impl #g ::core::cmp::Ord for #role {
            #[inline] fn cmp(&self, other: &Self) -> ::core::cmp::Ordering {
                ::core::cmp::Ord::cmp(self.#read(), other.#read())
            }
        }
        impl #g ::core::hash::Hash for #role {
            #[inline] fn hash<#hasher: ::core::hash::Hasher>(&self, state: &mut #hasher) {
                ::core::hash::Hash::hash(self.#read(), state)
            }
        }
    }
}

fn projection(lib: &Path, kind: &Ident, checked: bool) -> [Attribute; 2] {
    let mode = if checked {
        quote!(checked)
    } else {
        quote!(plain)
    };

    [
        parse_quote!(#[derive(#lib::__support::ProjectString)]),
        parse_quote!(#[__sety_projection(#kind, #mode)]),
    ]
}

pub fn expand(
    kind: &str,
    args: &Arguments,
    mut names: Names,
    mut item: DeriveInput,
    mut lib: Path,
) -> Result<Tokens> {
    let hash = names.fresh("H");
    let auto = args.choice("traits", &["auto", "explicit"])? == "auto";

    let checked = ["validate", "validate_with", "validate_as"]
        .iter()
        .any(|k| args.get(k).is_some());

    let vis = item.vis.clone();
    let name = item.ident.clone();
    let kind = format_ident!("{}", kind);

    let (raw, borrow, read, domain_trait, buffer) = if kind == "text" {
        (
            quote!(::core::primitive::str),
            "from_str",
            "as_str",
            quote!(Text),
            quote!(String),
        )
    } else {
        (
            quote!([::core::primitive::u8]),
            "from_bytes",
            "as_bytes",
            quote!(ByteString),
            quote!(Vec<::core::primitive::u8>),
        )
    };

    let read = format_ident!("{}", read);
    let param = projection::parameter(&item)?.map(|p| p.ident.clone());

    let Fields::Unnamed(fields) = struct_fields(&item)? else {
        return Err(Error::new_spanned(item, "expected a private tuple field"));
    };

    if fields.unnamed.len() != 1 || !matches!(fields.unnamed[0].vis, Visibility::Inherited) {
        return Err(Error::new_spanned(item, "expected one private tuple field"));
    }

    let field = &fields.unnamed[0];
    let text = matches!(&field.ty, Type::Path(p) if p.qself.is_none() && p.path.is_ident("str"));
    let bytes = matches!(&field.ty, Type::Slice(slice) if matches!(&*slice.elem, Type::Path(p) if p.qself.is_none() && p.path.is_ident("u8")));
    let standalone = text || bytes;

    if standalone && (param.is_some() || text != (kind == "text")) {
        return Err(Error::new_spanned(
            field,
            "use str for a standalone text view or [u8] for byte_string",
        ));
    }

    if !standalone
        && !matches!(&field.ty, Type::Path(p) if param.as_ref().is_none_or(|s|p.qself.is_none()&&p.path.is_ident(s)))
    {
        return Err(Error::new_spanned(
            field,
            "expected the storage parameter or a storage type path",
        ));
    }

    let sibling = if standalone || param.is_some() {
        args.forbid("view", "only a fixed owner takes view = Ident")?;
        None
    } else {
        let id: Ident = args
            .get("view")
            .ok_or_else(|| Error::new_spanned(field, "fixed owner requires view = Ident"))?
            .parse_args()?;

        if id == name {
            return Err(Error::new_spanned(
                id,
                "choose a new identifier for the view",
            ));
        }

        Some(id)
    };

    if checked {
        for attr in &item.attrs {
            inert(&attr.meta, false)?
        }

        for attr in &field.attrs {
            inert(&attr.meta, true)?
        }

        item.vis = parse_quote!(pub);
        ChildScope.visit_fields_mut(struct_fields_mut(&mut item)?);
        ChildScope.visit_generics_mut(&mut item.generics);
        ChildScope.visit_path_mut(&mut lib);
    }

    transparent(&mut item)?;

    if standalone {
        let Fields::Unnamed(fields) = struct_fields_mut(&mut item)? else {
            unreachable!()
        };

        fields.unnamed[0].ty = syn::parse2(raw.clone())?;
    }

    let cfg: Vec<_> = item
        .attrs
        .iter()
        .filter(|a| a.path().is_ident("cfg"))
        .cloned()
        .collect();

    let mut sibling_item = Tokens::new();
    let cast = projection(&lib, &kind, checked);

    let view = if let Some(v) = &sibling {
        let visibility = &item.vis;

        sibling_item = quote! {
            #(#cfg)*
            /// Borrowed view of the corresponding owned string.
            #[repr(transparent)] #[must_use]
            #(#cast)*
            #visibility struct #v(#raw);
        };

        quote!(#v)
    } else {
        item.attrs.extend(cast);

        if standalone {
            quote!(#name)
        } else {
            quote!(#name<#raw>)
        }
    };

    let domain = quote!(#name);
    let validator = Validator::parse(args, &lib, &raw, &domain, param.as_ref())?;

    let attach = if let Some(validation) = &validator {
        let from = format_ident!("try_{}", borrow);
        let error = &validation.error;
        let test = validation.check(&raw, quote!(input));

        quote! {
            /// Validates this input and borrows the same slice.
            #[inline]
            pub fn #from(input: &#raw) -> ::core::result::Result<&Self, #error> {
                #test
                ::core::result::Result::Ok(__sety_project(input))
            }
        }
    } else {
        Tokens::new()
    };

    let mut body = quote! {
        impl #view {
            #attach
            /// Borrows the underlying contents.
            #[inline] #[must_use] pub const fn #read(&self) -> &#raw { &self.0 }
            /// Length of the underlying storage in bytes.
            #[inline] pub const fn byte_count(&self) -> #lib::Quantity<#lib::unit::Byte, ::core::primitive::usize> {
                #lib::Quantity::new(self.0.len())
            }
            /// Reports whether this view has zero bytes.
            #[inline] #[must_use] pub const fn is_empty(&self) -> ::core::primitive::bool {
                self.0.is_empty()
            }
        }
        impl #lib::value::#domain_trait for #view {
            type Domain = #domain;
            type View = Self;
            #[inline] fn as_view(&self) -> &Self { self }
        }
        impl ::core::convert::AsRef<#view> for #view {
            #[inline] fn as_ref(&self) -> &Self { self }
        }
    };

    if auto {
        body.extend(comparisons(&Tokens::new(), &view, &read, &hash));
    }

    if !standalone {
        let from = format_ident!("{}", borrow);

        let stability = if checked {
            "Storage must preserve the validated contents through shared access, borrowing and copying. Do not use interior mutation to change the contents."
        } else {
            "Storage must preserve the complete contents through shared access, borrowing, copying and use as a key."
        };

        item.attrs.push(parse_quote!(#[doc = #stability]));

        let canonical = match item.generics.type_params().next() {
            Some(p) => p.default.as_ref(),
            None => struct_fields(&item)?.iter().next().map(|field| &field.ty),
        }
        .ok_or_else(|| Error::new_spanned(&item.ident, "expected a storage type"))?;

        let (owner, storage, g, clone) = match &param {
            Some(s) => (
                quote!(#name<#s>),
                quote!(#s),
                quote!(<#s: ::core::convert::AsRef<#raw>>),
                quote!(<#s: ::core::convert::AsRef<#raw> + ::core::clone::Clone>),
            ),
            None => (
                quote!(#name),
                quote!(#canonical),
                Tokens::new(),
                Tokens::new(),
            ),
        };

        let projection = if checked {
            quote!(__sety_project)
        } else {
            quote!(<#view>::#from)
        };

        let slice = quote!(<#storage as ::core::convert::AsRef<#raw>>::as_ref);
        let mut constructors = Tokens::new();

        for default in [true, false] {
            if !default && param.is_none() {
                continue;
            }

            let (generics, role, ty, ctor) = if default {
                (Tokens::new(), domain.clone(), quote!(#canonical), "new")
            } else {
                (g.clone(), owner.clone(), storage.clone(), "from_storage")
            };

            let doc = "Moves the supplied storage without making a copy.";

            let method = if let Some(validation) = &validator {
                let method = format_ident!("try_{}", ctor);
                let error = &validation.error;

                let test = validation.check(
                    &raw,
                    quote!(<#ty as ::core::convert::AsRef<#raw>>::as_ref(&storage)),
                );

                quote! {
                    #[doc = #doc] #[doc = #stability]
                    #[inline] pub fn #method(storage: #ty) -> ::core::result::Result<Self, #error> {
                        #test
                        ::core::result::Result::Ok(Self(storage))
                    }
                }
            } else {
                let method = format_ident!("{}", ctor);

                quote! {
                    #[doc = #doc] #[doc = #stability]
                    #[inline] pub const fn #method(storage: #ty) -> Self { Self(storage) }
                }
            };

            constructors.extend(quote!(impl #generics #role { #method }));
        }

        let buf = quote!(#lib::__support::#buffer);

        body.extend(quote! {
            #constructors
            impl #g #owner {
                /// Borrows the complete contents without validation or copying.
                #[inline] #[must_use] pub fn as_view(&self) -> &#view { #projection(#slice(&self.0)) }
                /// Borrows the exact storage.
                #[inline] #[must_use] pub const fn as_storage(&self) -> &#storage { &self.0 }
                /// Extracts the storage by move.
                #[inline] #[must_use] pub fn into_storage(self) -> #storage { self.0 }
            }
            impl #g #lib::value::#domain_trait for #owner {
                type Domain = #domain;
                type View = #view;
                #[inline] fn as_view(&self) -> &#view { Self::as_view(self) }
            }
            impl #g ::core::ops::Deref for #owner {
                type Target = #view;
                #[inline] fn deref(&self) -> &#view { self.as_view() }
            }
            impl #g ::core::borrow::Borrow<#view> for #owner {
                #[inline] fn borrow(&self) -> &#view { self.as_view() }
            }
            impl #g ::core::convert::AsRef<#view> for #owner {
                #[inline] fn as_ref(&self) -> &#view { self.as_view() }
            }
            impl #lib::__support::ToOwned for #view {
                type Owned = #domain;
                #[inline] fn to_owned(&self) -> #domain {
                    let buffer = <#raw as #lib::__support::ToOwned>::to_owned(self.#read());
                    #name(<#canonical as ::core::convert::From<#buf>>::from(buffer))
                }
            }
        });

        if auto {
            body.extend(comparisons(&g, &owner, &read, &hash));

            body.extend(quote! {
                impl #clone ::core::clone::Clone for #owner {
                    #[inline] fn clone(&self) -> Self { Self(::core::clone::Clone::clone(&self.0)) }
                }
            });
        }
    }

    let items = quote! {
        #item
        #sibling_item
        #(#cfg)*
        #[allow(unused_qualifications, deprecated)]
        const _: () = { #body };
    };

    if !checked {
        return Ok(items);
    }

    let module = names.fresh(&format!("__sety_{}", name.unraw()));
    let views = sibling.iter();

    Ok(quote! {
        #(#cfg)*
        #[allow(non_snake_case, deprecated, unused_qualifications)]
        mod #module {
            #[allow(unused_imports)]
            use super::*;
            #items
        }
        #(#cfg)*
        #[allow(deprecated, unused_imports)]
        #vis use #module::{ #name #(, #views)*};
    })
}
