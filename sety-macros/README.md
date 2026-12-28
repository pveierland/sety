# sety-macros

This crate implements the declarations, type sets and unit expressions in
[sety](https://crates.io/crates/sety). Add `sety` to your project to use them.

```sh
cargo add sety
```

Cargo builds `sety-macros` on the compiler host. The `sety` crate selects the
matching version and exposes the macros through paths such as `#[sety::quantity]`.

See the [quick start](https://pveierland.github.io/sety/) for a working example
and the [declaration guide](https://pveierland.github.io/sety/declarations.html)
for the attributes that connect related types.

Licensed under MIT or Apache-2.0, at your option.
