use super::*;

// Each signature selects how to reattach the declaring domain to the core
// result. Explicit matches keep the fallible adapters usable in const
// evaluation.
macro_rules! methods {
    ($out: ident, $($name: ident ($($args: tt)*) -> $ret: ident [$ty: ident] { $($body: tt)* })*) => { $({
        let doc = concat!("Equivalent to the core `", stringify!($name), "` operation with this domain's types.");
        let name = stringify!($name);
        let method = Ident::new(name, proc_macro2::Span::call_site());
        let body = quote!($($body)*);
        let args = quote!($($args)*);
        let signature = quote!(#[doc = #doc] #[inline] pub const fn #method(#args));
        $out.extend(methods!(@result signature body $ret $ty));
    })*};
    (@result $sig: ident $body: ident local $ty: ident) => { quote!(#$sig -> #$ty { <#$ty>::from_core(#$body) }) };
    (@result $sig: ident $body: ident raw $ty: ident) => { quote!(#[must_use] #$sig -> #$ty { #$body }) };
    (@result $sig: ident $body: ident checked $wrap: ident) => { quote!(
        #[must_use] #$sig -> ::core::option::Option<Self> { #$wrap(#$body) }
    ) };
    (@result $sig: ident $body: ident optional $ty: ident) => { quote!(
        #[must_use] #$sig -> ::core::option::Option<#$ty> {
            match #$body {
                ::core::option::Option::Some(value) => ::core::option::Option::Some(<#$ty>::from_core(value)),
                ::core::option::Option::None => ::core::option::Option::None,
            }
        }
    ) };
}

impl Value<'_> {
    pub fn methods(&self) -> Tokens {
        let Self {
            lib: l,
            generics: g,
            local: n,
            core: c,
            scalar: t,
            kind,
            profile,
            ..
        } = self;

        let this = quote!(Self);
        let wrap = &self.wrap;
        let boolean = quote!(::core::primitive::bool);
        let ordering = quote!(::core::cmp::Ordering);
        let mut out = Tokens::new();
        let mut common = Tokens::new();

        if let Kind::Span { point } = kind {
            self.span_methods(&mut out, point);
        } else {
            // Inline both domain bridges so a checked operation adds only
            // its own forwarding call in debug builds.
            out.extend(quote! {
                /// Constructs a value from its stored scalar.
                #[inline] pub const fn new(value: #t) -> Self { Self(value) }
                /// Returns the stored scalar.
                #[inline] #[must_use] pub const fn raw(self) -> #t { self.0 }
                /// Attaches this domain to a core value.
                #[inline(always)] pub const fn from_core(value: #c) -> Self { Self(value.raw()) }
                /// Returns the underlying core value.
                #[inline(always)] pub const fn into_core(self) -> #c { <#c>::new(self.0) }
            });

            methods!(out,
                min(self, rhs: Self) -> local[this] { Self::into_core(self).min(Self::into_core(rhs)) }
                max(self, rhs: Self) -> local[this] { Self::into_core(self).max(Self::into_core(rhs)) }
            );

            if matches!(kind, Kind::Position { .. }) {
                out.extend(quote! {/// The origin of this frame.
                pub const ORIGIN: Self = Self(<#t as #l::Scalar>::ZERO); });

                methods!(out, is_origin(self) -> raw[boolean] { Self::into_core(self).is_origin() });
            } else {
                out.extend(quote! {
                    /// Zero in this domain.
                    pub const ZERO: Self = Self(<#t as #l::Scalar>::ZERO);
                    /// One in this domain.
                    pub const ONE: Self = Self(<#t as #l::Scalar>::ONE);
                });

                methods!(out, is_zero(self) -> raw[boolean] { Self::into_core(self).is_zero() });
            }

            common = ::core::mem::take(&mut out);

            if *profile == Profile::Float {
                methods!(out,
                    is_nan(self) -> raw[boolean] { Self::into_core(self).is_nan() }
                    is_finite(self) -> raw[boolean] { Self::into_core(self).is_finite() }
                    total_cmp(self, rhs: Self) -> raw[ordering] { Self::into_core(self).total_cmp(Self::into_core(rhs)) }
                );
            } else {
                out.extend(quote! {
                    /// The smallest representable value.
                    pub const MIN: Self = Self(<#t as #l::Int>::MIN);
                    /// The largest representable value.
                    pub const MAX: Self = Self(<#t as #l::Int>::MAX);
                });

                methods!(out,
                    const_cmp(self, rhs: Self) -> raw[ordering] { Self::into_core(self).const_cmp(Self::into_core(rhs)) }
                    checked_clamp(self, lo: Self, hi: Self) -> checked[wrap] { Self::into_core(self).checked_clamp(lo.into_core(), hi.into_core()) }
                );
            }

            match kind {
                Kind::Rate { amount, per } => self.rate_methods(&mut out, amount, per),
                Kind::Quantity { .. } => self.affine_methods(&mut out, &this),
                Kind::Position { delta, .. } => self.affine_methods(&mut out, delta),
                Kind::Span { .. } => unreachable!(),
            }
        }

        if let Some(name) = self.parameter.as_ref().map(|_| &self.name)
            && *profile != Profile::Float
        {
            let dst = self.binder("D");
            let bound = &self.bound;

            let checked = if matches!(kind, Kind::Span { .. }) {
                quote! {
                    match Self::into_core(self).try_cast::<#dst>() {
                        ::core::result::Result::Ok(x) => ::core::result::Result::Ok(#name::<#dst>::from_core(x)),
                        ::core::result::Result::Err(e) => ::core::result::Result::Err(e),
                    }
                }
            } else {
                quote! {
                    match #l::__support::cast_scalar::<#t, #dst>(self.0) {
                        ::core::result::Result::Ok(x) => ::core::result::Result::Ok(#name(x)),
                        ::core::result::Result::Err(e) => ::core::result::Result::Err(e),
                    }
                }
            };

            out.extend(quote! {
                /// Widen the storage without changing the domain.
                #[inline]
                pub const fn cast<#dst: #bound>(self) -> #name<#dst>
                where #t: #l::WidensTo<#dst> {
                    #name::<#dst>::from_core(Self::into_core(self).cast::<#dst>())
                }

                /// Change the storage exactly, returning an error on overflow.
                #[inline]
                pub const fn try_cast<#dst: #bound>(self) -> ::core::result::Result<#name<#dst>, #l::Error> {
                    #checked
                }
            });
        }

        let base = &self.common;

        // All operations returning Option<Self> use one const adapter.
        // Keep it in the expansion's anonymous block, outside the public API.
        let adapter = (*profile != Profile::Float).then(|| quote! {
            #[inline(always)]
            const fn #wrap #g(value: ::core::option::Option<#c>) -> ::core::option::Option<#n> {
                match value {
                    ::core::option::Option::Some(x) => ::core::option::Option::Some(<#n>::from_core(x)),
                    ::core::option::Option::None => ::core::option::Option::None,
                }
            }
        });

        let mut result = quote!(#adapter impl #g #n { #out });

        if !common.is_empty() {
            result.extend(quote!(impl #base #n { #common }));
        }

        if let Kind::Span { point } = kind
            && self.parameter.is_none()
        {
            // A concrete span names only its position. Constrain the impl by
            // its core representation so callers never have to supply a scalar.
            let width = self.binder("S");

            result.extend(quote! {
                impl<#width: #l::WidensTo<::core::primitive::usize>> #n
                where
                    #point: #l::value::Value<Core = #l::Position<
                        <#point as #l::value::Position>::Frame,
                        <#point as #l::value::Affine>::Unit,
                        #width,
                    >>,
                {
                    /// Returns a lossless range of host indices.
                    #[inline]
                    #[must_use]
                    pub const fn to_usize_range(self) -> ::core::ops::Range<::core::primitive::usize> {
                        let core: #l::CoreSpan<_, _, #width>  = self.0.into_core();
                        core.to_usize_range()
                    }
                }
            });
        }

        if matches!(profile, Profile::Signed | Profile::Int)
            && matches!(kind, Kind::Rate { .. } | Kind::Quantity { .. })
        {
            let mut signed = Tokens::new();
            let condition = self.signed_bound();

            methods!(signed,
                checked_neg(self) -> checked[wrap] { Self::into_core(self).checked_neg() }
                checked_abs(self) -> checked[wrap] { Self::into_core(self).checked_abs() }
                is_negative(self) -> raw[boolean] { Self::into_core(self).is_negative() }
            );

            if matches!(kind, Kind::Quantity { .. }) {
                let e = quote!(<Self as #l::value::IntQuantity>::Extent);
                methods!(signed, unsigned_abs(self) -> local[e] { Self::into_core(self).unsigned_abs() });
            }

            result.extend(quote!(impl #g #n #condition { #signed }));
        }

        result
    }

    pub fn signed_bound(&self) -> Tokens {
        let Self {
            lib: l, scalar: t, ..
        } = self;

        if self.parameter.is_some() && self.profile != Profile::Float {
            quote!(where #t: #l::SignedInt)
        } else {
            Tokens::new()
        }
    }

    fn affine_methods(&self, output: &mut Tokens, q: &Tokens) {
        let Self {
            lib: l,
            scalar: t,
            kind,
            profile,
            core: c,
            ..
        } = self;

        let mut out = Tokens::new();
        let this = quote!(Self);
        let wrap = &self.wrap;
        let boolean = quote!(::core::primitive::bool);
        let position = matches!(kind, Kind::Position { .. });

        if position {
            out.extend(quote! {
                /// Constructs a position relative to its origin.
                #[inline] pub const fn from_offset(d: #q) -> Self {
                    Self::from_core(<#c>::from_offset(d.into_core()))
                }
            });

            methods!(out, offset(self) -> local[q] { Self::into_core(self).offset() });
        }

        if *profile == Profile::Float {
            methods!(out,
                add(self, d: #q) -> local[this] { Self::into_core(self).add(d.into_core()) }
                sub(self, d: #q) -> local[this] { Self::into_core(self).sub(d.into_core()) }
                abs_diff(self, other: Self) -> local[q] { Self::into_core(self).abs_diff(other.into_core()) }
                float_midpoint(self, other: Self) -> local[this] { Self::into_core(self).float_midpoint(other.into_core()) }
            );

            if position {
                methods!(out, offset_from(self, origin: Self) -> local[q] { Self::into_core(self).offset_from(origin.into_core()) });
            } else {
                methods!(out,
                    abs(self) -> local[this] { Self::into_core(self).abs() }
                    neg(self) -> local[this] { Self::into_core(self).neg() }
                    mul(self, factor: #t) -> local[this] { Self::into_core(self).mul(factor) }
                    div(self, divisor: #t) -> local[this] { Self::into_core(self).div(divisor) }
                    count(self, step: Self) -> raw[t] { Self::into_core(self).count(step.into_core()) }
                    rem(self, step: Self) -> local[this] { Self::into_core(self).rem(step.into_core()) }
                );
            }
        } else {
            let e = quote!(<#q as #l::value::IntQuantity>::Extent);
            let d = quote!(<#q as #l::value::IntQuantity>::SignedDelta);
            self.translation(&mut out, q, &e, &d);

            methods!(out,
                saturating_add(self, d: #q) -> local[this] { Self::into_core(self).saturating_add(d.into_core()) }
                saturating_sub(self, d: #q) -> local[this] { Self::into_core(self).saturating_sub(d.into_core()) }
                saturating_add_signed(self, d: #d) -> local[this] { Self::into_core(self).saturating_add_signed(d.into_core()) }
                saturating_sub_signed(self, d: #d) -> local[this] { Self::into_core(self).saturating_sub_signed(d.into_core()) }
                saturating_add_unsigned(self, d: #e) -> local[this] { Self::into_core(self).saturating_add_unsigned(d.into_core()) }
                saturating_sub_unsigned(self, d: #e) -> local[this] { Self::into_core(self).saturating_sub_unsigned(d.into_core()) }
                abs_diff(self, rhs: Self) -> local[e] { Self::into_core(self).abs_diff(Self::into_core(rhs)) }
                midpoint(self, rhs: Self, mode: #l::Rounding) -> local[this] { Self::into_core(self).midpoint(Self::into_core(rhs), mode) }
                checked_align(self, step: #q, mode: #l::Rounding) -> checked[wrap] { Self::into_core(self).checked_align(step.into_core(), mode) }
            );

            self.host_methods(&mut out);
            self.split_methods(&mut out, q, &e);

            if position {
                out.extend(quote! {
                    /// Constructs half-open bounds, checking the endpoint.
                    #[inline] #[must_use]
                    pub const fn checked_range(self, length: #e) -> ::core::option::Option<::core::ops::Range<Self>> {
                        match self.checked_add_unsigned(length) {
                            ::core::option::Option::Some(end) => ::core::option::Option::Some(self..end),
                            ::core::option::Option::None => ::core::option::Option::None,
                        }
                    }
                });

                methods!(out,
                    checked_offset_from(self, origin: Self) -> optional[q] { Self::into_core(self).checked_offset_from(origin.into_core()) }
                    saturating_offset_from(self, origin: Self) -> local[q] { Self::into_core(self).saturating_offset_from(origin.into_core()) }
                    checked_signed_offset_from(self, origin: Self) -> optional[d] { Self::into_core(self).checked_signed_offset_from(origin.into_core()) }
                    checked_distance_from(self, start: Self) -> optional[e] { Self::into_core(self).checked_distance_from(start.into_core()) }
                    saturating_distance_from(self, start: Self) -> local[e] { Self::into_core(self).saturating_distance_from(start.into_core()) }
                    is_aligned(self, step: #q) -> raw[boolean] { Self::into_core(self).is_aligned(step.into_core()) }
                );
            } else {
                methods!(out,
                    checked_signed_diff(self, rhs: Self) -> optional[d] { Self::into_core(self).checked_signed_diff(Self::into_core(rhs)) }
                    checked_mul(self, k: #t) -> checked[wrap] { Self::into_core(self).checked_mul(k) }
                    saturating_mul(self, k: #t) -> local[this] { Self::into_core(self).saturating_mul(k) }
                    checked_div(self, k: #t, mode: #l::Rounding) -> checked[wrap] { Self::into_core(self).checked_div(k, mode) }
                    checked_rem_floor(self, d: Self) -> checked[wrap] { Self::into_core(self).checked_rem_floor(d.into_core()) }
                    checked_rem_toward_zero(self, d: Self) -> checked[wrap] { Self::into_core(self).checked_rem_toward_zero(d.into_core()) }
                    checked_scale(self, factor: #l::Terms<#t>, mode: #l::Rounding) -> checked[wrap] { Self::into_core(self).checked_scale(factor, mode) }
                    is_multiple_of(self, step: Self) -> raw[boolean] { Self::into_core(self).is_multiple_of(step.into_core()) }
                );

                let unit = self.binder("D");
                let scalar = self.binder("S");

                out.extend(quote! {
                    /// Counts whole steps with the selected rounding policy.
                    #[inline] #[must_use] pub const fn checked_count(self, d: Self, mode: #l::Rounding) -> ::core::option::Option<#t> {
                        Self::into_core(self).checked_count(d.into_core(), mode)
                    }
                    /// Scales by a ratio of quantities on one grid.
                    #[inline] #[must_use] pub const fn checked_proportion<#unit: #l::Unit, #scalar: #l::Int>(
                        self, fraction: #l::Terms<#l::Quantity<#unit, #scalar>>, mode: #l::Rounding
                    ) -> ::core::option::Option<Self> {
                        match Self::into_core(self).checked_proportion(fraction, mode) {
                            ::core::option::Option::Some(x) => ::core::option::Option::Some(Self::from_core(x)),
                            ::core::option::Option::None => ::core::option::Option::None,
                        }
                    }
                    /// Adds values in order, stopping at the first overflow.
                    #[inline] #[must_use] pub fn checked_sum(iter: impl ::core::iter::IntoIterator<Item = Self>) -> ::core::option::Option<Self> {
                        ::core::iter::Iterator::try_fold(&mut ::core::iter::IntoIterator::into_iter(iter), Self::ZERO, Self::checked_add)
                    }
                });
            }
        }

        output.extend(out);
    }

    fn translation(&self, output: &mut Tokens, q: &Tokens, e: &Tokens, d: &Tokens) {
        let wrap = &self.wrap;
        let mut out = Tokens::new();

        methods!(out,
            checked_add(self, d: #q) -> checked[wrap] { Self::into_core(self).checked_add(d.into_core()) }
            checked_sub(self, d: #q) -> checked[wrap] { Self::into_core(self).checked_sub(d.into_core()) }
            checked_add_signed(self, d: #d) -> checked[wrap] { Self::into_core(self).checked_add_signed(d.into_core()) }
            checked_sub_signed(self, d: #d) -> checked[wrap] { Self::into_core(self).checked_sub_signed(d.into_core()) }
            checked_add_unsigned(self, d: #e) -> checked[wrap] { Self::into_core(self).checked_add_unsigned(d.into_core()) }
            checked_sub_unsigned(self, d: #e) -> checked[wrap] { Self::into_core(self).checked_sub_unsigned(d.into_core()) }
        );

        output.extend(out);
    }

    fn host_methods(&self, out: &mut Tokens) {
        let Self {
            lib: l,
            scalar: t,
            core: c,
            set,
            ..
        } = self;

        let host = quote!(::core::primitive::usize);

        out.extend(quote! {
            /// Converts to a host index, checking representability.
            #[inline] pub const fn try_to_usize(self) -> ::core::result::Result<#host, #l::Error> {
                Self::into_core(self).try_to_usize()
            }
            /// Converts a host index, checking representability.
            #[inline] pub const fn try_from_usize(n: #host) -> ::core::result::Result<Self, #l::Error> {
                match <#c>::try_from_usize(n) {
                    ::core::result::Result::Ok(x) => ::core::result::Result::Ok(Self::from_core(x)),
                    ::core::result::Result::Err(e) => ::core::result::Result::Err(e),
                }
            }
        });

        if set.members().any(|p| matches!(p, "u8" | "u16" | "usize")) {
            out.extend(quote! {
                /// Returns a lossless host index.
                #[inline] #[must_use] pub const fn to_usize(self) -> #host where #t: #l::WidensTo<#host> {
                    Self::into_core(self).to_usize()
                }
            });
        }

        if set.members().any(|p| p == "usize") {
            out.extend(quote! {
                /// Constructs a value from a losslessly representable host index.
                #[inline] pub const fn from_usize(n: #host) -> Self where #host: #l::WidensTo<#t> {
                    Self::from_core(<#c>::from_usize(n))
                }
            });
        }
    }

    fn split_methods(&self, out: &mut Tokens, q: &Tokens, e: &Tokens) {
        let Self {
            lib: l,
            scalar: t,
            kind,
            profile,
            ..
        } = self;

        let v = self.binder("V");

        let coarse = match kind {
            Kind::Position { frame, .. } => quote!(#l::Position<#frame, #v, #t>),
            _ => quote!(#l::Quantity<#v, #t>),
        };

        let bound = quote!(#v: #l::unit::IntegralMultipleOf<<#q as #l::value::Affine>::Unit>);

        if *profile != Profile::Signed {
            out.extend(quote! {
                /// Splits into whole destination units and a residual displacement.
                #[inline] #[must_use] pub const fn split<#bound>(self) -> (#coarse, #q) where #t: #l::UnsignedInt {
                    let (whole, rest) = Self::into_core(self).split::<#v>();
                    (whole, <#q>::from_core(rest))
                }
            });
        }

        if *profile != Profile::Unsigned {
            out.extend(quote! {
                /// Splits a signed value, checking representability of the quotient.
                #[inline] #[must_use] pub const fn checked_split<#bound>(self) -> ::core::option::Option<(#coarse, #e)> where #t: #l::SignedInt {
                    match Self::into_core(self).checked_split::<#v>() {
                        ::core::option::Option::Some((whole, rest)) => ::core::option::Option::Some((whole, <#e>::from_core(rest))),
                        ::core::option::Option::None => ::core::option::Option::None,
                    }
                }
            });
        }
    }

    fn rate_methods(&self, output: &mut Tokens, a: &Tokens, p: &Tokens) {
        let Self {
            lib: l, core: c, ..
        } = self;

        let mut out = quote! {
            /// Constructs a rate from the amount per one denominator unit.
            #[inline] pub const fn from_amount_per_one(x: #a) -> Self {
                Self::from_core(<#c>::from_amount_per_one(x.into_core()))
            }
        };

        let this = quote!(Self);
        methods!(out, amount_per_one(self) -> local[a] { Self::into_core(self).amount_per_one() });

        if self.profile == Profile::Float {
            methods!(out,
                abs(self) -> local[this] { Self::into_core(self).abs() }
                from_pair(amount: #a, count: #p) -> local[this] { <#c>::from_pair(amount.into_core(), count.into_core()) }
                apply(self, count: #p) -> local[a] { Self::into_core(self).apply(count.into_core()) }
                inverse(self, amount: #a) -> local[p] { Self::into_core(self).inverse(amount.into_core()) }
            );
        } else {
            methods!(out,
                checked_apply(self, count: #p) -> optional[a] { Self::into_core(self).checked_apply(count.into_core()) }
                saturating_apply(self, count: #p) -> local[a] { Self::into_core(self).saturating_apply(count.into_core()) }
                checked_inverse(self, amount: #a, mode: #l::Rounding) -> optional[p] { Self::into_core(self).checked_inverse(amount.into_core(), mode) }
            );

            out.extend(quote! {
                /// Returns the whole count and remainder, checking the count width.
                #[inline] #[must_use] pub const fn checked_inverse_split(self, amount: #a) -> ::core::option::Option<(#p, #a)> {
                    match Self::into_core(self).checked_inverse_split(amount.into_core()) {
                        ::core::option::Option::Some((count, rest)) => ::core::option::Option::Some((<#p>::from_core(count), <#a>::from_core(rest))),
                        ::core::option::Option::None => ::core::option::Option::None,
                    }
                }
            });
        }

        output.extend(out);
    }

    fn span_methods(&self, output: &mut Tokens, p: &Tokens) {
        let Self {
            lib: l,
            core: c,
            scalar: t,
            ..
        } = self;

        let q = quote!(<#p as #l::value::Affine>::Delta);
        let e = quote!(#l::value::ExtentOf<#p>);
        let d = quote!(#l::value::SignedDeltaOf<#p>);
        let this = quote!(Self);
        let wrap = &self.wrap;
        let boolean = quote!(::core::primitive::bool);
        let ordering = quote!(::core::cmp::Ordering);

        let mut out = quote! {
            /// Attaches this domain to a core span.
            #[inline] pub const fn from_core(x: #c) -> Self { Self(#l::Span::from_core(x)) }
            /// Returns the underlying span.
            #[inline] pub const fn into_core(self) -> #c { self.0.into_core() }
            /// Returns the typed span.
            #[inline] pub const fn span(self) -> #l::Span<#p> { self.0 }
            /// Returns half-open bounds in the original scalar.
            #[inline] #[must_use] pub const fn raw_range(self) -> ::core::ops::Range<#t> {
                self.0.raw_range()
            }
            /// Returns half-open bounds in the original frame.
            #[inline] #[must_use] pub const fn position_range(self) -> ::core::ops::Range<#p> {
                self.start()..self.end()
            }
            /// Computes the offsets of a contained span from this span's start.
            #[inline] #[must_use]
            pub fn relative_range(self, child: impl #l::value::Span<Position = #p>) -> ::core::option::Option<::core::ops::Range<::core::primitive::usize>> {
                self.0.relative_range(child)
            }
            /// Validates the order of the endpoints.
            #[inline] pub const fn try_new(bounds: ::core::ops::Range<#p>) -> ::core::result::Result<Self, #l::Error> {
                match <#c>::try_new(bounds.start.into_core()..bounds.end.into_core()) {
                    ::core::result::Result::Ok(x) => ::core::result::Result::Ok(Self::from_core(x)),
                    ::core::result::Result::Err(e) => ::core::result::Result::Err(e),
                }
            }
            /// Constructs a span, checking that the end is representable.
            #[inline] pub const fn try_from_start_len(a: #p, n: #e) -> ::core::result::Result<Self, #l::Error> {
                match <#c>::try_from_start_len(a.into_core(), n.into_core()) {
                    ::core::result::Result::Ok(x) => ::core::result::Result::Ok(Self::from_core(x)),
                    ::core::result::Result::Err(e) => ::core::result::Result::Err(e),
                }
            }
            /// Returns the pieces left after removing the other span.
            #[inline] pub const fn difference(self, other: Self) -> #l::Difference<Self> {
                match self.0.difference(other.0) {
                    #l::Difference::Empty => #l::Difference::Empty,
                    #l::Difference::One(a) => #l::Difference::One(Self(a)),
                    #l::Difference::Two(a, b) => #l::Difference::Two(Self(a), Self(b)),
                }
            }
            /// Iterates over the included positions.
            #[inline] pub fn iter(self) -> #l::span::Iter<#p> { #l::span::Iter::new(self) }
            /// Partitions this span, rejecting a zero step.
            #[inline] #[must_use] pub fn checked_chunks(self, n: #e) -> ::core::option::Option<#l::span::Chunks<Self>> {
                #l::span::Chunks::new(self, n)
            }
            /// Converts both endpoints to host indices, checking representability.
            #[inline] pub const fn try_to_usize_range(self) -> ::core::result::Result<::core::ops::Range<::core::primitive::usize>, #l::Error> {
                self.0.try_to_usize_range()
            }
        };

        if self.parameter.is_some()
            && self
                .set
                .members()
                .any(|p| matches!(p, "u8" | "u16" | "usize"))
        {
            out.extend(quote! {
                /// Returns a lossless range of host indices.
                #[inline] #[must_use] pub const fn to_usize_range(self) -> ::core::ops::Range<::core::primitive::usize>
                where #t: #l::WidensTo<::core::primitive::usize> { self.0.to_usize_range() }
            });
        }

        self.translation(&mut out, &q, &e, &d);

        methods!(out,
            empty_at(point: #p) -> local[this] { <#c>::empty_at(point.into_core()) }
            start(self) -> local[p] { Self::into_core(self).start() }
            end(self) -> local[p] { Self::into_core(self).end() }
            len(self) -> local[e] { Self::into_core(self).len() }
            is_empty(self) -> raw[boolean] { Self::into_core(self).is_empty() }
            first(self) -> optional[p] { Self::into_core(self).first() }
            last(self) -> optional[p] { Self::into_core(self).last() }
            const_cmp(self, other: Self) -> raw[ordering] { Self::into_core(self).const_cmp(other.into_core()) }
            checked_align_outer(self, step: #q) -> checked[wrap] { Self::into_core(self).checked_align_outer(step.into_core()) }
            checked_align_inner(self, step: #q) -> checked[wrap] { Self::into_core(self).checked_align_inner(step.into_core()) }
            contains(self, point: #p) -> raw[boolean] { Self::into_core(self).contains(point.into_core()) }
            contains_span(self, other: Self) -> raw[boolean] { Self::into_core(self).contains_span(other.into_core()) }
            overlaps(self, other: Self) -> raw[boolean] { Self::into_core(self).overlaps(other.into_core()) }
            intersection(self, other: Self) -> checked[wrap] { Self::into_core(self).intersection(other.into_core()) }
            hull(self, other: Self) -> local[this] { Self::into_core(self).hull(other.into_core()) }
            merge(self, other: Self) -> checked[wrap] { Self::into_core(self).merge(other.into_core()) }
        );

        for (method, arg) in [("split_at", p), ("split_at_offset", &e)] {
            let method = Ident::new(method, proc_macro2::Span::call_site());

            out.extend(quote! {
                /// Splits at a boundary in this span, including either endpoint.
                #[inline] #[must_use] pub const fn #method(self, x: #arg) -> ::core::option::Option<(Self, Self)> {
                    match Self::into_core(self).#method(x.into_core()) {
                        ::core::option::Option::Some((a, b)) => ::core::option::Option::Some((Self::from_core(a), Self::from_core(b))),
                        ::core::option::Option::None => ::core::option::Option::None,
                    }
                }
            });
        }

        output.extend(out);
    }
}
