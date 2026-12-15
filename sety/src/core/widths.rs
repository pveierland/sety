use super::{CoreSpan, Error, Frame, Int, Position, Quantity, Rate, Scalar, Unit, WidensTo};

// Keep the primitive conversion in one body per value kind. The concrete
// impls below only select which pairs are portable widenings.
macro_rules! resize {
    ($kind:ident [$($marker:ident),+] $($bounds:tt)+) => {
        impl<$($bounds)+, T: Scalar> $kind<$($marker,)+ T> {
            #[inline(always)]
            fn widen_scalar<S: Scalar + From<T>>(self) -> $kind<$($marker,)+ S> {
                $kind::new(S::from(self.raw()))
            }

            #[inline(always)]
            fn try_scalar<S: Scalar + TryFrom<T>>(self) -> Result<$kind<$($marker,)+ S>, Error> {
                match S::try_from(self.raw()) {
                    Ok(value) => Ok($kind::new(value)),
                    Err(_) => Err(Error::Overflow),
                }
            }
        }
    };
}

resize!(Quantity [U] U: Unit);
resize!(Position [F, U] F: Frame, U: Unit<Base = F::Base>);
resize!(Rate [N, D] N: Unit, D: Unit);

// An exact change of storage preserves endpoint order.
impl<F: Frame, U: Unit<Base = F::Base>, T: Int> CoreSpan<F, U, T> {
    #[inline(always)]
    fn widen_scalar<S: Int + From<T>>(self) -> CoreSpan<F, U, S> {
        CoreSpan([self.start().widen_scalar(), self.end().widen_scalar()])
    }

    #[inline(always)]
    fn try_scalar<S: Int + TryFrom<T>>(self) -> Result<CoreSpan<F, U, S>, Error> {
        Ok(CoreSpan([
            self.start().try_scalar()?,
            self.end().try_scalar()?,
        ]))
    }
}

macro_rules! core_pair {
    ($kind:ident $s:ident $d:ident) => {
        core_pair!($kind Quantity [U] [$s $d] U: Unit);
        core_pair!($kind Rate [N, D] [$s $d] N: Unit, D: Unit);
        core_pair!($kind Position [F, U] [$s $d] F: Frame, U: Unit<Base = F::Base>);
        core_pair!($kind CoreSpan [F, U] [$s $d] F: Frame, U: Unit<Base = F::Base>);
    };
    (from $x:ident [$($m:ident),+] [$s:ident $d:ident] $($bounds:tt)+) => {
        impl<$($bounds)+> From<$x<$($m,)+ $s>> for $x<$($m,)+ $d> {
            #[inline]
            fn from(x: $x<$($m,)+ $s>) -> Self {
                x.widen_scalar()
            }
        }
    };
    (checked $x:ident [$($m:ident),+] [$s:ident $d:ident] $($bounds:tt)+) => {
        impl<$($bounds)+> TryFrom<$x<$($m,)+ $s>> for $x<$($m,)+ $d> {
            type Error = Error;

            #[inline]
            fn try_from(x: $x<$($m,)+ $s>) -> Result<Self, Error> {
                x.try_scalar()
            }
        }
    };
}

// Each row lists the portable From destinations, then the remaining
// TryFrom destinations. Pointer widths only guarantee 16 bits and have
// no fixed upper bound. Int includes the two same-sign groups.
macro_rules! integer_widths {
    ($emit:ident) => {
        $emit! {
            UnsignedInt [] {
                u8    => [u16 u32 u64 u128 usize] [];
                u16   => [u32 u64 u128 usize]     [u8];
                u32   => [u64 u128]               [u8 u16 usize];
                u64   => [u128]                   [u8 u16 u32 usize];
                u128  => []                       [u8 u16 u32 u64 usize];
                usize => []                       [u8 u16 u32 u64 u128];
            }
            SignedInt [] {
                i8    => [i16 i32 i64 i128 isize] [];
                i16   => [i32 i64 i128 isize]     [i8];
                i32   => [i64 i128]               [i8 i16 isize];
                i64   => [i128]                   [i8 i16 i32 isize];
                i128  => []                       [i8 i16 i32 i64 isize];
                isize => []                       [i8 i16 i32 i64 i128];
            }
            Int [UnsignedInt SignedInt] {
                u8    => [i16 i32 i64 i128 isize] [i8];
                u16   => [i32 i64 i128]           [i8 i16 isize];
                u32   => [i64 i128]               [i8 i16 i32 isize];
                u64   => [i128]                   [i8 i16 i32 i64 isize];
                u128  => []                       [i8 i16 i32 i64 i128 isize];
                usize => []                       [i8 i16 i32 i64 i128 isize];
                i8    => []                       [u8 u16 u32 u64 u128 usize];
                i16   => []                       [u8 u16 u32 u64 u128 usize];
                i32   => []                       [u8 u16 u32 u64 u128 usize];
                i64   => []                       [u8 u16 u32 u64 u128 usize];
                i128  => []                       [u8 u16 u32 u64 u128 usize];
                isize => []                       [u8 u16 u32 u64 u128 usize];
            }
        }
    };
}

pub(crate) use integer_widths;

macro_rules! core_widths {
    ($($profile:ident $includes:tt {
        $($src:ident => [$($wide:ident)*] [$($checked:ident)*];)*
    })*) => {
        $($(
            $(
                impl WidensTo<$wide> for $src {}
                core_pair!(from $src $wide);
            )*
            $(core_pair!(checked $src $checked);)*
        )*)*
    };
}

self::integer_widths!(core_widths);
core_pair!(from Quantity [U] [f32 f64] U: Unit);
core_pair!(from Position [F, U] [f32 f64] F: Frame, U: Unit<Base = F::Base>);
core_pair!(from Rate [N, D] [f32 f64] N: Unit, D: Unit);
