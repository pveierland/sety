#![cfg_attr(sety_nightly, feature(const_trait_impl))]
use sety::{Error::*, Quantity as Q, Rate as R, Rounding::*, ops::try_add_common, unit::*};

#[sety::unit(symbol = "msg")]
struct Message;

#[sety::unit]
struct Batch;

type Window = Product<Factor<10>, Second>;

#[test]
fn combine_and_cancel() {
    const SIZE: R<Byte, Message, u16> = R::new(40);
    const EVENTS: R<Message, Window, i64> = R::new(7);
    const BYTES: R<Byte, Window, u16> = SIZE.checked_compose(EVENTS).unwrap();
    const PRODUCT: Q<Per<Byte, Window>, u16> = SIZE.checked_product(EVENTS).unwrap();
    const BY_WINDOW: Q<Byte, u16> = PRODUCT.checked_product(Q::<Window, u8>::ONE).unwrap();
    type Cross = Product<Per<Byte, Message>, Per<Batch, Window>>;

    let unmatched: Q<Cross, u16> = SIZE
        .checked_product(R::<Batch, Window, i8>::new(3))
        .unwrap();

    assert_eq!(unmatched.raw(), 120);
    assert_eq!(BY_WINDOW.raw(), 280);
    assert_eq!(BYTES.into_quantity(), PRODUCT);
    assert_eq!(R::from_quantity(PRODUCT), BYTES);

    assert_eq!(
        SIZE.checked_compose(R::<Message, Window, i16>::new(-1)),
        None
    );

    assert_eq!(
        SIZE.checked_apply(Q::<Message, i16>::new(0)).unwrap().raw(),
        0
    );
}

#[test]
fn quotient_keeps_its_scale_and_sign() {
    let one = Q::<Kibi<Byte>, u8>::ONE
        .try_quotient(Q::<Byte, u16>::ONE)
        .unwrap();

    assert_eq!(one.raw(), 1);
    assert_eq!(one.try_to::<One, u16>().unwrap().raw(), 1024);
    let x = Q::<Byte, u8>::ONE;
    assert_eq!(x.try_quotient(Q::<Message, i16>::ZERO), Err(ZeroDivisor));
    let n = Q::<Message, i16>::new(-2);
    assert_eq!(x.try_quotient(n), Err(Inexact));
    assert_eq!(x.try_round_quotient(n, Ceil).unwrap().raw(), 0);
    assert_eq!(x.try_round_quotient(n, Floor), Err(Overflow));

    assert_eq!(
        Q::<Byte, i128>::MIN.try_quotient(Q::<Byte, i8>::new(-1)),
        Err(Overflow)
    );

    assert_eq!(
        x.try_round_quotient(Q::<Byte, u128>::MAX, Ceil)
            .unwrap()
            .raw(),
        1
    );
}

#[test]
fn scale_once_with_full_intermediates() {
    const N: Q<Milli<Second>, u32> = Q::new(1500);
    const X: Q<Message, u8> = sety::unwrap(R::<Message, Second, u8>::new(2).try_apply_from(N));
    assert_eq!(X.raw(), 3);
    let r = R::<Message, Second, u8>::ONE;
    assert_eq!(r.try_apply_from(N), Err(Inexact));
    assert_eq!(r.try_round_apply_from(N, NearestEven).unwrap().raw(), 2);
    let b = R::<Milli<Second>, Batch, u32>::new(1500);
    assert_eq!(r.try_compose_from(b), Err(Inexact));
    assert_eq!(r.try_round_compose_from(b, NearestOdd).unwrap().raw(), 1);

    assert_eq!(
        R::<Message, Second, u8>::new(200)
            .try_apply_from(Q::<Milli<Second>, u16>::new(500))
            .unwrap()
            .raw(),
        100
    );

    type Huge = Power<Factor<2>, 128>;

    assert_eq!(
        R::<Message, One, u8>::ONE.try_apply_from(Q::<Huge, i8>::ONE),
        Err(ScaleTooWide)
    );

    assert_eq!(
        R::<Message, One, u8>::ONE
            .try_apply_from(Q::<Huge, i8>::ZERO)
            .unwrap()
            .raw(),
        0
    );

    type Max = Product<
        Product<Product<Factor<3>, Factor<5>>, Product<Factor<17>, sety::factor!(257)>>,
        Product<sety::factor!(65537), sety::factor!(4294967297)>,
    >;

    type U = Product<Max, Product<sety::factor!(274177), sety::factor!(67280421310721)>>;
    type M = Per<U, Factor<7>>;
    let giant = R::<Byte, One, u128>::MAX;
    assert_eq!(giant.try_apply_from(Q::<M, u128>::MAX), Err(Inexact));

    assert_eq!(
        giant.try_round_apply_from(Q::<M, u128>::MAX, Floor),
        Err(Overflow)
    );

    assert_eq!(
        giant
            .try_apply_from(Q::<Inverse<U>, u128>::MAX)
            .unwrap()
            .raw(),
        u128::MAX
    );

    assert_eq!(
        try_add_common(Q::<U, u128>::MAX, Q::<Factor<4>, u128>::new(1 << 127)),
        Err(Overflow)
    );
}

