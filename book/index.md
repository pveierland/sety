# Quick start

Does `read(32, 4096)` mean “read 32 bytes at offset 4096” or the reverse?
Sety gives each number a role in your Rust code. Declare a byte count and a file
offset as separate types, and Rust catches swapped arguments. Both keep
the layout of `u64`. There is no unit tag to store or inspect at runtime.

## Try a file reader

Use Rust 1.96 or newer. Add sety from crates.io in your project directory.

```sh
cargo add sety
```

Put this in `src/main.rs` and run `cargo run`. The function checks that
a read fits in the file, including when the addition would overflow.

```rust
use sety::unit::Byte;

#[sety::quantity(unit = Byte)]
struct ByteCount(u64);

#[sety::position(frame = Self, delta = ByteCount)]
struct FileOffset(u64);

fn fits_in_file(start: FileOffset, count: ByteCount, file_size: ByteCount) -> bool {
    let eof = FileOffset::from_offset(file_size);
    start.checked_add(count).is_some_and(|end| end <= eof)
}

fn main() {
    let start = FileOffset::new(4096);
    let size = ByteCount::new(4128);
    assert!(fits_in_file(start, ByteCount::new(32), size));
    assert!(!fits_in_file(start, ByteCount::new(33), size));
    assert!(!fits_in_file(FileOffset::MAX, ByteCount::ONE, size));
}
```

The declarations tell you both **what a number means** and **how it is stored**.
`ByteCount` measures bytes. `FileOffset` names a place in a file.
`frame = Self` gives those places their own coordinate system.
`delta = ByteCount` says what can move a file offset. Try swapping the first two
arguments to `fits_in_file`. Rust rejects the call. See [how to read the error](diagnostics.md).

You can replace an existing `u64` field with either type without changing
its size, alignment or ABI. Use `new` to attach meaning at an input boundary
and `raw` to recover the number. The check uses the same integer operations
as a checked `u64` addition followed by a comparison.

The built-in units and prefixes are conveniences. [Define your own catalog](vocabulary.md)
and use it in the same calculations, including across crates.

## Where to go next

- [Choose a type](model.md) for a count, a coordinate, a range or a rate.
- [Declare related types](declarations.md) for records in a file.
- [Define units](units.md) for things like messages, then [combine them](algebra.md) into bytes per message.
- [Use the core directly](core.md) or [choose optional features](setup.md).
