# Generated methods and traits

A numeric declaration gives you a distinct type with named operations.
Choose operators and formatting separately
to match how the type should be used.

```rust
#[sety::quantity(
    unit = sety::unit::Byte,
    ops = add,
    format(display = raw, numeric = core),
)]
struct PayloadBytes(u32);

let parts = [PayloadBytes::new(32), PayloadBytes::new(96)];
let total: PayloadBytes = parts.iter().sum();
assert_eq!(total.to_string(), "128");
assert_eq!(format!("{total:#x}"), "0x80 B");
```

## Choose operators

The default `ops = none` keeps all the named methods. The following
choices are cumulative for quantities and positions.

| Choice | What it adds where applicable |
| --- | --- |
| `add` | Quantity addition, assignment and sums. Position addition and assignment by its delta |
| `affine` | Signed subtraction, subtraction assignment, quantity negation and position differences |
| `all` | Quantity multiplication and division by a scalar, division by another quantity, remainder and corresponding assignments |

Signed operations also apply to floats. Integer rates accept only `none`.
Float rates can select `all` for `rate * basis`. Call `inverse` to go
in the other direction. Spans have no `ops` key. [Direct indexing](indexing.md#direct-brackets)
is independent of operators.

## Choose data traits

`traits = auto` supplies `Clone`, `Copy`, `Default`, `Debug`, `PartialEq`
and `PartialOrd`. Integer values and spans also have `Eq`, `Ord` and
`Hash`. Comparison stays within the same type and representation.

With `traits = explicit`, supply your own data traits, including the
required `Copy` and `Clone` for every numeric member. Put the sety
attribute before the derive. Avoid generating a trait twice.

Sety supplies `#[repr(transparent)]` and `#[must_use]` unless you already
provide them. You can supply your own must-use message. Keep configuration
gates on the item so they apply to the complete declaration. Keep the
field present and avoid attributes that change its layout.

```rust
#[sety::quantity(unit = sety::unit::Byte, traits = explicit, format(display = manual))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct UploadBytes(u64);

impl core::fmt::Display for UploadBytes {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "{} bytes uploaded", self.raw())
    }
}

assert_eq!(UploadBytes::new(128).to_string(), "128 bytes uploaded");
```

## Configure formatting

Use one `format(...)` group. Each child can be set independently.

- `display = core` uses [core formatting](formatting.md). Use `raw` for
  bare scalar output or `manual` to supply your own implementation.
  Spans allow `core` and `manual`.
- `debug = named` shows the local name. Choose `manual` to take over
  `Debug`. Omit this key when using `traits = explicit`.
- `numeric = raw` delegates numeric formats to the scalar. `core` keeps
  the usual suffix. `manual` leaves the formats to you. Omit this key
  for spans.

## Which methods stay on the core?

Declared types keep constructors, accessors, constants and named
arithmetic for their kind. A declared span also has `span()` to recover
its typed `Span<P>`. Use `into_core` for products, arbitrary tick changes,
frame changes, duration bridges and rate rescaling. Use `from_core` to
restore a compatible name. [Conversion functions](conversions.md) can
choose a named destination directly.

When adding your own methods, avoid names generated for any overlapping
member. A field spelled through an alias can reserve methods for several
primitive types even though only applicable methods can be called.
For example, a fixed span reserves `to_usize_range` at every width.

## Evolve a public type

An alias shares its underlying type's implementations. A declared type
has its own identity, so replacing one with the other changes callers'
types. Treat a new default scalar, a new unit, a different frame or a
new partner as a public API decision. Review dependent families when
changing a shared set.

Generated methods and trait implementations are also part of the public
API. If you implement a trait yourself, leave that trait disabled in the
declaration. Prefer role-specific method names for your own operations.
For a deliberately smaller interface, use a [handwritten wrapper](generic.md#give-an-existing-type-a-core-representation).

String declarations have separate [trait and storage rules](strings.md).
