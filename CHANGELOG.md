# Changelog

## 0.1.0 (unreleased)

The first release introduces semantic types for Rust 1.96 and newer.
The default build uses `no_std` and needs no allocator. Start with the
[quick start](https://pveierland.github.io/sety/) or the
[tour](https://pveierland.github.io/sety/tour.html).

### Values and units

- Declare quantities, positions, half-open spans and rates. A byte count and
  a file offset can share the same scalar layout while remaining distinct types.
- Define units, frames and prefixes alongside the built-in catalog. Combine
  units with products, quotients, powers and exact scale factors. Equivalent
  expressions resolve to the same Rust type.
- Choose one scalar or a family of representations. Related declarations
  can inherit the same selection or share a named `type_set!`.
- Convert between units and widths, choose a rounding mode when needed and
  format values with symbols or explicit labels.

### Data access

- Index slices with typed positions. Borrow windows that keep their original
  coordinates and traverse spans without converting every endpoint to `usize`.
- Borrow text and byte strings as distinct types. Add a validator to check
  contents when a value enters the domain.

### Optional features

- `alloc` adds owned index tables and string storage.
- `atomic` adds atomic operations on targets with matching native widths.
- `serde` adds serialization, checked deserialization and field adapters.
- `zerocopy-0_8` adds native byte access for eligible core types.

Add `sety` as the dependency. It selects the matching `sety-macros` release.

## Compatibility

The two crates share a version and ship together. During the `0.1` series,
patch releases may add compatible features and fixes. Breaking changes
move to `0.2.0` or a later minor series. Release notes will identify
breaking changes and explain how to migrate.

Rust 1.96 is the minimum supported version throughout the `0.1` series.
Raising that minimum follows the same policy as a breaking API change.
The stable API includes documented declarations, their generated interfaces
and the documented feature names. Internal macro support paths and the
experimental `sety_nightly` configuration can change between releases.
