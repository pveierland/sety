//! Reserve caller identifiers and choose fresh binders for generated items.
use proc_macro2::{Ident, TokenStream, TokenTree};
use quote::format_ident;
use std::collections::BTreeSet;
use syn::ext::IdentExt;

// Include caller paths and nested generic arguments, even on concrete items.
#[derive(Default)]
pub(super) struct Names(BTreeSet<String>);

impl Names {
    pub(super) fn collect(&mut self, input: TokenStream) {
        for token in input {
            match token {
                TokenTree::Ident(id) => {
                    self.0.insert(id.unraw().to_string());
                }
                TokenTree::Group(group) => self.collect(group.stream()),
                _ => {}
            }
        }
    }

    pub(super) fn contains(&self, name: &str) -> bool {
        self.0.contains(name)
    }

    pub(super) fn fresh(&mut self, base: &str) -> Ident {
        let mut name = base.to_owned();
        let mut suffix = 0;

        while !self.0.insert(name.clone()) {
            suffix += 1;
            name = format!("{base}{suffix}");
        }

        format_ident!("{}", name)
    }
}

#[test]
fn nested_links_and_generated_binders_stay_distinct() {
    let mut names = Names::default();

    names.collect(quote::quote! {
        #[position(frame = V, delta = D<modname::Pair<S, r#V1>>, crate_path = U)]
        struct D1<T>(T);
    });

    for (proposed, expected) in [
        ("V", "V2"),
        ("V", "V3"),
        ("D", "D2"),
        ("S", "S1"),
        ("T", "T1"),
        ("U", "U1"),
    ] {
        assert_eq!(names.fresh(proposed), expected);
    }
}
