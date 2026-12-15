//! One primitive vocabulary for set identity and numeric family selection.
use proc_macro2::{Ident, Span, TokenStream};
use quote::{format_ident, quote};
use syn::{
    Error, Result, Token, Visibility,
    parse::{Parse, ParseStream},
};

pub const PRIMITIVES: [&str; 14] = [
    "u8", "i8", "u16", "i16", "u32", "i32", "u64", "i64", "u128", "i128", "usize", "isize", "f32",
    "f64",
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Profile {
    Unsigned,
    Signed,
    Int,
    Float,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Selection(pub u16);

impl Selection {
    pub const FLOAT: Self = Self(0x3000);
    pub const INT: Self = Self(0xfff);
    pub const SIGNED: Self = Self(0xaaa);
    pub const UNSIGNED: Self = Self(0x555);

    pub fn members(self) -> impl Iterator<Item = &'static str> {
        PRIMITIVES
            .into_iter()
            .enumerate()
            .filter_map(move |(index, ty)| (self.0 & (1 << index) != 0).then_some(ty))
    }

    pub fn types(self) -> impl Iterator<Item = TokenStream> {
        self.members().map(|member| {
            let ty = Ident::new(member, Span::call_site());
            quote!(::core::primitive::#ty)
        })
    }

    pub fn single(name: &str) -> Option<Self> {
        PRIMITIVES
            .iter()
            .position(|&p| p == name)
            .map(|i| Self(1 << i))
    }

    pub fn list(input: ParseStream<'_>) -> Result<Self> {
        let members;
        syn::bracketed!(members in input);
        let mut mask = 0;

        while !members.is_empty() {
            let primitive: Ident = members.parse()?;

            let Some(index) = PRIMITIVES.iter().position(|&p| primitive == p) else {
                return Err(Error::new(
                    primitive.span(),
                    "expected a primitive integer or float name",
                ));
            };

            let bit = 1 << index;

            if mask & bit != 0 {
                return Err(Error::new(primitive.span(), "duplicate representation"));
            }

            mask |= bit;

            if !members.is_empty() {
                members.parse::<Token![,]>()?;
            }
        }

        if mask == 0 {
            return Err(members.error("expected a nonempty representation set"));
        }

        Ok(Self(mask))
    }

    pub fn profile(self) -> Option<Profile> {
        let u = self.0 & Self::UNSIGNED.0;
        let i = self.0 & Self::SIGNED.0;

        if self.0 & Self::FLOAT.0 != 0 {
            return (self.0 & Self::INT.0 == 0).then_some(Profile::Float);
        }

        match (u, i) {
            (0, 0) => None,
            (_, 0) => Some(Profile::Unsigned),
            (0, _) => Some(Profile::Signed),
            _ if u << 1 == i => Some(Profile::Int),
            _ => None,
        }
    }

    pub fn descriptor(self, lib: &TokenStream) -> TokenStream {
        let bits = (0..PRIMITIVES.len()).map(|i| {
            let flag = if self.0 & (1 << i) != 0 {
                "Present"
            } else {
                "Absent"
            };

            let flag = Ident::new(flag, Span::call_site());
            quote!(#lib::__support::#flag)
        });

        quote!((#(#bits,)*))
    }

    pub fn helper(self) -> Ident {
        let mask = if self.profile().is_some() { self.0 } else { 0 };
        format_ident!("__sety_members_{}", mask)
    }

    pub fn export(self, lib: &TokenStream, vis: &Visibility, name: &Ident) -> TokenStream {
        let helper = self.helper();

        quote! {
            #[doc(hidden)]
            #[allow(unused_imports)]
            #vis use #lib::#helper as #name;
        }
    }
}

// One shared callback for each usable numeric selection, and a single
// rejection callback for all other sets. No registration or source scans.
pub fn callbacks() -> TokenStream {
    let mut out = TokenStream::new();

    for mask in 0..1 << PRIMITIVES.len() {
        let set = Selection(mask);

        if mask != 0 && set.profile().is_none() {
            continue;
        }

        let name = set.helper();

        out.extend(quote! {
            #[doc(hidden)]
            #[macro_export]
            macro_rules! #name {
                ($resume: path, $($input: tt)*) => { $resume! { #mask $($input)* } };
            }
        });
    }

    out
}

pub struct Declaration {
    lib: TokenStream,
    vis: Visibility,
    name: Ident,
    set: Selection,
}

impl Parse for Declaration {
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let root;
        syn::bracketed!(root in input);
        let lib = root.parse()?;
        let vis = input.parse()?;
        let name = input.parse()?;
        input.parse::<Token![ = ]>()?;
        let set = Selection::list(input)?;

        Ok(Self {
            lib,
            vis,
            name,
            set,
        })
    }
}

impl Declaration {
    pub fn expand(self) -> TokenStream {
        let Self {
            lib,
            vis,
            name,
            set,
        } = self;

        let descriptor = set.descriptor(&lib);
        let helper = set.export(&lib, &vis, &name);

        quote! {
            #vis type #name = #lib::__support::Set<#descriptor>;
            #helper
        }
    }
}
