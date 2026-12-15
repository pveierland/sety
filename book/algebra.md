# Products, quotients and powers

Suppose you know bytes per message and messages per second. Multiplying
the two gives bytes per second. You can name
both the units in the formula and the measurements you store.

```rust
use sety::unit::{Byte, Per, Product, Second};

#[sety::unit]
struct Message;

type BytesPerMessage = Per<Byte, Message>;
type MessagesPerSecond = Per<Message, Second>;
type BytesPerSecond = Product<BytesPerMessage, MessagesPerSecond>;

#[sety::quantity(unit = BytesPerMessage)]
struct MessageSize(u32);

#[sety::quantity(unit = MessagesPerSecond)]
struct MessageFrequency(u32);

#[sety::quantity(unit = BytesPerSecond)]
struct Throughput(u32);

let size = MessageSize::new(80);
let sent = MessageFrequency::new(15);
let product = size.into_core().checked_product(sent.into_core()).unwrap();
let load = Throughput::from_core(product);
assert_eq!(load, Throughput::new(1200));
```

`Message` appears once as a divisor and once as a multiplier. It cancels,
so `BytesPerSecond` and `Per<Byte, Second>` are the same Rust type.
You can use either in the declaration of `Throughput`.

`into_core` lets [`checked_product`](composition.md) combine the units.
`Throughput::from_core` checks that the result has the unit and scalar
you declared. Neither step changes the number.

## Build an expression

All the following types live in `sety::unit`.

| Write | Meaning |
| --- | --- |
| `Product<A, B>` | Multiply units, in either order |
| `Per<A, B>` | Divide A by B |
| `Inverse<U>` | One divided by U |
| `Square<U>`, `Cube<U>` | Two or three copies of U multiplied together |
| `Power<U, K>` | Raise U to an integer power. Power zero gives `One` |
| `Product<Factor<3, 2>, U>` | One tick counts one and a half ticks of U |
| `Prefixed<P, U>` | Multiply U by prefix P's factor |

These operations describe **units**.
If you declare `FloorArea(u32)` with `unit = Square<Meter>`,
`FloorArea::new(5)` means five square meters. To square a measurement,
multiply the values with [`checked_product`](composition.md).

## When are two units equal?

Sety counts the powers of each independent unit and each prime factor of
the scale. Multiplication adds powers, division subtracts them, and terms
with power zero disappear. Grouping and order disappear too.

- `Per<Byte, Bit>` reduces to `Factor<8>`.
- `Per<Byte, Byte>` reduces to `One`.
- `Product<Per<A, B>, Per<C, D>>` has the same meaning as
  `Per<Product<A, C>, Product<B, D>>` for composable units.

An equal dimension alone permits [conversion](conversions.md). Equal
types also require equal scales. To preserve how an expression was written,
use a [label](symbols.md). To preserve an input and output even after they
would cancel, use a [rate](rates.md).

## Write a concrete formula

`sety::unit_expr!(Per<Byte, Product<Factor<10>, Second>>)` names the
type for bytes per ten seconds. Its constructors use the short names
above, including catalog prefixes. Leaf units and custom prefix paths
resolve as Rust paths. Give a generic instantiation or associated type
an alias first. `sety::unit_label!` accepts the same expressions.

## State a generic requirement

Rust cannot infer every equality between expressions involving arbitrary
type parameters. Ask for the operation and its result explicitly.

```rust
use sety::{Quantity, Unit, unit::{Byte, Multiply, Per}};

fn payload_total<A, B, C>(size: Quantity<A, u32>, count: Quantity<B, u32>)
    -> Option<Quantity<C, u32>>
where
    A: Multiply<B, Output = C>,
    B: Unit,
    C: Unit,
{
    size.checked_product(count)
}

#[sety::unit]
struct Record;

type RecordSize = Quantity<Per<Byte, Record>, u32>;
type RecordCount = Quantity<Record, u32>;
type ByteCount = Quantity<Byte, u32>;

let bytes: ByteCount = payload_total(RecordSize::new(12), RecordCount::new(40)).unwrap();
assert_eq!(bytes.raw(), 480);
```

`Divide<B>` and `Raise<K>` also expose `Output`. Use `SameDimension<B>`
when conversion is meaningful, `IntegralMultipleOf<B>` when one tick must
contain whole B ticks, and `CommonWith<B>` for a [common tick](scales.md).
These bounds describe the units. The numerical result can still overflow.
