//! Compile-time evidence of primitive membership.
//!
//! Each excluded primitive contributes an independent obligation. Thus a
//! smaller selection implies any broader selection, without enumerating
//! subset relationships. The width checks also survive sign projections.
use super::Scalar;
use ::core::marker::PhantomData;

#[doc(hidden)]
pub enum Present {}

#[doc(hidden)]
pub enum Absent {}

pub trait Slot {
    type Check<T>;
}

impl Slot for Present {
    type Check<T> = ();
}

impl Slot for Absent {
    type Check<T> = T;
}

#[doc(hidden)]
pub trait Pass {}

impl Pass for () {}

/// The same descriptor is used for a set and for every member of a family.
pub trait Selector {
    #[doc(hidden)]
    type Members: Descriptor;
}

#[doc(hidden)]
pub struct Set<M>(PhantomData<fn() -> M>);

impl<M: Descriptor> Selector for Set<M> {
    type Members = M;
}

// A scalar carries a single nonempty slot, so requiring an excluded slot
// to be empty proves that the scalar differs from that primitive.
pub trait Rows {
    type Positive: Width;
    type Negative: Width;
    type F32;
    type F64;
}

impl Rows for f32 {
    type F32 = Present;
    type F64 = ();
    type Negative = ();
    type Positive = ();
}

impl Rows for f64 {
    type F32 = ();
    type F64 = Present;
    type Negative = ();
    type Positive = ();
}

macro_rules! codes {
    ([$($prev:ident)*] $u:ident $i:ident $slot:ident $($a:ident $b:ident $rest:ident)*) => {
        impl Width for $u {
            $(type $prev = ();)*
            type $slot = Present;
            $(type $rest = ();)*
        }
        impl Rows for $u {
            type Positive = $u;
            type Negative = ();
            type F32 = ();
            type F64 = ();
        }
        impl Rows for $i {
            type Positive = ();
            type Negative = $u;
            type F32 = ();
            type F64 = ();
        }
        codes!([$($prev)* $slot] $($a $b $rest)*);
    };
    ([$($prev:ident)*]) => {};
}

macro_rules! evidence {
    ($($name:ident),*) => {
        pub trait Descriptor { $(type $name<T: Scalar>;)* }
        // Resolve actual membership independently from evidence carried by
        // ReprFor<F<T>>. Looking up the selector first would require proving
        // T's membership in F<T> recursively.
        #[doc(hidden)]
        pub trait Accepts<T:Scalar>: Selector<Members:Descriptor<$($name<T>: Pass,)*>> {}
        impl<T:Scalar,M:Descriptor<$($name<T>: Pass,)*>> Accepts<T> for Set<M> {}

        pub trait Tests {
            type Evidence<F: Selector>: Descriptor;
        }
        impl<T: Scalar> Tests for T {
            type Evidence<F: Selector> = F::Members;
        }
        pub trait Admitted<F: Selector>: Scalar + Tests<
            Evidence<F> = F::Members, Evidence<F>: Descriptor<$($name<Self>: Pass,)*>
        > {}
        impl<T: Scalar, F: Selector> Admitted<F> for T
        where F::Members: Descriptor<$($name<T>: Pass,)*> {}
    };
}

macro_rules! slots {
    ($($u:ident $unsigned:ident $i:ident $signed:ident $width:ident),*) => {
        #[doc(hidden)]
        pub trait Width { $(type $width;)* }
        impl Width for () { $(type $width=();)* }
        codes!([] $($u $i $width)*);
        evidence!($($unsigned, $signed, $width,)* F32, F64);

        impl<$($unsigned:Slot, $signed:Slot,)* F32:Slot, F64:Slot> Descriptor
            for ($($unsigned, $signed,)* F32, F64) {
            $(
                type $unsigned<T:Scalar> = $unsigned::Check<<T::Positive as Width>::$width>;
                type $signed<T:Scalar> = $signed::Check<<T::Negative as Width>::$width>;
                type $width<T:Scalar> = $unsigned::Check<$signed::Check<<<T::Magnitude as Rows>::Positive as Width>::$width>>;
            )*
            type F32<T:Scalar> = F32::Check<T::F32>;
            type F64<T:Scalar> = F64::Check<T::F64>;
        }
    };
}

slots!(
    u8 U8 i8 I8 Width8,
    u16 U16 i16 I16 Width16,
    u32 U32 i32 I32 Width32,
    u64 U64 i64 I64 Width64,
    u128 U128 i128 I128 Width128,
    usize Usize isize Isize Pointer
);

/// The scalar is a member of a named type set or numeric family `F`.
#[diagnostic::on_unimplemented(message = "`{Self}` is not an admitted representation for `{F}`")]
pub trait ReprFor<F: Selector>: Scalar + Admitted<F> {}

#[diagnostic::do_not_recommend]
impl<T: Scalar, F: Accepts<T>> ReprFor<F> for T {}

// Full profiles have no width exclusions. State their actual exclusions
// once, avoiding reconstruction of a 14-flag selection in each impl.
macro_rules! group {
    ($name:ident, $($bounds:tt)*) => {
        #[doc(hidden)]
        pub trait $name: Scalar + Rows<$($bounds)*> {}
        impl<T: Scalar + Rows<$($bounds)*>> $name for T {}
    };
}

macro_rules! groups {
    ($($slot:ident),*) => {
        group!(Integers, F32: Pass, F64: Pass);
        group!(Unsigned, Negative: Width<$($slot: Pass,)*>, F32: Pass, F64: Pass);
        group!(Signed, Positive: Width<$($slot: Pass,)*>, F32: Pass, F64: Pass);
        group!(NonIntegral, Positive: Width<$($slot: Pass,)*>, Negative: Width<$($slot: Pass,)*>);
    };
}

groups!(Width8, Width16, Width32, Width64, Width128, Pointer);

macro_rules! widths {
    ($($name:ident $slot:ident),+) => {$(
        #[doc(hidden)]
        pub trait $name: Scalar<Magnitude: Rows<Positive: Width<$slot: Pass>>> {}
        impl<T: Scalar<Magnitude: Rows<Positive: Width<$slot: Pass>>>> $name for T {}
    )+};
}

widths!(No8 Width8, No16 Width16, No32 Width32, No64 Width64, No128 Width128, NoPointer Pointer);

#[doc(hidden)]
pub trait Floats: NonIntegral + No8 + No16 + No32 + No64 + No128 + NoPointer {}

impl<T: NonIntegral + No8 + No16 + No32 + No64 + No128 + NoPointer> Floats for T {}
