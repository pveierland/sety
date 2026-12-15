# Atomic

<!-- test-features: atomic -->

Enable `atomic` to store a typed value in a single native atomic word.
`sety::atomic::Atomic<V>` keeps the type `V` across loads, stores and
updates. You can replace a value, compare it with an expected value,
or compute a new value from the current one.

Any type that satisfies [`AtomicValue`](#supported-values-and-targets)
can use this API. This includes your own integer quantities and positions
on targets with the required atomic width.

```sh
cargo add sety --features atomic
```

## Replace a setting

Suppose a server lets an operator change the maximum payload size.
Each request reads the limit once. The setting is independent of all
other shared data, so `Relaxed` is sufficient here.

This example requires 32-bit atomic operations.

```rust
use core::sync::atomic::Ordering::Relaxed;
use sety::{atomic::Atomic, unit::Byte};

#[sety::quantity(unit = Byte)]
struct PayloadLimit(u32);

let limit = Atomic::new(PayloadLimit::new(4096));
let previous = limit.swap(PayloadLimit::new(8192), Relaxed);
assert_eq!(previous, PayloadLimit::new(4096));
assert_eq!(limit.load(Relaxed), PayloadLimit::new(8192));
```

`swap` takes and returns a `PayloadLimit`. A different quantity with the
same unit and width cannot replace it by accident.

## Count dropped packets

This example needs only `atomic` and a target with 32-bit atomic
operations. The counter saturates so an overflow cannot make a busy
queue appear healthy.

```rust
use core::sync::atomic::Ordering::Relaxed;
use sety::{Quantity, atomic::Atomic};

#[sety::unit]
struct Packet;
type PacketCount = Quantity<Packet, u32>;

static DROPPED: Atomic<PacketCount> = sety::atomic!(PacketCount::ZERO);

fn report_drops(count: PacketCount) {
    DROPPED.saturating_add(count, Relaxed);
}

fn main() {
    report_drops(PacketCount::new(7));
    assert_eq!(DROPPED.load(Relaxed).raw(), 7);
    let last_interval = DROPPED.swap(PacketCount::ZERO, Relaxed);
    assert_eq!(last_interval.raw(), 7);
}
```

`Relaxed` works here because the counter is the only information being
communicated. Observing a count alone does not publish other memory.

## Reserve a bounded region

A position has a different type from the quantity that advances it.
Here a writer reserves byte offsets in a fixed-size output buffer.
The callback checks both integer overflow and the buffer limit.

```rust
use core::sync::atomic::Ordering::Relaxed;
use sety::{Frame, Position, Quantity, atomic::Atomic, unit::{Bit, Byte}};

struct Buffer;
impl Frame for Buffer { type Base = Bit; }
type BufferOffset = Position<Buffer, Byte, u32>;
type ByteCount = Quantity<Byte, u32>;

fn reserve(next: &Atomic<BufferOffset>, size: ByteCount, limit: BufferOffset)
    -> Result<BufferOffset, BufferOffset>
{
    next.try_update(Relaxed, Relaxed, |start| {
        start.checked_add(size).filter(|end| *end <= limit)
    })
}

let next = Atomic::new(BufferOffset::new(90));
let limit = BufferOffset::new(100);
assert_eq!(reserve(&next, ByteCount::new(8), limit), Ok(BufferOffset::new(90)));
assert_eq!(reserve(&next, ByteCount::new(3), limit), Err(BufferOffset::new(98)));
assert_eq!(next.into_inner().raw(), 98);
```

Success returns the previous position, the start of the reservation.
Returning `None` declines the update. The result is `Err(observed)`
without a write by this attempt. Another writer may already have
advanced the counter. This reserves numbers only. Buffer access and
publication need their own synchronization.

## Choose an update

| Operation | Result |
| --- | --- |
| `load`, `store` | Read a typed value or replace it |
| `swap`, `fetch_min`, `fetch_max` | Return the old value |
| `compare_exchange` | Replace an expected value, returning `Ok(previous)` or `Err(observed)` |
| `compare_exchange_weak` | Same, but can fail spuriously. Use in a retry loop |
| `update` | Always propose a replacement. Return the previous value |
| `try_update` | Propose a value or decline |
| `try_fetch_add`, `try_fetch_sub` | Decline on arithmetic overflow |
| `saturating_fetch_add`, `saturating_fetch_sub` | Clamp and return the previous value |
| `wrapping_fetch_add`, `wrapping_fetch_sub` | Wrap and return the previous value |

`saturating_add`, `saturating_sub`, `wrapping_add` and `wrapping_sub`
discard the previous value. A successful read-modify-write still happens
if the replacement is equal to the original.

`try_fetch_add(delta, set, fetch)` and `try_fetch_sub(delta, set, fetch)`
return `Ok(previous)` on success and `Err(observed)` on overflow. The
wrapping and saturating methods take the delta and a single ordering.

A callback may run repeatedly. Keep logging, I/O and other visible work
outside it. With exclusive access, `with_mut` calls a closure once on
a local value and writes back on normal return. `into_inner` consumes
the cell.

## Memory ordering

Pass `core::sync::atomic::Ordering` explicitly. `update`, `try_update`
and checked arithmetic take the successful update order first and the
read order second. For compare-exchange, use success then failure.

| Argument | Allowed choices |
| --- | --- |
| Load, failure or retry read | `Relaxed`, `Acquire`, `SeqCst` |
| Store | `Relaxed`, `Release`, `SeqCst` |
| Successful read-modify-write | All five, including `AcqRel` |

For a read-modify-write, `Acquire` leaves the write relaxed. `Release`
leaves the read relaxed. Invalid orderings panic before the callback
or a change to the cell. Choose the ordering for your actual communication
protocol. See [Rust's ordering reference](https://doc.rust-lang.org/core/sync/atomic/enum.Ordering.html).

## Supported values and targets

`Atomic::new` and `Atomic::from` construct cells at runtime. `Default`
uses the value's default when available. `Debug` reads one relaxed
snapshot. Use `sety::atomic!` for static initialization with a concrete
supported scalar.

For a generic function, use the bound `V: sety::atomic::AtomicValue`.
Sety supplies it automatically when `V` implements
[`Affine`](generic.md#value-traits) and `Send + Sync + 'static`, and its
scalar implements `sety::atomic::Native`. This works for core types,
[declared types](declarations.md) and handwritten implementations.

Addition and subtraction take `V::Delta`. For a quantity this is the
quantity itself. For a position it is the displacement that moves it.
These methods work even when you leave operators disabled.

Both signs are supported at 8, 16, 32, 64 and pointer width when the
target advertises the corresponding `target_has_atomic` capability.
There is no 128-bit or emulated fallback. The cell has the layout of the
native atomic, which can require stricter alignment than the stored
integer. Construct a cell explicitly. Never reinterpret a scalar reference.
