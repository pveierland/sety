use facade::Cursor as At;

#[units::span(repr = inherit, crate_path = units)]
pub struct Section<S>(units::Span<At<S>>);

#[units::quantity(unit = facade::Tick, repr = ::facade::Widths, crate_path = units)]
pub struct Total<T>(T);

#[units::unit(crate_path = units)]
pub struct Tick;

#[units::quantity(unit = Self, symbol = "msg", namespace = "queue", crate_path = units)]
pub struct Messages(u32);

#[units::prefix(symbol = "batch", factor(0x20u64, 2,), crate_path = units)]
pub struct Batch;

#[units::unit(of = Tick, factor(16,), crate_path = units)]
pub struct BatchTick;

pub fn batch(
    value: units::Quantity<BatchTick, u32>,
) -> units::Quantity<units::unit::Prefixed<Batch, Tick>, u32> {
    let _: units::Quantity<units::unit_expr!(Product<Factor<16>, Tick>), u32> = value;
    value
}

type Combined = units::unit::Product<Tick, facade::Tick>;

pub fn total<T: units::ReprFor<facade::Bytes>>(value: T) -> Total<T> {
    Total::new(value)
}

pub fn area(value: Section<u32>) -> Section<u64> {
    value.into()
}

pub fn check(_: Combined) {}

// reject: E0277
fn excluded(_: Section<u8>) {}

// reject: E0277
fn bad(x: Total<u32>) -> facade::Bytes {
    x.into()
}
