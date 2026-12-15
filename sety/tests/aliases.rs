#![cfg_attr(sety_nightly, feature(const_trait_impl))]
use sety::{
    Rounding,
    unit::{Byte, Second},
};

#[sety::frame(of = Byte)]
pub struct File;

mod signed {
    use super::*;
    type Storage = i16;

    #[sety::quantity(unit = Byte, ops = all)]
    pub struct Len(Storage);

    #[sety::position(frame = File, delta = Len, ops = all)]
    pub struct Offset(Storage);

    #[sety::quantity(unit = Second)]
    pub struct Time(u16);

    #[sety::rate(amount = Len, per = Time)]
    pub struct Speed(Storage);

    #[test]
    fn signed() {
        const X: Len = Len::new(-7);
        const D: Len = X.checked_neg().unwrap();
        assert_eq!((2 * D).raw(), 14);
        assert_eq!(Offset::from_offset(D) - Offset::ORIGIN, D);
        assert_eq!(X.unsigned_abs().raw(), 7);
        assert_eq!(X.abs_diff(D).raw(), 14);

        assert_eq!(
            Speed::from_amount_per_one(D)
                .checked_apply(Time::new(2))
                .unwrap()
                .raw(),
            14
        );

        assert_eq!(X.checked_div(2, Rounding::Floor).unwrap().raw(), -4);
    }
}

mod unsigned {
    use super::*;
    type Storage = u8;

    #[sety::quantity(unit = Byte, ops = all)]
    struct Count(Storage);

    #[sety::position(frame = File, delta = Count, ops = all)]
    struct Offset(core::primitive::u8);

    #[test]
    fn unsigned() {
        const X: Count = Count::new(15);
        assert_eq!(X.to_usize(), 15);
        assert_eq!(X.abs_diff(Count::ZERO), X);

        assert_eq!(
            (Offset::ORIGIN + X)
                .checked_range(X)
                .unwrap()
                .end
                .to_usize(),
            30
        );

        assert_eq!(Count::MAX.checked_add(X), None);
    }
}

mod float {
    use super::*;
    type Storage = f32;

    #[sety::quantity(unit = Byte, ops = all)]
    struct Distance(Storage);

    #[sety::position(frame = File, delta = Distance, ops = all)]
    struct Offset(Storage);

    #[sety::quantity(unit = Second)]
    struct Time(f32);

    #[sety::rate(amount = Distance, per = Time, ops = all)]
    struct Speed(Storage);

    #[test]
    fn floating() {
        const X: Distance = Distance::new(-1.5);
        assert_eq!(X.abs_diff(Distance::ONE).raw(), 2.5);
        assert_eq!(Speed::from_amount_per_one(X) * Time::new(2.0), X + X);
        assert_eq!(Offset::ORIGIN.sub(X).offset(), -X);
        assert_eq!(format!("{:e}", X), "-1.5e0");
        assert!(X.is_finite());
    }
}

mod linked {
    use super::*;
    use core::primitive::i32 as Signed;

    #[cfg(target_pointer_width = "64")]
    type Native = u64;

    #[cfg(not(target_pointer_width = "64"))]
    type Native = u32;

    #[sety::quantity(unit = Byte, extent = Size)]
    struct Shift(Signed);

    #[sety::quantity(unit = Byte, signed_delta = Shift)]
    struct Size(core::primitive::u32);

    #[sety::position(frame = File, delta = Shift)]
    struct Address(Signed);

    #[sety::span]
    struct Window(sety::Span<Address>);

    #[sety::quantity(unit = Byte)]
    struct NativeCount(Native);

    #[test]
    fn reciprocal_aliases() {
        const SHIFT: Shift = Shift::new(-7);
        const SIZE: Size = SHIFT.unsigned_abs();
        let _: Shift = Size::ZERO.checked_signed_diff(SIZE).unwrap();
        let start = Address::from_offset(SHIFT);
        let span = Window::try_new(start..Address::ORIGIN).unwrap();
        assert_eq!(span.len(), SIZE);

        assert_eq!(
            span.start().checked_add_unsigned(SIZE),
            Some(Address::ORIGIN)
        );

        assert_eq!(NativeCount::MAX.raw(), Native::MAX);
    }
}
