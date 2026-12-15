# Constant evaluation

A device can fix its block size and request limit at compile time.
Use inherent methods when you know the source and destination.
The following needs no optional features.

```rust
use sety::{Quantity, Rounding, convert, unit::{Byte, Kibi}};

type ByteCount = Quantity<Byte, u32>;
type BlockCount = Quantity<Kibi<Byte>, u16>;

const LIMIT: ByteCount = ByteCount::new(4097);
const REQUIRED: BlockCount = sety::unwrap(sety::const_convert!(
    LIMIT => BlockCount, try_round(Rounding::Ceil)
));
const CAPACITY: ByteCount = REQUIRED.to();
const _: () = convert::assert_total::<BlockCount, ByteCount>();

assert_eq!(REQUIRED.raw(), 5);
assert_eq!(CAPACITY.raw(), 5120);
```

`sety::unwrap` extracts a `Copy` value from `Result<T, sety::Error>`.
An error makes constant evaluation fail with the variant name. Use a
`match` if failure is an expected outcome.

## Conversions on stable Rust

`const_convert!(source => Destination, operation)` also works with
concrete declared types and typed spans. Use `total`, `try_exact`,
`try_round(mode)`, `total_round(mode)`, `saturating_round(mode)`,
`try_outer`, `try_inner` or `approx`. These follow the [conversion
functions](conversions.md#convert-to-a-named-destination). A generic
runtime `Value` bound alone cannot supply the inherent const methods.

`convert::assert_total::<Source, Destination>()` checks every source
value. `assert_total_round` checks every input and every rounding mode.
Use them in a `const` item to enforce a guarantee even without a call
that exercises the conversion. Run a build or tests to evaluate proofs
in instantiated code. A type check alone can miss a failing const assertion.

## What can run at compile time?

Use inherent construction, scalar access, integer casts, named arithmetic,
`const_cmp`, unit conversion and [duration](duration.md) methods.
Operator syntax, standard conversion traits, iterator calls, folds,
formatting, storage access and callbacks are runtime operations.

`CoreSpan` and declared spans have const constructors and calculations.
For `Span<P>` the stable subset includes its core bridges, `raw_range`,
host range conversions, `is_empty`, `const_cmp`, `intersection`, `hull`,
`merge` and `difference`. Reconstructing arbitrary endpoint types can
require a runtime trait call.

`numerator`, `over`, ratio calculations, `Name::try_new`, `Name::of`,
`unit_label!` and [`atomic!`](atomic.md) support concrete constants.
Label composition, `Terms::into_core`, `ops::try_add_common` and
`ops::checked_compose` run at runtime.

## Nightly

For experimental const trait calls, build your project and sety with the
same nightly toolchain. If you use rustup, the following command runs
your project's tests with nightly Rust from October 22, 2026.

```sh
RUSTFLAGS="--cfg sety_nightly" RUSTDOCFLAGS="--cfg sety_nightly" \
  cargo +nightly-2026-10-22 test
```

Enable `#![feature(const_trait_impl)]` in crates that emit conditional
const implementations, use conditional bounds or call them in constants.
The configuration allows const-capable `Value` and `ScalarValue` bridges,
checked operation traits and conversion functions, including `ConvertExt`,
when their operands support them. It is independent of Cargo features.
The arithmetic and error rules stay the same.
