#[sety::prefix(factor(2), symbol = "x2")]
struct Double;

#[sety::unit]
struct Tick;

#[sety::frame(of = Tick)]
struct Clock;

sety::type_set!(Widths = [u32, u64]);

#[sety::quantity(unit = Tick, repr = Widths)]
struct Ticks<T>(T);

#[sety::position(frame = Clock, delta = Ticks<u32>)]
struct Time(u32);

#[sety::span]
struct Interval(sety::Span<Time>);

#[sety::quantity(unit = Self)]
struct Samples(u32);

#[sety::rate(amount = Samples, per = Ticks<u32>)]
struct Frequency(u32);

#[sety::text]
struct Label(str);

#[sety::byte_string]
struct Key([u8]);

// reject: E0432
use sety::atomic;

// reject: E0432
use sety::serde;

// reject: E0432
use sety::index::IndexTable;

// reject: ToOwned
#[sety::text(view=NameRef)]
struct Name(String);

// reject: ToOwned
#[sety::byte_string]
struct Id<S: ?Sized = Vec<u8>>(S);
