# Installation and features

Sety targets Rust 1.96 and later. The library uses `#![no_std]`, including
when optional features are enabled. Its default build needs no allocator.

All declaration macros come with the library. The [quick start](index.md)
and [tour](tour.md) work with no optional features.

## Add the dependency

Run this command in your project directory. Cargo adds sety from crates.io
to your `Cargo.toml`.

```sh
cargo add sety
```

Use `sety` for both types and macros. Cargo automatically builds
`sety-macros` on the machine that runs the compiler. This lets you declare
types and combine units even when the target has no allocator.

This program calculates how many complete 1,024-byte blocks fit in a
buffer and how many bytes remain.

```rust
use sety::unit::{Byte, Kibi};

#[sety::quantity(unit = Byte)]
struct ByteCount(u64);

fn main() {
    let size = ByteCount::new(2500);
    let (blocks, tail) = size.split::<Kibi<Byte>>();
    assert_eq!(blocks.raw(), 2);
    assert_eq!(tail.raw(), 452);
}
```

A **tick** is one step of a unit. One tick of `Kibi<Byte>` is 1,024 bytes.
The tick is part of the type. There is no runtime unit registry to initialize.

## Select features

The default build includes [core types](core.md), [declarations](declarations.md),
[type sets](sets.md), unit expressions, arithmetic, conversions, ranges,
borrowed [string views](strings.md), indexing and [`Duration` conversions](duration.md).

You can combine any of the four features. This command enables owned
strings and atomic values in the same project.

```sh
cargo add sety --features alloc,atomic
```

| Enable | What becomes available |
| --- | --- |
| `alloc` | [Owned tables](tables.md) and [string owners](strings.md#give-the-view-one-owner) |
| `atomic` | [`Atomic<V>`](atomic.md) for compatible values at native atomic widths |
| `serde` | [Serde](serde.md) implementations and field adapters |
| `zerocopy-0_8` | [zerocopy](zerocopy.md) traits for eligible core types |

## Run the examples

Each example stands on its own. Short examples show the body of a function.
To run one as a program, place it inside `fn main() { ... }` unless it
already defines `main`. Keep module-level declarations outside `main`
when an example defines a module or uses checked strings.

Examples use Rust's usual application prelude. In a `no_std` crate, bring
owned types such as `alloc::vec::Vec` into scope yourself. A format such as
JSON may have its own allocation requirements.

To browse the API with your project's features enabled, run
`cargo doc -p sety --open` from your project directory.
The optional [nightly configuration](constants.md#nightly) is separate from Cargo features.
