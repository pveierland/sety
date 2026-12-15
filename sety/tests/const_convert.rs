#![cfg_attr(sety_nightly, feature(const_trait_impl))]

use sety::unit::{Bit, Byte, Kibi, Second};

struct File;

impl sety::Frame for File {
    type Base = Bit;
}

type Bytes<T = u16> = sety::Quantity<Byte, T>;
type Blocks<T = u8> = sety::Quantity<Kibi<Byte>, T>;
type Offset = sety::Position<File, Byte, u16>;
type BlockIndex = sety::Position<File, Kibi<Byte>, u8>;
type BlockRange = sety::CoreSpan<File, Kibi<Byte>, u8>;

#[test]
fn scalar_conversions() {
    const SIZE: Bytes<u32> = sety::const_convert!(Blocks::new(2u8) => Bytes<u32>, total,);

    const FRACTION: Result<Blocks, sety::Error> =
        sety::const_convert!(Bytes::new(1u16) => Blocks, try_exact);

    const LARGE: Result<Blocks, sety::Error> =
        sety::const_convert!(Bytes::new(262_144u32) => Blocks, try_exact);

    const PAGE: BlockIndex =
        sety::const_convert!(Offset::new(1025) => BlockIndex, total_round(sety::Rounding::Ceil));

    const OVERFLOW: Result<Blocks, sety::Error> =
        sety::const_convert!(Bytes::new(261_121u32) => Blocks, try_round(sety::Rounding::Ceil));

    const CLAMPED: Blocks = sety::const_convert!(
        Bytes::new(261_121u32) => Blocks, saturating_round(sety::Rounding::Ceil),
    );

    const RATE: sety::Rate<Byte, Second, f32> = sety::const_convert!(
        sety::Rate::<Kibi<Byte>, Second, f32>::new(1.5) => sety::Rate<Byte, Second, f32>, approx,
    );

    assert_eq!(SIZE.raw(), 2048);
    assert_eq!(FRACTION, Err(sety::Error::Inexact));
    assert_eq!(LARGE, Err(sety::Error::Overflow));
    assert_eq!(PAGE.raw(), 2);
    assert_eq!(OVERFLOW, Err(sety::Error::Overflow));
    assert_eq!(CLAMPED, Blocks::MAX);
    assert_eq!(RATE.raw(), 1536.0);
}

#[test]
fn grid_boundaries() {
    const PART: sety::CoreSpanOf<Offset> =
        sety::unwrap(sety::CoreSpan::try_new(Offset::new(1)..Offset::new(1023)));

    const COVER: Result<BlockRange, sety::Error> =
        sety::const_convert!(PART => BlockRange, try_outer);

    const INSIDE: Result<BlockRange, sety::Error> =
        sety::const_convert!(PART => BlockRange, try_inner);

    const LARGE: Result<sety::CoreSpan<File, Byte, u8>, sety::Error> =
        sety::const_convert!(PART => sety::CoreSpan<File, Byte, u8>, try_outer);

    assert_eq!(COVER.unwrap().len().raw(), 1);
    assert_eq!(INSIDE, Err(sety::Error::NoGridPoint));
    assert_eq!(LARGE, Err(sety::Error::Overflow));
}

mod declared {
    #[sety::quantity(unit = sety::unit::Byte, repr = unsigned_int)]
    struct Count<T = u16>(T);

    #[sety::position(frame = super::File, delta = Count)]
    struct Address(u16);

    #[sety::span]
    struct Region(sety::Span<Address>);

    #[sety::rate(amount = Count, per = sety::Quantity<sety::unit::Second, u8>)]
    struct Speed(u16);

    #[test]
    fn inherent_bridges_without_imports() {
        type Amount = Count;
        const N: Amount = sety::const_convert!(Count::new(4u8) => Amount, total);

        const END: Address =
            sety::unwrap(sety::const_convert!(super::BlockIndex::new(2) => Address, try_exact));

        const R: Region = sety::unwrap(Region::try_new(Address::new(1)..END));

        const INNER: super::BlockRange =
            sety::unwrap(sety::const_convert!(R => super::BlockRange, try_inner));

        const RESTORED: Region = sety::unwrap(sety::const_convert!(INNER => Region, try_outer));

        const FIRST: super::BlockIndex = sety::unwrap(sety::const_convert!(
            R.start() => super::BlockIndex, try_round(sety::Rounding::Floor),
        ));

        const SPEED: Speed = sety::unwrap(sety::const_convert!(
            sety::Rate::<sety::unit::Byte, sety::unit::Second, u32>::new(25) => Speed, try_exact,
        ));

        const WIDE: sety::Rate<sety::unit::Byte, sety::unit::Second, u64> = sety::const_convert!(
            SPEED => sety::Rate<sety::unit::Byte, sety::unit::Second, u64>, total,
        );

        assert_eq!(N.raw(), 4);
        assert_eq!(RESTORED.start().raw(), 1024);
        assert_eq!(RESTORED.end(), END);
        assert_eq!(FIRST.raw(), 0);
        assert_eq!(WIDE.raw(), 25);
    }
}

#[test]
fn source_then_mode_then_inherent_bridge() {
    thread_local! {
        static STEP: std::cell::Cell<u8> = const { std::cell::Cell::new(0) };
    }

    #[derive(Clone, Copy)]
    struct Witness(Bytes);

    impl sety::value::Value for Witness {
        type Core = Bytes;

        fn from_core(value: Bytes) -> Self {
            Self(value)
        }

        fn into_core(self) -> Bytes {
            self.0
        }
    }

    impl Witness {
        fn into_core(self) -> Bytes {
            assert_eq!(STEP.replace(3), 2);
            self.0
        }
    }

    let source = || {
        assert_eq!(STEP.replace(1), 0);
        Witness(Bytes::new(1025))
    };

    let mode = || {
        assert_eq!(STEP.replace(2), 1);
        sety::Rounding::Ceil
    };

    let result = sety::const_convert!(source() => Blocks, try_round(mode()));
    assert_eq!(STEP.replace(0), 3);
    assert_eq!(result.unwrap().raw(), 2);

    let total = sety::const_convert!(source() => Blocks, total_round(mode()));
    assert_eq!(STEP.replace(0), 3);
    assert_eq!(total.raw(), 2);

    let saturated = sety::const_convert!(source() => Blocks, saturating_round(mode()));
    assert_eq!(STEP.replace(0), 3);
    assert_eq!(saturated.raw(), 2);
}

#[test]
fn stable_rate_fallback_preserves_both_endpoints() {
    type Speed<T> = sety::Rate<Byte, Second, T>;
    const A: Speed<u64> = sety::const_convert!(Speed::<u32>::new(700) => Speed<u64>, total);
    const B: Result<Speed<u8>, sety::Error> = sety::const_convert!(A => Speed<u8>, try_exact);
    assert_eq!(A.raw(), 700);
    assert_eq!(B, Err(sety::Error::Overflow));
}
