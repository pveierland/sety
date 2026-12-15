//! The only string reference cast. This derive sees the final, configured
//! item, including the effects of attributes after the sety declaration.
use super::*;
use syn::{GenericParam, Token, TraitBoundModifier, TypeParamBound, punctuated::Punctuated};

pub fn parameter(item: &DeriveInput) -> Result<Option<&syn::TypeParam>> {
    if item.generics.params.is_empty() && item.generics.where_clause.is_none() {
        return Ok(None);
    }

    if item.generics.params.len() == 1
        && item.generics.where_clause.is_none()
        && let GenericParam::Type(p) = &item.generics.params[0]
        && p.attrs.is_empty()
        && p.bounds.len() == 1
        && let TypeParamBound::Trait(b) = &p.bounds[0]
        && matches!(b.modifier, TraitBoundModifier::Maybe(_))
        && b.path.is_ident("Sized")
        && b.lifetimes.is_none()
        && matches!(p.default, Some(Type::Path(_)))
    {
        return Ok(Some(p));
    }

    Err(Error::new_spanned(
        item,
        "expected one storage parameter with only ?Sized and a default storage path",
    ))
}

// A standalone declaration rewrites the field to an absolute primitive
// path. Reject aliases, local lookalikes and associated types, even if the
// user invokes the hidden layout derive directly.
fn primitive(ty: &Type, expected: &str) -> bool {
    let Type::Path(path) = ty else { return false };

    path.qself.is_none()
        && path.path.leading_colon.is_some()
        && path.path.segments.len() == 3
        && path
            .path
            .segments
            .iter()
            .zip(["core", "primitive", expected])
            .all(|(s, name)| s.ident == name && s.arguments.is_empty())
}

pub fn derive(item: DeriveInput) -> Result<Tokens> {
    let invalid = || Error::new_spanned(&item, "expected a transparent one-field string view");
    let mut repr = item.attrs.iter().filter(|a| a.path().is_ident("repr"));

    if !repr
        .next()
        .is_some_and(|r| r.parse_args::<Ident>().is_ok_and(|i| i == "transparent"))
        || repr.next().is_some()
    {
        return Err(invalid());
    }

    let Fields::Unnamed(fields) = struct_fields(&item)? else {
        return Err(invalid());
    };

    if fields.unnamed.len() != 1 || !matches!(fields.unnamed[0].vis, Visibility::Inherited) {
        return Err(invalid());
    }

    let field = &fields.unnamed[0].ty;

    let options = item
        .attrs
        .iter()
        .find(|a| a.path().is_ident("__sety_projection"))
        .ok_or_else(invalid)?
        .parse_args_with(Punctuated::<Ident, Token![,]>::parse_terminated)?;

    if options.len() != 2 {
        return Err(invalid());
    }

    let (raw, constructor) = match options[0].to_string().as_str() {
        "text" => (quote!(::core::primitive::str), quote!(from_str)),
        "byte_string" => (quote!([::core::primitive::u8]), quote!(from_bytes)),
        _ => return Err(invalid()),
    };

    let name = &item.ident;

    let view = if let Some(p) = parameter(&item)? {
        if !matches!(field, Type::Path(t) if t.qself.is_none() && t.path.is_ident(&p.ident)) {
            return Err(invalid());
        }

        quote!(#name<#raw>)
    } else {
        let correct = match field {
            Type::Slice(s) if options[0] == "byte_string" => primitive(&s.elem, "u8"),
            _ => options[0] == "text" && primitive(field, "str"),
        };

        if !correct {
            return Err(invalid());
        }

        quote!(#name)
    };

    // SAFETY: the verified repr(transparent) tuple has exactly one field,
    // precisely the input slice (including at the generic specialization).
    // Both pointees have the same layout, alignment and validity. The cast
    // retains address, provenance and length, never creates mutable access
    // and the result lifetime is tied to the input reference.
    let body = quote! { unsafe { &*(input as *const #raw as *const #view) } };

    match options[1].to_string().as_str() {
        "checked" => Ok(quote! {
            #[inline(always)] const fn __sety_project(input: &#raw) -> &#view { #body }
        }),
        "plain" => Ok(quote! {
            impl #view {
                /// Borrows the full input in this domain without copying.
                #[inline] #[must_use] pub const fn #constructor(input: &#raw) -> &Self { #body }
            }
        }),
        _ => Err(invalid()),
    }
}