#[test]
fn common_grid_handles_cancellation_and_per_term_projection() {
    type Three = Product<Second, Factor<3, 7>>;
    type Two = Product<Second, Factor<2, 5>>;

    let total: Q<Product<Second, Factor<1, 35>>, i8> =
        try_add_common(Q::<Three, i8>::new(6), Q::<Two, i8>::new(-4)).unwrap();

    assert_eq!(total.raw(), 34);

    assert_eq!(
        try_add_common(Q::<Factor<2>, i8>::new(64), Q::<One, i8>::new(-1))
            .unwrap()
            .raw(),
        127
    );

    type Big = Power<Factor<2>, 128>;

    assert_eq!(
        try_add_common(Q::<Big, i8>::ZERO, Q::<One, i8>::new(-7))
            .unwrap()
            .raw(),
        -7
    );

    assert_eq!(
        try_add_common(Q::<Big, i8>::ONE, Q::<One, i8>::MIN),
        Err(ScaleTooWide)
    );

    type P = Per<Message, Window>;
    type Q15 = Per<Message, Product<Factor<15>, Second>>;

    let _: Q<Per<Message, Product<Factor<30>, Second>>, i8> =
        try_add_common(Q::<P, i8>::new(7), Q::<Q15, i8>::new(4)).unwrap();
}

#[test]
fn float_bridges_preserve_bits_and_cast_directly() {
    let n = (1u64 << 53) + (1 << 29) + 1;

    assert_eq!(
        Q::<Byte, _>::new(n).approx_to_f32().raw().to_bits(),
        0x5a00_0001
    );

    assert_eq!(
        R::<Byte, Second, _>::new(n).approx_to_f32().raw().to_bits(),
        0x5a00_0001
    );

    struct Location;

    impl sety::Frame for Location {
        type Base = Bit;
    }

    assert_eq!(
        sety::Position::<Location, Byte, _>::new(n)
            .approx_to_f32()
            .raw()
            .to_bits(),
        0x5a00_0001
    );

    let r = R::<Byte, Message, f32>::new(1.5);
    let events = R::<Message, Second, f32>::new(4.0);
    assert_eq!(r.product(events), r.compose(events).into_quantity());
    assert_eq!(r.into_quantity().product(events.into_quantity()).raw(), 6.0);

    assert!(
        Q::<Byte, f32>::ONE
            .quotient(Q::<Second, f32>::ZERO)
            .raw()
            .is_infinite()
    );

    for bits in [0x80000000, 0x7fc12345, 0xff800000] {
        let x = R::<Byte, Message, _>::new(f32::from_bits(bits));

        assert_eq!(
            R::<Byte, Message, f32>::from_quantity(x.into_quantity())
                .raw()
                .to_bits(),
            bits
        );
    }
}

#[test]
fn named_composition() {
    #[sety::quantity(unit=Byte)]
    struct Size(u16);

    #[sety::quantity(unit=Message)]
    struct Count(i32);

    #[sety::quantity(unit=Batch)]
    struct Batches(u64);

    #[sety::rate(amount=Size,per=Count)]
    struct Payload(u16);

    #[sety::rate(amount=Count,per=Batches)]
    struct Frequency(i32);

    #[sety::rate(amount=Size,per=Batches)]
    struct Transfer(u16);

    let total: Transfer = sety::ops::checked_compose(Payload::new(12), Frequency::new(6)).unwrap();
    assert_eq!(total.raw(), 72);
}
