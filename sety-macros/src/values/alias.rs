//! Fixed field paths are resolved by rustc. The Value projection determines
//! the sole scalar of each conditional impl. No hidden type argument is added
//! to the owner's type, and the owner can keep a target-specific alias.
use super::*;

pub fn expand(v: &Value<'_>) -> Result<Tokens> {
    let Value {
        lib: l,
        name: n,
        scalar: t,
        kind,
        args,
        core: c,
        ..
    } = v;

    let s = v.binder("S");
    let binding = v.binder("Links");
    let a = v.binder("A");
    let b = v.binder("B");
    let profile = quote!(<#t as #l::__support::Profile>);
    let limits = quote! { const MIN: Self = Self::MIN; const MAX: Self = Self::MAX; };
    let one = quote! { const ZERO: Self = Self::ZERO; const ONE: Self = Self::ONE; };

    let (base, refinement, link, other, unit) = match kind {
        Kind::Quantity { unit: u } => {
            let extent = args.get("extent");
            let signed = args.get("signed_delta");
            let mut check = Tokens::new();

            let e = if extent.is_some() {
                let target = args.link("quantity", "extent")?;
                let witness = v.binder("signed");

                check.extend(quote! {
                    fn #witness<#s: #l::SignedInt, #a: #l::value::IntQuantity<Scalar = <#s as #l::Int>::Unsigned, SignedDelta = #n>>() {}
                    let _ = #witness::<#t, #target>;
                });

                quote!(#target)
            } else {
                quote!(#l::Quantity<#u, <#s as #l::Int>::Unsigned>)
            };

            let d = if signed.is_some() {
                let target = args.link("quantity", "signed_delta")?;
                let witness = v.binder("unsigned");

                check.extend(quote! {
                    fn #witness<#s: #l::UnsignedInt, #a: #l::value::IntQuantity<Scalar = <#s as #l::Int>::Signed, Extent = #n>>() {}
                    let _ = #witness::<#t, #target>;
                });

                quote!(#target)
            } else {
                quote!(#l::Quantity<#u, <#s as #l::Int>::Signed>)
            };

            let integer = quote!(#profile::Select<#t, #t, ::core::primitive::i32>);
            let unsigned = quote!(#profile::Select<#s, <#integer as #l::Int>::Unsigned, ::core::primitive::u32>);

            let signed =
                quote!(#profile::Select<<#integer as #l::Int>::Signed, #s, ::core::primitive::i32>);

            (
                quote! {
                    #check
                    impl #l::value::Affine for #n { type Unit = #u; type Delta = Self; }
                    impl #l::value::Quantity for #n { #one }
                },
                quote! {
                    impl<#s: #l::Int<Unsigned = #unsigned, Signed = #signed>> #l::value::IntQuantity for #n
                    where #n: #l::value::Value<Core = #l::Quantity<#u, #s>> {
                        #limits
                        type Extent = #profile::Select<#n, #e, #e>;
                        type SignedDelta = #profile::Select<#d, #n, #d>;
                    }
                },
                quote!(#n),
                quote!(()),
                quote!(#u),
            )
        }
        Kind::Position { frame: f, delta: q } => {
            let u = quote!(<#q as #l::value::Affine>::Unit);

            (
                quote! {
                    impl #l::value::Affine for #n { type Unit = #u; type Delta = <Self as #binding>::Partner; }
                    impl #l::value::Position for #n { type Frame = #f; const ORIGIN: Self = Self::ORIGIN; }
                },
                quote! {
                    impl<#s: #l::Int, #a: #l::value::IntQuantity<Scalar = #s, Unit = #u>>
                        #l::value::IntPosition for #n where #n: #binding<Raw = #s, Partner = #a> { #limits }
                },
                q.clone(),
                quote!(()),
                u,
            )
        }
        Kind::Rate { amount: q, per: p } => {
            let u = quote!(<#q as #l::value::Affine>::Unit);

            (
                quote! {
                    impl #l::value::Rate for #n {
                        type Amount = <Self as #binding>::Partner;
                        type Basis = <Self as #binding>::Basis;
                        #one
                    }
                },
                quote! {
                    impl<#s: #l::Int, #a: #l::value::IntQuantity<Scalar = #s, Unit = #u>,
                        #b: #l::value::IntQuantity<Unit = <#p as #l::value::Affine>::Unit>>
                        #l::value::IntRate for #n where #n: #binding<Raw = #s, Partner = #a, Basis = #b> { #limits }
                },
                q.clone(),
                p.clone(),
                u,
            )
        }
        Kind::Span { .. } => unreachable!(),
    };

    // Keeping the partners behind projections lets the integer refinement
    // state its bounds without imposing a false concrete bound for floats.
    let core = |storage: Tokens| match kind {
        Kind::Quantity { .. } => quote!(#l::Quantity<#unit, #storage>),
        Kind::Position { frame, .. } => quote!(#l::Position<#frame, #unit, #storage>),
        Kind::Rate { .. } => quote!(#l::Rate<#unit, <#other as #l::value::Affine>::Unit, #storage>),
        _ => unreachable!(),
    };

    let repr = core(quote!(<#n as #binding>::Raw));
    let projected = core(quote!(#s));
    let gate = quote!(where #n: #l::value::Value<Core = #projected>);
    let numeric_gate = quote!(where #n: #binding<Check = #s>);

    let mut out = quote! {
        #[doc(hidden)] pub trait #binding { type Check: #l::Scalar; type Raw: #l::Scalar; type Partner; type Basis; }
        impl #binding for #n { type Check = #t; type Raw = #t; type Partner = #link; type Basis = #other; }
        #l::__sety_impl!{ #l::value::Value for #n {
            type Core = #repr;
            #[inline] fn into_core(self) -> Self::Core { self.into_core() }
            #[inline] fn from_core(x: Self::Core) -> Self { Self::from_core(x) }
        }}
        #base
        #refinement
        impl #n {
            /// Constructs a value from its scalar.
            #[inline] pub const fn new(x: #t) -> Self { Self(x) }
            /// Extracts the scalar.
            #[inline] #[must_use] pub const fn raw(self) -> #t { self.0 }
            /// Returns the corresponding core value.
            #[inline(always)] pub const fn into_core(self) -> <Self as #l::value::Value>::Core {
                <#c>::new(self.0)
            }
            /// Attaches this role to a core value.
            #[inline(always)] pub const fn from_core(x: <Self as #l::value::Value>::Core) -> Self {
                Self(x.raw())
            }
            /// Returns the smaller value.
            #[inline] pub const fn min(self, rhs: Self) -> Self {
                Self::from_core(self.into_core().min(rhs.into_core()))
            }
            /// Returns the larger value.
            #[inline] pub const fn max(self, rhs: Self) -> Self {
                Self::from_core(self.into_core().max(rhs.into_core()))
            }
        }
        impl<#s: #l::Int> #n #gate {
            /// Smallest representable value.
            pub const MIN: Self = Self::from_core(<#projected>::MIN);
            /// Largest representable value.
            pub const MAX: Self = Self::from_core(<#projected>::MAX);
            /// Compare two integers in a constant expression.
            #[inline] #[must_use] pub const fn const_cmp(self, x: Self) -> ::core::cmp::Ordering {
                self.into_core().const_cmp(x.into_core())
            }
            /// Clamp to ordered bounds.
            #[inline] #[must_use] pub const fn checked_clamp(self, a: Self, b: Self) -> ::core::option::Option<Self> {
                match self.into_core().checked_clamp(a.into_core(), b.into_core()) {
                    ::core::option::Option::Some(x) => ::core::option::Option::Some(Self::from_core(x)),
                    ::core::option::Option::None => ::core::option::Option::None
                }
            }
        }
        impl<#s: #l::Float> #n #gate {
            /// Tests for NaN.
            #[inline] #[must_use] pub const fn is_nan(self) -> ::core::primitive::bool {
                self.into_core().is_nan()
            }
            /// Tests for a finite scalar.
            #[inline] #[must_use] pub const fn is_finite(self) -> ::core::primitive::bool {
                self.into_core().is_finite()
            }
            /// Compare by the total floating-point order.
            #[inline] #[must_use] pub const fn total_cmp(self, x: Self) -> ::core::cmp::Ordering {
                self.into_core().total_cmp(x.into_core())
            }
        }
    };

    if matches!(kind, Kind::Position { .. }) {
        out.extend(quote! { impl #n {
            /// Origin of the frame.
            pub const ORIGIN: Self = Self(<#t as #l::Scalar>::ZERO);
            /// Tests for the origin.
            #[inline] #[must_use] pub const fn is_origin(self) -> ::core::primitive::bool {
                self.into_core().is_origin()
            }
            /// Attaches an offset to this frame.
            #[inline] pub const fn from_offset(d: #link) -> Self {
                Self::from_core(<#c>::from_offset(d.into_core()))
            }
            /// Returns the offset from the origin.
            #[inline] pub const fn offset(self) -> #link {
                <#link>::from_core(self.into_core().offset())
            }
        }});
    } else {
        out.extend(quote! {
            impl #n {
                /// Zero in this role.
                pub const ZERO: Self = Self(<#t as #l::Scalar>::ZERO);
                /// One in this role.
                pub const ONE: Self = Self(<#t as #l::Scalar>::ONE);
                /// Tests for a zero scalar.
                #[inline] #[must_use] pub const fn is_zero(self) -> ::core::primitive::bool {
                    self.into_core().is_zero()
                }
            }
            impl<#s: #l::SignedInt> #n #gate {
                /// Tests the sign.
                #[inline] #[must_use] pub const fn is_negative(self) -> ::core::primitive::bool {
                    self.into_core().is_negative()
                }
                /// Negates a signed value, checking for overflow.
                #[inline] #[must_use] pub const fn checked_neg(self) -> ::core::option::Option<Self> {
                    match self.into_core().checked_neg() {
                        ::core::option::Option::Some(x) => ::core::option::Option::Some(Self::from_core(x)),
                        ::core::option::Option::None => ::core::option::Option::None
                    }
                }
                /// Takes the absolute value, checking for overflow.
                #[inline] #[must_use] pub const fn checked_abs(self) -> ::core::option::Option<Self> {
                    match self.into_core().checked_abs() {
                        ::core::option::Option::Some(x) => ::core::option::Option::Some(Self::from_core(x)),
                        ::core::option::Option::None => ::core::option::Option::None
                    }
                }
            }
            impl<#s: #l::Float> #n #gate {
                /// Takes the absolute value.
                #[inline] pub const fn abs(self) -> Self { Self::from_core(self.into_core().abs()) }
            }
        });
    }

    if args.choice("traits", &["auto", "explicit"])? == "auto" {
        let h = v.binder("H");

        out.extend(quote! {
            impl ::core::cmp::PartialOrd for #n {
                #[inline] fn partial_cmp(&self, rhs: &Self) -> ::core::option::Option<::core::cmp::Ordering> {
                    ::core::cmp::PartialOrd::partial_cmp(&self.0, &rhs.0)
                }
            }
            impl<#s: #l::Int> ::core::cmp::Eq for #n #gate {}
            impl<#s: #l::Int> ::core::cmp::Ord for #n #gate {
                fn cmp(&self, rhs: &Self) -> ::core::cmp::Ordering { self.const_cmp(*rhs) }
            }
            impl<#s: #l::Int> ::core::hash::Hash for #n #gate {
                fn hash<#h: ::core::hash::Hasher>(&self, state: &mut #h) {
                    ::core::hash::Hash::hash(&self.into_core().raw(), state)
                }
            }
        });
    }

    let format = args.group("format")?;

    for (name, capability) in [
        ("Display", "Scalar"),
        ("Binary", "Int"),
        ("Octal", "Int"),
        ("LowerHex", "Int"),
        ("UpperHex", "Int"),
        ("UpperExp", "Float"),
        ("LowerExp", "Float"),
    ] {
        let mode = if name == "Display" {
            format.choice("display", &["core", "manual", "raw"])?
        } else {
            format.choice("numeric", &["raw", "core", "manual"])?
        };

        let input = match mode {
            "raw" => quote!(self.into_core().raw()),
            "core" => quote!(self.into_core()),
            _ => continue,
        };

        let tr = format_ident!("{}", name);
        let cap = format_ident!("{}", capability);

        out.extend(quote! {
            impl<#s: #l::#cap> ::core::fmt::#tr for #n #gate {
                #[inline] fn fmt(&self, f: &mut ::core::fmt::Formatter<'_>) -> ::core::fmt::Result {
                    ::core::fmt::#tr::fmt(&#input, f)
                }
            }
        });
    }

    if args.get("index").is_some() {
        out.extend(v.index()?);
    }

    // Pick a well-formed partner for the inapplicable profile. The gate
    // makes those impls uncallable. On the selected branch every projection
    // is the actual role and every primitive cast is an identity.
    let i = quote!(#profile::Select<#t, #t, ::core::primitive::i32>);

    let f = quote!(#profile::Select<::core::primitive::f32, ::core::primitive::f32, #t>);
    let ci = core(i.clone());
    let cf = core(f.clone());
    let q = quote!(#profile::Select<#link, #link, #l::Quantity<#unit, ::core::primitive::i32>>);
    let fq = quote!(#profile::Select<#l::Quantity<#unit, #f>, #l::Quantity<#unit, #f>, #link>);
    let raw = quote!(<#ci>::new(self.0 as #i));
    let real = quote!(<#cf>::new(self.0 as #f));
    let mut ints = Tokens::new();
    let mut floats = Tokens::new();

    macro_rules! checked {
        ($($op: ident($($param: ident: $ty: expr), *) => $body: expr;)*) => { $({
            let op = stringify!($op);
            let doc = format!("Equivalent to the core `{op}` operation.");
            let method = format_ident!("{}", op);
            let body = $body;
            $(let $param = ($ty, format_ident!("{}", stringify!($param)));)*
            $(let $param = { let (ty, arg) = $param;quote!(#arg: #ty) };)*
            ints.extend(quote! {
                #[doc = #doc] #[inline] #[must_use] pub const fn #method(self, $(#$param), *) -> ::core::option::Option<Self> {
                    match #body {
                        ::core::option::Option::Some(x) => ::core::option::Option::Some(Self(x.raw() as #t)),
                        ::core::option::Option::None => ::core::option::Option::None
                    }
                }
            });
        })*};
    }

    if let Kind::Rate { per: p, amount } = kind {
        let den = quote!(<#p as #l::value::Affine>::Unit);
        let basis = quote!(#profile::Select<#p, #p, #l::Quantity<#den, #i>>);
        let fb = quote!(#profile::Select<#l::Quantity<#den, #f>, #l::Quantity<#den, #f>, #p>);

        out.extend(quote! {
            impl #n {
                /// Returns the amount per basis unit.
                #[inline] pub const fn amount_per_one(self) -> #amount {
                    <#amount>::from_core(self.into_core().amount_per_one())
                }
                /// Constructs the rate from an amount per basis unit.
                #[inline] pub const fn from_amount_per_one(x: #amount) -> Self {
                    Self::from_core(<#c>::from_amount_per_one(x.into_core()))
                }
            }
            #l::__sety_impl!{ <#s: #l::Int> #l::ops::CheckedMul<#basis> for #n #numeric_gate {
                type Output = #q;
                #[inline] fn checked_mul(self, n: #basis) -> ::core::option::Option<#q> {
                    self.checked_apply(n)
                }
            }}
        });

        ints.extend(quote! {
            /// Applies this rate, checking the output width.
            #[inline] #[must_use] pub const fn checked_apply(self, n: #basis) -> ::core::option::Option<#q> {
                match #raw.checked_apply(n.into_core()) {
                    ::core::option::Option::Some(x) => ::core::option::Option::Some(<#q>::from_core(x)),
                    ::core::option::Option::None => ::core::option::Option::None
                }
            }
            /// Applies this rate, clamping to the amount range.
            #[inline] pub const fn saturating_apply(self, n: #basis) -> #q {
                <#q>::from_core(#raw.saturating_apply(n.into_core()))
            }
            /// Returns a rounded count if representable.
            #[inline] #[must_use] pub const fn checked_inverse(self, x: #q, mode: #l::Rounding) -> ::core::option::Option<#basis> {
                match #raw.checked_inverse(x.into_core(), mode) {
                    ::core::option::Option::Some(n) => ::core::option::Option::Some(<#basis>::from_core(n)),
                    ::core::option::Option::None => ::core::option::Option::None
                }
            }
            /// Returns a count and the remaining amount.
            #[inline] #[must_use] pub const fn checked_inverse_split(self, x: #q) -> ::core::option::Option<(#basis, #q)> {
                match #raw.checked_inverse_split(x.into_core()) {
                    ::core::option::Option::Some((n, r)) => ::core::option::Option::Some((<#basis>::from_core(n), <#q>::from_core(r))),
                    ::core::option::Option::None => ::core::option::Option::None
                }
            }
        });

        floats.extend(quote! {
            /// Divides the amount by the count.
            #[inline] pub const fn from_pair(a: #fq, b: #fb) -> Self {
                Self(<#cf>::from_pair(a.into_core(), b.into_core()).raw() as #t)
            }
            /// Applies this rate.
            #[inline] pub const fn apply(self, b: #fb) -> #fq {
                <#fq>::from_core(#real.apply(b.into_core()))
            }
            /// Divides an amount by this rate.
            #[inline] pub const fn inverse(self, a: #fq) -> #fb {
                <#fb>::from_core(#real.inverse(a.into_core()))
            }
        });

        if args.choice("ops", &["none", "all"])? == "all" {
            out.extend(quote! {
                impl ::core::ops::Mul<#p> for #n {
                    type Output = #amount;
                    #[inline] fn mul(self, n: #p) -> #amount { self.apply(n) }
                }
            });
        }
    } else {
        let e = if matches!(kind, Kind::Quantity { .. }) {
            let unsigned = quote!(#l::Quantity<#unit, <#i as #l::Int>::Unsigned>);

            let extent = if args.get("extent").is_some() {
                args.link("quantity", "extent")?.into_token_stream()
            } else {
                unsigned.clone()
            };

            quote!(#profile::Select<#n, #extent, #unsigned>)
        } else {
            quote!(<#q as #l::value::IntQuantity>::Extent)
        };

        let d = quote!(<#q as #l::value::IntQuantity>::SignedDelta);
        let dist = quote!(#profile::Select<#e, #e, #link>);
        let dest = v.binder("V");

        let coarse = match kind {
            Kind::Quantity { .. } => quote!(#l::Quantity<#dest, #s>),
            Kind::Position { frame, .. } => quote!(#l::Position<#frame, #dest, #s>),
            _ => unreachable!(),
        };

        out.extend(quote! {
            impl #n {
                /// Returns the absolute distance.
                #[inline] pub const fn abs_diff(self, other: Self) -> #dist {
                    <#dist>::from_core(self.into_core().abs_diff(other.into_core()))
                }
            }
            impl<#s: #l::Int> #n #gate {
                /// Checks conversion to a host index.
                #[inline] pub const fn try_to_usize(self) -> ::core::result::Result<::core::primitive::usize, #l::Error> {
                    self.into_core().try_to_usize()
                }
                /// Checks conversion from a host index.
                #[inline] pub const fn try_from_usize(x: ::core::primitive::usize) -> ::core::result::Result<Self, #l::Error> {
                    match <#projected>::try_from_usize(x) {
                        ::core::result::Result::Ok(v) => ::core::result::Result::Ok(Self::from_core(v)),
                        ::core::result::Result::Err(e) => ::core::result::Result::Err(e)
                    }
                }
                /// Converts to a host index without loss.
                #[inline] #[must_use] pub const fn to_usize(self) -> ::core::primitive::usize where #s: #l::WidensTo<::core::primitive::usize> {
                    self.into_core().to_usize()
                }
                /// Converts from a host index without loss.
                #[inline] pub const fn from_usize(x: ::core::primitive::usize) -> Self where ::core::primitive::usize: #l::WidensTo<#s> {
                    Self::from_core(<#projected>::from_usize(x))
                }
                /// Splits an unsigned coordinate into whole ticks and a remainder.
                #[inline] #[must_use] pub const fn split<#dest: #l::unit::IntegralMultipleOf<#unit>>(self) -> (#coarse, #link)
                where #s: #l::UnsignedInt {
                    let (whole, r) = self.into_core().split::<#dest>();
                    (whole, <#link>::from_core(#l::__support::same_quantity(r)))
                }
                /// Splits at the previous whole tick, checking the quotient.
                #[inline] #[must_use] pub const fn checked_split<#dest: #l::unit::IntegralMultipleOf<#unit>>(self) -> ::core::option::Option<(#coarse, #e)>
                where #s: #l::SignedInt {
                    match self.into_core().checked_split::<#dest>() {
                        ::core::option::Option::Some((whole, r)) => ::core::option::Option::Some((whole, <#e>::from_core(#l::__support::same_quantity(r)))),
                        ::core::option::Option::None => ::core::option::Option::None
                    }
                }
            }
        });

        for (suffix, role) in [("", &q), ("_unsigned", &e), ("_signed", &d)] {
            for op in ["add", "sub"] {
                let checked = format_ident!("checked_{op}{suffix}");
                let sat = format_ident!("saturating_{op}{suffix}");
                let doc = format!("Equivalent to the core `{checked}` operation.");
                let satdoc = format!("Equivalent to the core `{sat}` operation.");

                ints.extend(quote! {
                    #[doc = #doc] #[inline] #[must_use] pub const fn #checked(self, x: #role) -> ::core::option::Option<Self> {
                        match #raw.#checked(x.into_core()) {
                            ::core::option::Option::Some(x) => ::core::option::Option::Some(Self(x.raw() as #t)),
                            ::core::option::Option::None => ::core::option::Option::None
                        }
                    }
                    #[doc = #satdoc] #[inline] pub const fn #sat(self, x: #role) -> Self {
                        Self(#raw.#sat(x.into_core()).raw() as #t)
                    }
                });
            }
        }

        out.extend(quote! {
            #l::__sety_impl!{ <#s: #l::Int> #l::ops::CheckedAdd<#q> for #n #numeric_gate {
                type Output = Self;
                #[inline] fn checked_add(self, x: #q) -> ::core::option::Option<Self> {
                    self.checked_add(x)
                }
            }}
            #l::__sety_impl!{ <#s: #l::Int> #l::ops::CheckedSub<#q> for #n #numeric_gate {
                type Output = Self;
                #[inline] fn checked_sub(self, x: #q) -> ::core::option::Option<Self> {
                    self.checked_sub(x)
                }
            }}
        });

        checked!(checked_align(step: &q, mode: quote!(#l::Rounding)) => quote!(#raw.checked_align(step.into_core(), mode)););

        ints.extend(quote! {
            /// Returns a rounded midpoint.
            #[inline] pub const fn midpoint(self, x: Self, mode: #l::Rounding) -> Self {
                Self(#raw.midpoint(<#ci>::new(x.0 as #i), mode).raw() as #t)
            }
        });

        floats.extend(quote! {
            /// Returns the sum with this displacement.
            #[inline] pub const fn add(self, x: #fq) -> Self {
                Self(#real.add(x.into_core()).raw() as #t)
            }
            /// Subtracts a displacement.
            #[inline] pub const fn sub(self, x: #fq) -> Self {
                Self(#real.sub(x.into_core()).raw() as #t)
            }
            /// Returns the floating midpoint.
            #[inline] pub const fn float_midpoint(self, x: Self) -> Self {
                Self(#real.float_midpoint(<#cf>::new(x.0 as #f)).raw() as #t)
            }
        });

        if matches!(kind, Kind::Quantity { .. }) {
            let den = v.binder("D");
            let width = v.binder("T");

            out.extend(quote! {
                #l::__sety_impl!{ <#s: #l::Int> #l::ops::CheckedMul<#s> for #n #gate {
                    type Output = Self;
                    #[inline] fn checked_mul(self, x: #s) -> ::core::option::Option<Self> {
                        self.checked_mul(x)
                    }
                }}
                impl<#s: #l::Int> #n #gate {
                    /// Computes an unsigned magnitude.
                    #[inline] pub const fn unsigned_abs(self) -> #e where #s: #l::SignedInt {
                        <#e>::from_core(#l::__support::same_quantity(self.into_core().unsigned_abs()))
                    }
                    /// Checks scalar multiplication.
                    #[inline] #[must_use] pub const fn checked_mul(self, x: #s) -> ::core::option::Option<Self> {
                        match self.into_core().checked_mul(x) {
                            ::core::option::Option::Some(x) => ::core::option::Option::Some(Self::from_core(x)),
                            ::core::option::Option::None => ::core::option::Option::None
                        }
                    }
                    /// Multiplies with saturation.
                    #[inline] pub const fn saturating_mul(self, x: #s) -> Self {
                        Self::from_core(self.into_core().saturating_mul(x))
                    }
                    /// Counts whole steps.
                    #[inline] #[must_use] pub const fn checked_count(self, x: Self, mode: #l::Rounding) -> ::core::option::Option<#s> {
                        self.into_core().checked_count(x.into_core(), mode)
                    }
                    /// Sums in order, stopping on overflow.
                    #[inline] #[must_use] pub fn checked_sum(iter: impl ::core::iter::IntoIterator<Item = Self>) -> ::core::option::Option<Self> {
                        let mut x = Self::ZERO;
                        for y in iter { x = Self::from_core(x.into_core().checked_add(y.into_core())?); }
                        ::core::option::Option::Some(x)
                    }
                    /// Scales by an exact ratio of two quantities.
                    #[inline] #[must_use] pub const fn checked_proportion<#den: #l::Unit, #width: #l::Int>(self, r: #l::Terms<#l::Quantity<#den, #width>>, mode: #l::Rounding) -> ::core::option::Option<Self> {
                        match self.into_core().checked_proportion(r, mode) {
                            ::core::option::Option::Some(x) => ::core::option::Option::Some(Self::from_core(x)),
                            ::core::option::Option::None => ::core::option::Option::None
                        }
                    }
                    /// Checks whether the step divides this value.
                    #[inline] #[must_use] pub const fn is_multiple_of(self, x: Self) -> ::core::primitive::bool {
                        self.into_core().is_multiple_of(x.into_core())
                    }
                }
                impl<#s: #l::Float> #n #gate {
                    /// Negates this value.
                    #[inline] pub const fn neg(self) -> Self {
                        Self::from_core(self.into_core().neg())
                    }
                    /// Scales by multiplication.
                    #[inline] pub const fn mul(self, x: #s) -> Self {
                        Self::from_core(self.into_core().mul(x))
                    }
                    /// Scales by division.
                    #[inline] pub const fn div(self, x: #s) -> Self {
                        Self::from_core(self.into_core().div(x))
                    }
                    /// Computes the quotient.
                    #[inline] #[must_use] pub const fn count(self, x: Self) -> #s {
                        self.into_core().count(x.into_core())
                    }
                    /// Computes the remainder.
                    #[inline] pub const fn rem(self, x: Self) -> Self {
                        Self::from_core(self.into_core().rem(x.into_core()))
                    }
                }
            });

            ints.extend(quote! {
                /// Computes the signed difference if representable.
                #[inline] #[must_use] pub const fn checked_signed_diff(self, x: Self) -> ::core::option::Option<#d> {
                    match #raw.checked_signed_diff(<#ci>::new(x.0 as #i)) {
                        ::core::option::Option::Some(x) => ::core::option::Option::Some(<#d>::from_core(x)),
                        ::core::option::Option::None => ::core::option::Option::None
                    }
                }
            });

            checked!(
                checked_div(x: &i, mode: quote!(#l::Rounding)) => quote!(#raw.checked_div(x, mode));
                checked_scale(x: quote!(#l::Terms<#i>), mode: quote!(#l::Rounding)) => quote!(#raw.checked_scale(x, mode));
                checked_rem_floor(x: &q) => quote!(#raw.checked_rem_floor(x.into_core()));
                checked_rem_toward_zero(x: &q) => quote!(#raw.checked_rem_toward_zero(x.into_core()));
            );
        } else {
            for (method, role) in [
                ("checked_offset_from", &q),
                ("checked_signed_offset_from", &d),
                ("checked_distance_from", &e),
            ] {
                let doc = format!("Equivalent to the core `{method}` operation.");
                let op = format_ident!("{}", method);

                ints.extend(quote! {
                    #[doc = #doc] #[inline] #[must_use] pub const fn #op(self, x: Self) -> ::core::option::Option<#role> {
                        match #raw.#op(<#ci>::new(x.0 as #i)) {
                            ::core::option::Option::Some(x) => ::core::option::Option::Some(<#role>::from_core(x)),
                            ::core::option::Option::None => ::core::option::Option::None
                        }
                    }
                });
            }

            ints.extend(quote! {
                /// Returns the offset with saturation.
                #[inline] pub const fn saturating_offset_from(self, x: Self) -> #q {
                    <#q>::from_core(#raw.saturating_offset_from(<#ci>::new(x.0 as #i)))
                }
                /// Returns the distance with saturation.
                #[inline] pub const fn saturating_distance_from(self, x: Self) -> #e {
                    <#e>::from_core(#raw.saturating_distance_from(<#ci>::new(x.0 as #i)))
                }
                /// Checks alignment to a step.
                #[inline] #[must_use] pub const fn is_aligned(self, x: #q) -> ::core::primitive::bool {
                    #raw.is_aligned(x.into_core())
                }
                /// Returns half-open bounds when the endpoint fits.
                #[inline] #[must_use] pub const fn checked_range(self, x: #e) -> ::core::option::Option<::core::ops::Range<Self>> {
                    match self.checked_add_unsigned(x) {
                        ::core::option::Option::Some(end) => ::core::option::Option::Some(self..end),
                        ::core::option::Option::None => ::core::option::Option::None
                    }
                }
            });

            floats.extend(quote! {
                /// Returns the displacement from a position.
                #[inline] pub const fn offset_from(self, x: Self) -> #fq {
                    <#fq>::from_core(#real.offset_from(<#cf>::new(x.0 as #f)))
                }
            });
        }

        out.extend(v.operators()?);

        if matches!(
            args.choice("ops", &["none", "add", "affine", "all"])?,
            "affine" | "all"
        ) {
            out.extend(quote! {
                impl<#s: #l::SignedScalar> ::core::ops::Sub<#link> for #n #gate {
                    type Output = Self;
                    #[inline] #[track_caller] fn sub(self, rhs: #link) -> Self {
                        Self::from_core(self.into_core()-#l::__support::same_quantity(rhs.into_core()))
                    }
                }
                impl<#s: #l::SignedScalar> ::core::ops::SubAssign<#link> for #n #gate {
                    #[inline] #[track_caller] fn sub_assign(&mut self, rhs: #link) {
                        *self = *self-rhs;
                    }
                }
            });

            if matches!(kind, Kind::Quantity { .. }) {
                out.extend(quote! {
                    impl<#s: #l::SignedScalar> ::core::ops::Neg for #n #gate {
                        type Output = Self;
                        #[inline] #[track_caller] fn neg(self) -> Self {
                            Self::from_core(-self.into_core())
                        }
                    }
                });
            } else {
                out.extend(quote! {
                    impl<#s: #l::SignedScalar> ::core::ops::Sub for #n #gate {
                        type Output = #link;
                        #[inline] #[track_caller] fn sub(self, rhs: Self) -> #link {
                            <#link>::from_core(#l::__support::same_quantity(self.into_core()-rhs.into_core()))
                        }
                    }
                });
            }
        }
    }

    out.extend(quote! {
        impl<#s: #l::Int> #n #numeric_gate { #ints }
        impl<#s: #l::Float> #n #numeric_gate { #floats }
    });

    Ok(out)
}
