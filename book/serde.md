# Serde

<!-- test-features: serde -->

Enable `serde` to serialize and deserialize sety's core values.
The integration supplies default representations and adapters you can
choose per field. Your schema determines each field's unit and width.
Sety adds no unit name, scale or frame to the serialized data.

The example uses Serde derives and JSON. Add these dependencies to your project.

```sh
cargo add sety --features serde
cargo add serde@1 --features derive
cargo add serde_json@1
```

## Decode a file manifest

An offset can exceed the integer precision of a JSON consumer. A string
field preserves the decimal digits. A separate region can arrive as a
starting byte and a byte count.

```rust
use serde::{Deserialize, Serialize};
use sety::{Frame, Position, Span, unit::{Bit, Byte}};

struct File;
impl Frame for File { type Base = Bit; }
type FileOffset = Position<File, Byte, u64>;

#[derive(Serialize, Deserialize)]
struct Manifest {
    #[serde(with = "sety::serde::string")]
    trailer: FileOffset,
    #[serde(with = "sety::serde::start_len")]
    header: Span<FileOffset>,
}

let wire = r#"{"trailer":"9007199254740993","header":{"start":8,"len":24}}"#;
let value: Manifest = serde_json::from_str(wire).unwrap();
assert_eq!(value.header.end().raw(), 32);
assert_eq!(serde_json::to_string(&value).unwrap(), wire);
```

## Defaults

Core quantities, positions and rates encode as their scalar.
`CoreSpan` and `Span<P>` encode a struct named `Span` with `start` and
`end` in that order. Both fields use the stored scalar. Deserialization
checks order. Equal endpoints are valid.

Named maps can put fields in either order. Extra map keys are ignored.
Missing or duplicate fields, wrong scalar types, invalid bounds and extra
positional elements fail. An ordinary Rust range uses its own codec.

## Select a field adapter

Write the path as the value of `#[serde(with = "...")]`.

| Path under `sety::serde` | Wire representation |
| --- | --- |
| `start_len` | Span as `start` and unsigned `len`. Checks the computed end |
| `ordinal` | Integer position as a one-based number. Zero is invalid input |
| `string` | Integer quantity, position or rate as a decimal string |
| `endpoints` | Span whose two endpoints use the point type's own codec |
| `Endpoints::<FileOffset>` | Use the codec of the specified position type |

A decimal string is either `"0"` or a sequence of ASCII digits starting
with 1 through 9. A negative signed value has one leading minus. Whitespace, a plus,
negative zero, exponents and out-of-range values fail. The ordinal
adapter cannot encode a negative coordinate or the maximum coordinate.

Use `endpoints` when a declared point carries a special representation.
The default span codec bypasses that choice. Both endpoint adapters
check order **after** decoding. Keep `Span<FileOffset>` at the field
boundary to preserve that point type. `CoreSpanOf<FileOffset>` already
uses core points.

The explicit `Endpoints::<P>` adapter calls `serialize` and `deserialize`
through P. It requires the matching **core span**. Distinct names can
share that core, so prefer `endpoints` when the field itself should
determine which codec runs.

## Application types

A declared scalar can derive Serde traits using the application's own
dependency. Put `#[derive(serde::Serialize, serde::Deserialize)]` and
`#[serde(transparent)]` after the sety attribute. A scalar derive alone
doesn't require sety's `serde` feature. A transparent declared span needs
the feature for its field's codec.

Apply adapters to the semantic field in the containing record. Inside a
tuple struct like `PayloadBytes(u64)` the inner field is a raw `u64`.
Choose a concrete [family member](families.md) for a protocol. No
discriminator records the selected width.

For [validated strings](validation.md), decode a raw string or byte
buffer and call the checked constructor. Map validation errors through
the deserializer. Serialize the view as text or bytes as your format
requires. The `string` adapter above is for decimal numbers.
