use std::collections::BTreeMap;

use syn::{MetaList, Path, Token, TypePath, parse::Parser};

use super::*;

#[derive(Default)]
pub(super) struct Arguments(BTreeMap<String, MetaList>);

impl Arguments {
    pub fn parse(group: &str, input: Tokens) -> Result<Self> {
        let allowed: &[&str] = match group {
            "text" | "byte_string" => &[
                "view",
                "validate",
                "validate_error",
                "validate_as",
                "validate_with",
                "traits",
                "crate_path",
            ],
            "prefix" => &["factor", "symbol", "crate_path"],
            "unit" => &[
                "of",
                "element",
                "factor",
                "symbol",
                "namespace",
                "crate_path",
            ],
            "frame" => &["of", "crate_path"],
            "quantity" => &[
                "unit",
                "symbol",
                "namespace",
                "extent",
                "signed_delta",
                "repr",
                "conversion_traits",
                "ops",
                "traits",
                "format",
                "crate_path",
            ],
            "position" => &[
                "frame",
                "delta",
                "repr",
                "conversion_traits",
                "ops",
                "traits",
                "format",
                "index",
                "crate_path",
            ],
            "rate" => &[
                "amount",
                "per",
                "repr",
                "conversion_traits",
                "ops",
                "traits",
                "format",
                "crate_path",
            ],
            "span" => &[
                "repr",
                "conversion_traits",
                "traits",
                "format",
                "index",
                "crate_path",
            ],
            "format" => &["debug", "display", "numeric"],
            "index" => &["element"],
            _ => {
                return Err(Error::new(
                    proc_macro2::Span::call_site(),
                    "unknown declaration kind",
                ));
            }
        };

        let mut args = Self::default();

        syn::meta::parser(|arg| {
            let path = &arg.path;
            let name = path.to_token_stream().to_string();

            if !allowed.contains(&name.as_str()) {
                return Err(arg.error(format!(
                    "unknown {group}.{name}, expected one of {}",
                    allowed.join(", ")
                )));
            }

            let tokens = match name.as_str() {
                "format" | "index" | "factor" => {
                    if !arg.input.peek(syn::token::Paren) {
                        let form = match name.as_str() {
                            "format" => "format(display = raw)",
                            "index" => "index(element = E)",
                            _ => "factor(N) or factor(N,D)",
                        };

                        return Err(arg.error(format!("expected {form}")));
                    }

                    let content;
                    syn::parenthesized!(content in arg.input);
                    content.parse::<Tokens>()?
                }
                _ => {
                    if !arg.input.peek(Token![=]) {
                        return Err(arg.error(format!("expected {name} = value")));
                    }

                    let value = arg.value()?;

                    match name.as_str() {
                        "symbol" | "namespace" => value.parse::<syn::LitStr>()?.into_token_stream(),
                        "repr" if value.peek(syn::token::Bracket) => {
                            value.parse::<proc_macro2::TokenTree>()?.into_token_stream()
                        }
                        "crate_path" => value
                            .call(Path::parse_mod_style)
                            .map_err(|e| Error::new(e.span(), "expected a path in crate_path"))?
                            .into_token_stream(),
                        "repr" | "validate_with" => {
                            value.call(Path::parse_mod_style)?.into_token_stream()
                        }
                        "of" | "element" if group == "unit" => {
                            value.parse::<Type>()?.into_token_stream()
                        }
                        "of" | "validate" | "validate_as" | "validate_error" | "unit" | "frame"
                        | "delta" | "extent" | "signed_delta" | "amount" | "per" | "element" => {
                            value.parse::<TypePath>()?.into_token_stream()
                        }
                        _ => value.parse::<Ident>()?.into_token_stream(),
                    }
                }
            };

            if tokens.is_empty() {
                return Err(arg.error(format!("expected a value in {group}.{name}")));
            }

            if let Some(first) = args.0.get(&name) {
                let mut e = arg.error(format!("duplicate {group}.{name}"));
                e.combine(Error::new_spanned(first, "first occurrence here"));
                return Err(e);
            }

            args.0.insert(
                name,
                MetaList {
                    path: arg.path,
                    delimiter: syn::MacroDelimiter::Paren(Default::default()),
                    tokens,
                },
            );

            Ok(())
        })
        .parse2(input)?;

        Ok(args)
    }

    pub fn text(&self, key: &str) -> Result<Option<syn::LitStr>> {
        let literal = self
            .get(key)
            .map(MetaList::parse_args::<syn::LitStr>)
            .transpose()?;

        if let Some(s) = &literal
            && s.value().is_empty()
        {
            return Err(Error::new_spanned(s, format!("expected nonempty {key}")));
        }

        Ok(literal)
    }

    pub fn get(&self, key: &str) -> Option<&MetaList> {
        self.0.get(key)
    }

    pub fn group(&self, key: &str) -> Result<Self> {
        self.get(key).map_or_else(
            || Ok(Self::default()),
            |l| Self::parse(key, l.tokens.clone()),
        )
    }

    pub fn library(&self) -> Result<Path> {
        self.get("crate_path").map_or_else(
            || Ok(parse_quote!(::sety)),
            |l| {
                l.parse_args_with(Path::parse_mod_style)
                    .map_err(|_| Error::new_spanned(l, "expected a path in crate_path"))
            },
        )
    }

    pub fn link(&self, group: &str, key: &str) -> Result<TypePath> {
        self.get(key)
            .ok_or_else(|| {
                Error::new(
                    proc_macro2::Span::call_site(),
                    format!("missing {group}.{key}"),
                )
            })?
            .parse_args()
            .map_err(|e| Error::new(e.span(), format!("expected type path for {group}.{key}")))
    }

    pub fn choice<'a>(&self, key: &str, choices: &[&'a str]) -> Result<&'a str> {
        let Some(list) = self.get(key) else {
            return Ok(choices[0]);
        };

        choices
            .iter()
            .copied()
            .find(|x| list.tokens.to_string() == *x)
            .ok_or_else(|| {
                Error::new_spanned(
                    list,
                    format!("expected {key} to be one of {}", choices.join(", ")),
                )
            })
    }

    pub fn forbid(&self, key: &str, message: &str) -> Result<()> {
        if let Some(list) = self.get(key) {
            return Err(Error::new_spanned(list, message));
        }

        Ok(())
    }
}
