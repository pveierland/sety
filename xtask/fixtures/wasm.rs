#![no_std]
#[panic_handler]
fn panic(_: &::core::panic::PanicInfo) -> ! {
    ::core::arch::wasm32::unreachable()
}

use sety::{Error, RangeExt};
type CoreCount<T> = sety::Quantity<Byte, T>;

#[sety::unit]
pub struct Byte;

#[sety::quantity(unit = Byte, repr = unsigned_int)]
pub struct ByteCount<T = usize>(T);

#[sety::quantity(unit = Byte, repr = signed_int)]
pub struct Delta<T>(T);

#[sety::quantity(unit = Byte, repr = int)]
pub struct Change<T>(T);

#[sety::quantity(unit = sety::Element<u8>)]
pub struct Rows(u64);

#[sety::position(frame = Self, delta = Rows, index(element = u8))]
pub struct Row(u64);

#[unsafe(no_mangle)]
pub extern "C" fn check() -> u32 {
    matrix();
    use sety::index::SliceExt;
    let raw = core::hint::black_box([9u8, 10]);
    let rows = raw.try_indexed::<Row>().unwrap();
    assert!(rows[Row::new(1)] == raw[Row::new(1)]);
    assert!(rows.get(Row::new(1u64 << 32)).is_none());
    assert!(rows.window(Row::new(1)..).unwrap().start().raw() == 1);
    let high = core::hint::black_box(1u64 << 32);
    let parent = Row::new(high)..Row::new(high + 2);
    let tail = core::range::Range::from(Row::new(high + 1)..Row::new(high + 2));
    assert!(matches!(parent.try_to_usize_range(), Err(Error::Overflow)));
    assert_eq!(parent.relative_range(tail), Some(1..2));

    assert_eq!(
        parent
            .try_span()
            .unwrap()
            .relative_range(tail.try_span().unwrap()),
        Some(1..2)
    );

    assert!(sety::index::Window::try_at(parent.start, &raw).is_err());
    let local = core::range::Range::from(rows.bounds());
    assert_eq!(rows.get(local), Some(raw.as_slice()));
    let large = ByteCount::<u64>::new(1u64 << 32);
    let result: Result<ByteCount, Error> = large.try_into();
    assert!(matches!(result, Err(Error::Overflow)));
    usize::BITS
}

