//! Pinned native throughput fixtures. Compile as a downstream binary.
use sety::{
    Quantity, Rate, Rounding,
    unit::{Byte, Factor, One, Product, Second},
};
use std::{hint::black_box, time::Instant};

type Part = Factor<2, 3>;
type Large = sety::factor!(18_446_744_073_709_551_557, 18_446_744_073_709_551_533);

#[inline(never)]
fn run(label: &str, count: u64, f: impl Fn(u128) -> u128) {
    let start = Instant::now();
    let mut checksum = 0;

    // Alternate values on either side of the u128 product boundary.
    for i in 0..count {
        let x = black_box((i as u128).wrapping_mul(0xd5a1_7479_88ac_3029_9a3b_740d_c172_3187));
        checksum ^= black_box(f(x));
    }

    let nanos = start.elapsed().as_nanos();
    println!("{label} {count} {nanos} {checksum}");
}

fn main() {
    let n = std::env::args()
        .nth(1)
        .map_or(1_000_000, |s| s.parse().unwrap());

    let round = Rounding::NearestEven;
    run("primitive", n, |x| (x / 3) * 2 + (x % 3 * 2 + 1) / 3);

    run("two_thirds", n, |x| {
        Quantity::<Part, _>::new(x)
            .try_round_to::<One, u128>(round)
            .unwrap()
            .raw()
    });

    run("large_scale", n, |x| {
        Quantity::<Large, _>::new(x)
            .try_round_to::<One, u128>(round)
            .map_or(0, Quantity::raw)
    });

    run("inverse", n, |x| {
        Rate::<Byte, Product<Large, Second>, _>::new(x >> 48 | 1)
            .try_round_inverse_to::<Second, u128>(Quantity::new(x), round)
            .unwrap()
            .raw()
    });

    run("composition", n, |x| {
        Rate::<Byte, Second, _>::new(x)
            .try_round_apply_from(Quantity::<Product<Part, Second>, u8>::new(1), round)
            .unwrap()
            .raw()
    });

    run("cast", n, |x| {
        Quantity::<Byte, u64>::new(x as u64).cast::<u128>().raw()
    });

    run("primitive_add", n, |x| {
        (x as u64).checked_add((x >> 64) as u64).unwrap_or(0) as u128
    });

    run("add", n, |x| {
        Quantity::<Byte, _>::new(x as u64)
            .checked_add(Quantity::new((x >> 64) as u64))
            .map_or(0, Quantity::raw) as u128
    });

    run("primitive_mixed", n, |x| {
        (x as i32)
            .checked_add_unsigned((x >> 64) as u32)
            .unwrap_or(0) as u128
    });

    run("mixed", n, |x| {
        Quantity::<Byte, _>::new(x as i32)
            .checked_add_unsigned(Quantity::new((x >> 64) as u32))
            .map_or(0, Quantity::raw) as u128
    });

    use sety::unit::{Kibi, Milli, Nano};
    run("primitive_widen", n, |x| (x as u32 as u128) << 10);

    run("widen", n, |x| {
        Quantity::<Kibi<Byte>, _>::new(x as u32)
            .to::<Byte, u64>()
            .raw() as u128
    });

    run("primitive_millis", n, |x| (x as u64 / 1_000_000) as u128);

    run("millis", n, |x| {
        Quantity::<Nano<Second>, _>::new(x as u64)
            .total_round_to::<Milli<Second>, u64>(Rounding::Floor)
            .raw() as u128
    });

    struct File;

    impl sety::Frame for File {
        type Base = sety::unit::Bit;
    }

    type Point = sety::Position<File, Byte, u64>;
    let samples = (n / 64).max(1);

    run("primitive_iter", samples, |x| {
        let start = x as u64 >> 1;
        (start..start + 64).fold(0, |s: u64, p| s.wrapping_add(black_box(p))) as u128
    });

    run("iter", samples, |x| {
        let start = x as u64 >> 1;
        let span = sety::CoreSpan::try_new(Point::new(start)..Point::new(start + 64)).unwrap();

        span.iter()
            .fold(0, |s: u64, p| s.wrapping_add(black_box(p.raw()))) as u128
    });

    // Consume each chunk and use a nonallocating sink for both variants.
    use std::fmt::{self, Write};

    struct Sink(usize);

    impl Write for Sink {
        fn write_str(&mut self, s: &str) -> fmt::Result {
            self.0 += black_box(s).len();
            Ok(())
        }
    }

    run("format", samples, |x| {
        let mut sink = Sink(0);
        write!(sink, "{}", Quantity::<Kibi<Byte>, _>::new(x as u64)).unwrap();
        sink.0 as u128
    });

    run("padded", samples, |x| {
        let mut sink = Sink(0);
        write!(sink, "{:>32}", Quantity::<Kibi<Byte>, _>::new(x as u64)).unwrap();
        sink.0 as u128
    });
}
