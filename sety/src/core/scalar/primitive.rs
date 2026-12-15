use super::{seal, traits::*};

/// Select a role after Rust resolves a concrete field path. The unused
/// branches let the compiler check unavailable method bodies as well.
pub trait Profile {
    #[doc(hidden)]
    type Select<U, I, F>;
}

impl Profile for f32 {
    type Select<U, I, F> = F;
}

impl Profile for f64 {
    type Select<U, I, F> = F;
}

impl<T: Int> WidensTo<T> for T {}

macro_rules! primitive {
    ($ty:ty, $tag:ident, $mag:ty) => {
        impl seal::Primitive for $ty {
            const TAG: Tag = Tag::$tag;
        }

        impl Scalar for $ty {
            type Magnitude = $mag;

            const ONE: Self = 1 as Self;
            const ZERO: Self = 0 as Self;
        }
    };
}

macro_rules! integer {
    ($ty:ty, $tag:ident, $unsigned:ty, $signed:ty) => {
        primitive!($ty, $tag, $unsigned);

        impl seal::Integer for $ty {
            #[inline]
            fn range(self, end: Self) -> impl DoubleEndedIterator<Item = Self> {
                self..end
            }

            // Fold lossless index conversions into the caller even in debug
            // builds, where TryFrom and Option otherwise add forwarding calls.
            #[inline(always)]
            fn host(self) -> Option<usize> {
                if const { Self::MIN == 0 && Self::BITS <= usize::BITS } {
                    Some(self as usize)
                } else {
                    usize::try_from(self).ok()
                }
            }

            #[inline]
            fn coord(x: usize) -> Option<Self> {
                Self::try_from(x).ok()
            }

            #[inline(always)]
            fn from_valid_index(x: usize) -> Self {
                debug_assert!(x <= Self::MAX as usize);
                x as Self
            }
        }

        impl Int for $ty {
            type Signed = $signed;
            type Unsigned = $unsigned;

            const BITS: u32 = Self::BITS;
            const MAX: Self = Self::MAX;
            const MIN: Self = Self::MIN;
        }
    };
}

macro_rules! primitives {
    ($($u:ident $ut:ident $s:ident $st:ident),*) => {
        #[derive(Clone,Copy)]
        #[repr(u8)]
        pub enum Tag { $($ut,$st,)* F32,F64 }
        $(
            integer!($u,$ut,$u,$s);
            integer!($s,$st,$u,$s);
            impl Profile for $u {type Select<U,I,F> = U;}
            impl Profile for $s {type Select<U,I,F> = I;}
            impl SignedScalar for $s {}
            impl UnsignedInt for $u {}
            impl SignedInt for $s {}
        )*
        // Match the associated constant directly, so even unoptimized builds
        // instantiate arithmetic only for the selected primitive.
        macro_rules! dispatch_integer {
            ($scalar:ty, $x:expr, |$v:ident : $ty:ident| $uint:expr, $sint:expr) => {{
                let input: $scalar = $x;
                match <$scalar as seal::Primitive>::ID {
                    $(
                        <$u as seal::Primitive>::ID => { type $ty = $u; let $v: $ty = identity(input); $uint }
                        <$s as seal::Primitive>::ID => { type $ty = $s; let $v: $ty = identity(input); $sint }
                    )*
                    _ => unreachable!(),
                }
            }};
            ($scalar:ty, $x:expr, |$v:ident : $ty:ident| $body:expr) => {
                dispatch_int!($scalar, $x, |$v:$ty| $body, $body)
            };
        }
        // Give every dispatch site a primitive type and value in each arm.
        macro_rules! dispatch_scalar {
            ($scalar:ty, $x:expr, |$v:ident : $ty:ident| $uint:expr, $sint:expr, $float:expr) => {{
                let input: $scalar = $x;
                match <$scalar as seal::Primitive>::ID {
                    $(
                        <$u as seal::Primitive>::ID => { type $ty = $u; let $v: $ty = identity(input); $uint }
                        <$s as seal::Primitive>::ID => { type $ty = $s; let $v: $ty = identity(input); $sint }
                    )*
                    <f32 as seal::Primitive>::ID => { type $ty = f32; let $v: $ty = identity(input); $float }
                    <f64 as seal::Primitive>::ID => { type $ty = f64; let $v: $ty = identity(input); $float }
                    _ => unreachable!(),
                }
            }};
            ($scalar:ty, $x:expr, |$v:ident : $ty:ident| $body:expr) => {
                dispatch!($scalar, $x, |$v:$ty| $body,$body,$body)
            };
        }
    };
}

primitives!(
    u8 U8 i8 I8,
    u16 U16 i16 I16,
    u32 U32 i32 I32,
    u64 U64 i64 I64,
    u128 U128 i128 I128,
    usize Usize isize Isize
);

primitive!(f32, F32, f32);
primitive!(f64, F64, f64);
impl SignedScalar for f32 {}
impl SignedScalar for f64 {}
impl Float for f32 {}
impl Float for f64 {}

pub(super) use dispatch_integer as dispatch_int;
pub(super) use dispatch_scalar as dispatch;