// Shared by the host and the Wasm client. Classify without reading the library
// table.
fn matrix() {
    macro_rules! check {
        ($kind:ident, $a:ident, $b:ident, $err:ty) => {{
            // Independently demand the primitive error type on both host and
            // target.
            for n in [$a::MIN, 0, $a::MAX] {
                let x = $kind::<$a>::new(core::hint::black_box(n));
                let y: Result<$kind<$b>, $err> = x.try_into();
                assert_eq!(y.ok().map($kind::<$b>::raw), $b::try_from(n).ok());
            }
        }};
    }

    fn require<S: sety::WidensTo<D>, D: sety::Int>() {}

    macro_rules! pairs {
        ($kind:ident, $a:ident, [$($b:ident),*], [$($c:ident),*]) => {
            $(
                require::<$a,$b>();
                let _: $b = <$b>::from(0 as $a);
                let _: $kind<$b> = $kind::<$a>::new(0).into();
                check!($kind,$a,$b,::core::convert::Infallible);
            )*
            $(
                let _: Result<$c, ::core::num::TryFromIntError> = <$c>::try_from(0 as $a);
                check!($kind,$a,$c,Error);
            )*
        }
    }

    {
        pairs!(ByteCount, u8, [u8, u16, u32, u64, u128, usize], []);
        pairs!(ByteCount, u16, [u16, u32, u64, u128, usize], [u8]);
        pairs!(ByteCount, u32, [u32, u64, u128], [u8, u16, usize]);
        pairs!(ByteCount, u64, [u64, u128], [u8, u16, u32, usize]);
        pairs!(ByteCount, u128, [u128], [u8, u16, u32, u64, usize]);
        pairs!(ByteCount, usize, [usize], [u8, u16, u32, u64, u128]);
        pairs!(Delta, i8, [i8, i16, i32, i64, i128, isize], []);
        pairs!(Delta, i16, [i16, i32, i64, i128, isize], [i8]);
        pairs!(Delta, i32, [i32, i64, i128], [i8, i16, isize]);
        pairs!(Delta, i64, [i64, i128], [i8, i16, i32, isize]);
        pairs!(Delta, i128, [i128], [i8, i16, i32, i64, isize]);
        pairs!(Delta, isize, [isize], [i8, i16, i32, i64, i128]);

        pairs!(
            Change,
            u8,
            [u8, u16, u32, u64, u128, usize, i16, i32, i64, i128, isize],
            [i8]
        );

        pairs!(
            Change,
            u16,
            [u16, u32, u64, u128, usize, i32, i64, i128],
            [u8, i8, i16, isize]
        );

        pairs!(
            Change,
            u32,
            [u32, u64, u128, i64, i128],
            [u8, u16, usize, i8, i16, i32, isize]
        );

        pairs!(
            Change,
            u64,
            [u64, u128, i128],
            [u8, u16, u32, usize, i8, i16, i32, i64, isize]
        );

        pairs!(
            Change,
            u128,
            [u128],
            [u8, u16, u32, u64, usize, i8, i16, i32, i64, i128, isize]
        );

        pairs!(
            Change,
            usize,
            [usize],
            [u8, u16, u32, u64, u128, i8, i16, i32, i64, i128, isize]
        );

        pairs!(
            Change,
            i8,
            [i8, i16, i32, i64, i128, isize],
            [u8, u16, u32, u64, u128, usize]
        );

        pairs!(
            Change,
            i16,
            [i16, i32, i64, i128, isize],
            [u8, u16, u32, u64, u128, usize, i8]
        );

        pairs!(
            Change,
            i32,
            [i32, i64, i128],
            [u8, u16, u32, u64, u128, usize, i8, i16, isize]
        );

        pairs!(
            Change,
            i64,
            [i64, i128],
            [u8, u16, u32, u64, u128, usize, i8, i16, i32, isize]
        );

        pairs!(
            Change,
            i128,
            [i128],
            [u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, isize]
        );

        pairs!(
            Change,
            isize,
            [isize],
            [u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128]
        );

        pairs!(
            CoreCount,
            u8,
            [u8, u16, u32, u64, u128, usize, i16, i32, i64, i128, isize],
            [i8]
        );

        pairs!(
            CoreCount,
            u16,
            [u16, u32, u64, u128, usize, i32, i64, i128],
            [u8, i8, i16, isize]
        );

        pairs!(
            CoreCount,
            u32,
            [u32, u64, u128, i64, i128],
            [u8, u16, usize, i8, i16, i32, isize]
        );

        pairs!(
            CoreCount,
            u64,
            [u64, u128, i128],
            [u8, u16, u32, usize, i8, i16, i32, i64, isize]
        );

        pairs!(
            CoreCount,
            u128,
            [u128],
            [u8, u16, u32, u64, usize, i8, i16, i32, i64, i128, isize]
        );

        pairs!(
            CoreCount,
            usize,
            [usize],
            [u8, u16, u32, u64, u128, i8, i16, i32, i64, i128, isize]
        );

        pairs!(
            CoreCount,
            i8,
            [i8, i16, i32, i64, i128, isize],
            [u8, u16, u32, u64, u128, usize]
        );

        pairs!(
            CoreCount,
            i16,
            [i16, i32, i64, i128, isize],
            [u8, u16, u32, u64, u128, usize, i8]
        );

        pairs!(
            CoreCount,
            i32,
            [i32, i64, i128],
            [u8, u16, u32, u64, u128, usize, i8, i16, isize]
        );

        pairs!(
            CoreCount,
            i64,
            [i64, i128],
            [u8, u16, u32, u64, u128, usize, i8, i16, i32, isize]
        );

        pairs!(
            CoreCount,
            i128,
            [i128],
            [u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, isize]
        );

        pairs!(
            CoreCount,
            isize,
            [isize],
            [u8, u16, u32, u64, u128, usize, i8, i16, i32, i64, i128]
        );
    }
}
