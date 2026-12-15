use super::*;

impl Value<'_> {
    pub fn decorate(&self, item: &mut DeriveInput) -> Result<()> {
        transparent(item)?;
        let format = self.args.group("format")?;

        if self.args.choice("traits", &["auto", "explicit"])? == "explicit" {
            format.forbid("debug", "format.debug conflicts with traits = explicit")?;
        } else {
            // Emit one derive list. A field alias leaves its numeric profile
            // to rustc, so its conditional ordering impls are emitted
            // separately.
            let partial = (!self.opaque).then(|| quote!(::core::cmp::PartialOrd,));

            let ordered = (!self.opaque && self.profile != Profile::Float)
                .then(|| quote!(::core::cmp::Eq, ::core::cmp::Ord, ::core::hash::Hash,));

            let debug = (format.choice("debug", &["named", "manual"])? == "named"
                && !matches!(self.kind, Kind::Span { .. }))
            .then(|| quote!(::core::fmt::Debug,));

            item.attrs.push(parse_quote! {
                #[derive(
                    ::core::clone::Clone, ::core::marker::Copy, ::core::default::Default,
                    ::core::cmp::PartialEq, #partial #ordered #debug
                )]
            });
        }

        Ok(())
    }

    pub fn traits(&self) -> Result<Tokens> {
        let mut out = self.formatting()?;

        if self.profile != Profile::Float {
            out.extend(self.checked());
        }

        if let Kind::Span { point } = &self.kind {
            out.extend(self.span_traits(point))
        }

        if self.args.get("index").is_some() {
            out.extend(self.index()?)
        }

        out.extend(self.operators()?);
        Ok(out)
    }

    fn formatting(&self) -> Result<Tokens> {
        let Self {
            generics: g,
            local: n,
            name,
            ..
        } = self;

        let mut out = Tokens::new();
        let format = self.args.group("format")?;
        let span = matches!(self.kind, Kind::Span { .. });

        let display = format.choice(
            "display",
            if span {
                &["core", "manual"]
            } else {
                &["core", "raw", "manual"]
            },
        )?;

        if span {
            format.forbid("numeric", "span has no numeric format")?;

            if self.args.choice("traits", &["auto", "explicit"])? == "auto"
                && format.choice("debug", &["named", "manual"])? == "named"
            {
                out.extend(quote! {
                    impl #g ::core::fmt::Debug for #n {
                        fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                            f.debug_tuple(::core::stringify!(#name)).field(&(self.0.raw_range())).finish()
                        }
                    }
                });
            }
        }

        let numeric = format.choice("numeric", &["raw", "manual", "core"])?;

        let traits: &[&str] = if span {
            &[]
        } else if self.profile == Profile::Float {
            &["LowerExp", "UpperExp"]
        } else {
            &["Binary", "Octal", "LowerHex", "UpperHex"]
        };

        for name in traits.iter().copied().chain(["Display"]) {
            let value = match if name == "Display" { display } else { numeric } {
                "core" => quote!(self.into_core()),
                "raw" => quote!(self.0),
                _ => continue,
            };

            let name = Ident::new(name, proc_macro2::Span::call_site());

            out.extend(quote! {
                impl #g ::core::fmt::#name for #n {
                    #[inline] fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                        ::core::fmt::#name::fmt(&#value, f)
                    }
                }
            });
        }

        Ok(out)
    }

    fn checked(&self) -> Tokens {
        let Self {
            lib: l,
            generics: g,
            local: n,
            kind,
            scalar: t,
            ..
        } = self;

        let mut out = Tokens::new();

        let q = match kind {
            Kind::Quantity { .. } => {
                out.extend(quote! {
                    #l::__sety_impl!{ #g #l::ops::CheckedMul<#t> for #n {
                        type Output = Self;
                        #[inline] fn checked_mul(self, rhs: #t) -> ::core::option::Option<Self> {
                            self.checked_mul(rhs)
                        }
                    } }
                });

                quote!(Self)
            }
            Kind::Position { delta, .. } => quote!(#delta),
            Kind::Span { point } => quote!(<#point as #l::value::Affine>::Delta),
            Kind::Rate { amount, per } => {
                return quote! {
                    #l::__sety_impl!{ #g #l::ops::CheckedMul<#per> for #n {
                        type Output = #amount;
                        #[inline] fn checked_mul(self, rhs: #per) -> ::core::option::Option<Self::Output> {
                            self.checked_apply(rhs)
                        }
                    } }
                };
            }
        };

        out.extend(quote! {
            #l::__sety_impl!{ #g #l::ops::CheckedAdd<#q> for #n {
                type Output = Self;
                #[inline] fn checked_add(self, rhs: #q) -> ::core::option::Option<Self> {
                    self.checked_add(rhs)
                }
            } }
            #l::__sety_impl!{ #g #l::ops::CheckedSub<#q> for #n {
                type Output = Self;
                #[inline] fn checked_sub(self, rhs: #q) -> ::core::option::Option<Self> {
                    self.checked_sub(rhs)
                }
            } }
        });

        out
    }

    fn span_traits(&self, p: &Tokens) -> Tokens {
        let Self {
            lib: l,
            generics: g,
            local: n,
            ..
        } = self;

        quote! {
            impl #g #l::index::SliceKey<#p> for #n {
                type Raw = ::core::ops::Range<::core::primitive::usize>;
                #[inline] fn resolve(self, d: Self::Raw) -> ::core::option::Option<Self::Raw> {
                    #l::index::span_key(self, d)
                }
                #[inline] #[track_caller]
                fn __sety_index(self, d: Self::Raw) -> Self::Raw {
                    #l::index::SliceKey::__sety_index(#l::value::Value::into_core(self), d)
                }
            }
            impl #g ::core::iter::IntoIterator for #n {
                type Item = #p;
                type IntoIter = #l::span::Iter<#p>;
                #[inline] fn into_iter(self) -> Self::IntoIter { self.iter() }
            }
            impl #g ::core::convert::From<#n> for ::core::ops::Range<#p> {
                #[inline] fn from(h: #n) -> Self { h.start()..h.end() }
            }
            impl #g ::core::convert::From<#n> for ::core::range::Range<#p> {
                #[inline] fn from(h: #n) -> Self { ::core::convert::Into::into(h.position_range()) }
            }
            impl #g ::core::convert::TryFrom<::core::range::Range<#p>> for #n {
                type Error = #l::Error;
                #[inline] fn try_from(bounds: ::core::range::Range<#p>) -> ::core::result::Result<Self, Self::Error> {
                    Self::try_new(::core::convert::Into::into(bounds))
                }
            }
            impl #g ::core::convert::TryFrom<::core::ops::Range<#p>> for #n {
                type Error = #l::Error;
                #[inline] fn try_from(bounds: ::core::ops::Range<#p>) -> ::core::result::Result<Self, Self::Error> {
                    Self::try_new(bounds)
                }
            }
        }
    }

    pub fn index(&self) -> Result<Tokens> {
        let Self {
            lib: l,
            generics: g,
            local: n,
            ..
        } = self;

        let e = self.args.group("index")?.link("index", "element")?;

        if !self.opaque
            && self.profile != Profile::Unsigned
            && !(matches!(self.kind, Kind::Span { .. }) && self.parameter.is_none())
        {
            return Err(Error::new_spanned(
                e,
                "index requires an unsigned scalar or UnsignedInt family",
            ));
        }

        let (output, resolve) = if matches!(self.kind, Kind::Span { .. }) {
            (quote!([#e]), quote!(#l::index::native_span))
        } else {
            (quote!(#e), quote!(#l::index::native_point))
        };

        let condition = if let Some(t) = &self.parameter {
            quote!(where #t: #l::UnsignedInt)
        } else {
            Tokens::new()
        };

        Ok(quote! {
            impl #g ::core::ops::Index<#n> for [#e] #condition {
                type Output = #output;
                #[inline] #[track_caller] fn index(&self, i: #n) -> &Self::Output {
                    &self[#resolve::<#e, _>(i)]
                }
            }
            impl #g ::core::ops::IndexMut<#n> for [#e] #condition {
                #[inline] #[track_caller] fn index_mut(&mut self, i: #n) -> &mut Self::Output {
                    let key = #resolve::<#e, _>(i);
                    &mut self[key]
                }
            }
        })
    }

    pub fn operators(&self) -> Result<Tokens> {
        let Self {
            generics: g,
            local: n,
            scalar: t,
            kind,
            profile,
            args,
            ..
        } = self;

        let choices: &[&str] = match kind {
            Kind::Rate { .. } if *profile == Profile::Float => &["none", "all"],
            Kind::Rate { .. } => &["none"],
            _ => &["none", "add", "affine", "all"],
        };

        let mode = args.choice("ops", choices)?;

        if mode == "none" {
            return Ok(Tokens::new());
        }

        let q = match kind {
            Kind::Quantity { .. } => quote!(Self),
            Kind::Position { delta, .. } => quote!(#delta),
            Kind::Rate { amount, per } => {
                return Ok(quote! {
                    impl #g ::core::ops::Mul<#per> for #n {
                        type Output = #amount;
                        #[inline] fn mul(self, rhs: #per) -> Self::Output { self.apply(rhs) }
                    }
                });
            }
            Kind::Span { .. } => unreachable!(),
        };

        let mut out = Tokens::new();
        let quantity = matches!(kind, Kind::Quantity { .. });
        let signed = self.signed_bound();
        let iter = self.binder("I");

        let borrowed = if let Some(t) = &self.parameter {
            let bound = &self.bound;
            quote!(<'a, #t: #bound>)
        } else {
            quote!(<'a>)
        };

        macro_rules! binary {
            ($op: ident, $method: ident, $assign: ident, $update: ident, $rhs: ident, $operator: tt, [$($value: tt)*], $where: ident) => {
                out.extend(quote! {
                    impl #g ::core::ops::$op<#$rhs> for #n #$where {
                        type Output = Self;
                        #[inline] #[track_caller] fn $method(self, rhs: #$rhs) -> Self {
                            Self::from_core(self.into_core() $operator $($value)*)
                        }
                    }
                    impl #g ::core::ops::$assign<#$rhs> for #n #$where {
                        #[inline] #[track_caller] fn $update(&mut self, rhs: #$rhs) {
                            *self = *self $operator rhs;
                        }
                    }
                })
            }
        }

        let common = Tokens::new();
        binary!(Add, add, AddAssign, add_assign, q, +, [rhs.into_core()], common);

        if quantity {
            out.extend(quote! {
                impl #g ::core::iter::Sum for #n {
                    #[inline] #[track_caller] fn sum<#iter: ::core::iter::Iterator<Item = Self>>(iter: #iter) -> Self {
                        let mut acc = Self::ZERO;
                        for x in iter { acc += x; }
                        acc
                    }
                }
                impl #borrowed ::core::iter::Sum<&'a Self> for #n {
                    #[inline] #[track_caller] fn sum<#iter: ::core::iter::Iterator<Item = &'a Self>>(iter: #iter) -> Self {
                        ::core::iter::Sum::sum(iter.copied())
                    }
                }
            });
        }

        if !self.opaque && mode != "add" && *profile != Profile::Unsigned {
            binary!(Sub, sub, SubAssign, sub_assign, q, -, [rhs.into_core()], signed);

            if quantity {
                out.extend(quote! {
                    impl #g ::core::ops::Neg for #n #signed {
                        type Output = Self;
                        #[inline] #[track_caller] fn neg(self) -> Self {
                            Self::from_core(-self.into_core())
                        }
                    }
                });
            } else {
                out.extend(quote! {
                    impl #g ::core::ops::Sub for #n #signed {
                        type Output = #q;
                        #[inline] #[track_caller] fn sub(self, rhs: Self) -> #q {
                            <#q>::from_core(self.into_core()-rhs.into_core())
                        }
                    }
                });
            }
        }

        if mode == "all" && quantity {
            binary!(Mul, mul, MulAssign, mul_assign, t, *, [rhs], common);
            binary!(Div, div, DivAssign, div_assign, t, /, [rhs], common);
            binary!(Rem, rem, RemAssign, rem_assign, q, %, [rhs.into_core()], common);

            out.extend(quote! {
                impl #g ::core::ops::Div for #n {
                    type Output = #t;
                    #[inline] #[track_caller] fn div(self, rhs: Self) -> #t {
                        self.into_core()/rhs.into_core()
                    }
                }
            });

            if self.opaque {
                out.extend(quote! {
                    impl ::core::ops::Mul<#n> for #t {
                        type Output = #n;
                        #[inline] #[track_caller] fn mul(self, rhs: #n) -> #n { rhs*self }
                    }
                });

                return Ok(out);
            }

            for member in self.set.members() {
                let ty = Ident::new(member, proc_macro2::Span::call_site());
                let scalar = quote!(::core::primitive::#ty);
                let name = &self.name;

                let value = if self.parameter.is_some() {
                    quote!(#name<#scalar>)
                } else {
                    quote!(#name)
                };

                out.extend(quote! {
                    impl ::core::ops::Mul<#value> for #scalar {
                        type Output = #value;
                        #[inline] #[track_caller] fn mul(self, rhs: #value) -> #value { rhs*self }
                    }
                });
            }
        }

        Ok(out)
    }
}
