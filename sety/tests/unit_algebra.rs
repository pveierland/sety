use sety::{Error, Label, Name, Quantity, Rounding, Unit, unit::*};

#[sety::unit(symbol = "msg")]
pub struct Message;

#[sety::unit(of = Byte, factor(4096))]
pub struct Page;

#[test]
fn compound_units_normalize_by_type_and_reenter_the_catalog() {
    type Size = Per<Byte, Message>;
    type Window = Product<Second, Factor<10>>;
    type Bandwidth = Per<Byte, Window>;
    let rate = Quantity::<Product<Per<Message, Window>, Size>, u64>::new(896);
    let _: Quantity<Bandwidth, _> = rate;
    type Folded = sety::unit_expr!(Per<Byte, Product<Factor<10>, Second>>);
    let _: Quantity<Folded, _> = rate;
    let page = Quantity::<Page, u32>::new(1);
    let _: Quantity<Product<Factor<4>, Kibi<Byte>>, _> = page;
    let _: Quantity<Byte, _> = Quantity::<Product<Bit, Factor<8>>, u32>::ONE;
    let _: Quantity<Minute, _> = Quantity::<Common<Hour, Minute>, u8>::ONE;
    assert_eq!(page.to_string(), "1");
    assert_eq!(Quantity::<Kilo<Message>, u64>::ONE.to_string(), "1 kmsg");
    let b: Name<Byte> = sety::unwrap(Name::try_new("B"));
    let w: Name<Window> = sety::unwrap(Name::try_new("(10 s)"));
    assert_eq!(rate.show(b.per(w)).to_string(), "896 B/(10 s)");

    assert_eq!(
        rate.show(sety::unit_label!(Per<Byte,Product<Factor<10>,Second>>))
            .to_string(),
        "896 B/(10 s)"
    );

    assert_eq!(
        format!("{:?}", Quantity::<Byte, u32>::new(4)),
        "Quantity<Byte, u32>(4)"
    );
}

#[test]
fn conversions_cancel_before_projection_and_check_exactness_first() {
    type Huge = sety::power!(Factor<7>, 1000);
    type Smaller = sety::power!(Factor<7>, 999);
    type ThreeHalves = Product<Factor<3, 2>, Huge>;
    const SEVEN: Quantity<Smaller, u16> = Quantity::<Huge, u8>::new(7).to();
    assert_eq!(Huge::RATIO, None);
    assert_eq!(SEVEN.raw(), 49);

    assert_eq!(
        Quantity::<ThreeHalves, i8>::new(-3).try_to::<One, u8>(),
        Err(Error::Inexact)
    );

    assert_eq!(
        Quantity::<Huge, u8>::ONE.try_to::<One, u128>(),
        Err(Error::Overflow)
    );

    assert_eq!(
        Quantity::<One, u8>::ONE.try_to::<Huge, u8>(),
        Err(Error::Inexact)
    );

    assert_eq!(
        Quantity::<One, u8>::ONE.try_round_to::<Huge, u8>(Rounding::Ceil),
        Err(Error::ScaleTooWide)
    );

    assert_eq!(
        Quantity::<One, u8>::ZERO
            .try_round_to::<Huge, u8>(Rounding::Ceil)
            .unwrap()
            .raw(),
        0
    );
}
