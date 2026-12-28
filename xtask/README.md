# Development commands

Run `cargo xtask --help` from the repository root. The [Cargo alias](../.cargo/config.toml) compiles this tool on first use. Its separate workspace and lockfile keep its dependencies out of the library build. Run the library tests with `cargo test --locked --workspace --no-default-features` and `cargo test --locked --workspace --all-features`.

The runner lives in [src](src). Its [fixtures](fixtures) are the Rust programs it compiles, runs or inspects. The storage client has its own Cargo workspace so its third-party dependencies stay separate from sety.

The library workspace has two packages. [sety](../sety) exposes the public API and [sety-macros](../sety-macros) expands declarations, type sets and unit expressions on the build host. See the [changelog and compatibility policy](../CHANGELOG.md) for the release series and minimum Rust version.

## Choose a check

| Command | What it verifies |
| --- | --- |
| `cargo xtask check packages` | The release versions, exact macro dependency, registry, license, docs.rs features and files in each package. |
| `cargo xtask check isolated` | The minimal library build uses `sety-macros` as its sole procedural macro crate. The isolated `no_std` core builds and runs its tests with only `typenum` available. |
| `cargo xtask check clients` | Downstream clients, diagnostics, signatures, scale checks, constant conversions and README examples. |
| `cargo xtask check storage` | The [storage client](fixtures/storage-client), allocation counts in release mode and Clippy checks for all client targets. |
| `cargo xtask check features` | All 16 combinations of the four optional features in separate Cargo invocations. |
| `cargo xtask check selections --smoke` | A quick sample of representation sets and families. Omit `--smoke` for all 16,383 sets and 192 families. Use `--jobs N` to change the number of compiler processes from two. |
| `cargo xtask check assembly` | Instructions and calls compared with primitive operations on x86-64 Linux with Rust 1.96.0. |
| `cargo xtask check wasm` | The 32-bit conversion and indexing fixtures at three optimization levels. Requires Node.js and the `wasm32-unknown-unknown` target. |
| `cargo xtask book` | The [book](../book/SUMMARY.md), including rendered links, anchors, navigation, and examples grouped by enabled features. Requires mdBook 0.5.4. |

`cargo xtask ci` groups the pinned Linux checks for the catalog, isolated core, clients, assembly, exhaustive selections, Wasm and storage. It also runs the normalization workloads and short consumer and runtime benchmarks.

On x86-64 Linux with Node.js, GNU `size` and rustup installed, run the suite with the pinned toolchain.

```sh
rustup toolchain install 1.96.0 --profile minimal --component clippy --target wasm32-unknown-unknown
cargo +1.96.0 xtask ci
```

The [workflow](../.github/workflows/check.yml) runs the book, feature matrix, ordinary Cargo checks, formatting and nightly jobs separately.

## Preview and check the book

Use mdBook 0.5.4. The Nix development shell includes [mdBook](https://rust-lang.github.io/mdBook/). Run `mdbook serve --open` to preview changes or `mdbook build` to produce `target/book/index.html`.

Run `cargo xtask book` to build the guide in `target/book` and check its navigation, links and Rust examples. Each chapter starts with the default features. A comment such as `<!-- test-features: alloc -->` selects the features for the examples that follow it in that chapter.

On pushes to `main` in `pveierland/sety`, the [workflow](../.github/workflows/check.yml) publishes that same directory to [GitHub Pages](https://pveierland.github.io/sety/) once the book checks pass. Pull requests run the checks without publishing.

## Check a release

Review the [compatibility policy](../CHANGELOG.md#compatibility) and update
the release notes. Change `workspace.package.version` in the root manifest
and the exact `sety-macros` dependency in [sety/Cargo.toml](../sety/Cargo.toml)
together. Refresh the workspace and storage client lockfiles with
`cargo check --workspace` and `cargo check --manifest-path xtask/fixtures/storage-client/Cargo.toml`.
Review both lockfile diffs.

Run these checks from a clean revision with Rust 1.96. Cargo builds both
packages in dependency order, including the matching procedural macros.
The dry runs contact crates.io and skip the upload.

```sh
cargo xtask check packages
cargo publish --workspace --locked --dry-run
cargo publish --workspace --locked --dry-run --all-features
```

Inspect individual file lists with `cargo package --locked --list -p sety`
and `cargo package --locked --list -p sety-macros`. The library packages
the root README. The macro crate has its own [README](../sety-macros/README.md).
Use absolute links to the published guide in both.

The [packages job](../.github/workflows/check.yml) also checks the three
lockfiles with [cargo-audit](https://github.com/rustsec/rustsec/tree/main/cargo-audit).
The first invocation refreshes the advisory database.

```sh
cargo audit --file Cargo.lock
cargo audit --no-fetch --file xtask/Cargo.lock
cargo audit --no-fetch --file xtask/fixtures/storage-client/Cargo.lock
```

Review the generated API with `cargo doc --locked --workspace --all-features --no-deps`.
The nightly documentation job also enables `--cfg docsrs` to check feature labels.
Review generated declarations and the [downstream fixtures](fixtures/clients)
when changing the public API. After the first release, compare with the last
published version using [cargo-semver-checks](https://github.com/obi1kenobi/cargo-semver-checks).
Macro expansion and behavior still need direct tests.

## Update the unit catalog

Change the factor, unit or prefix inputs in [catalog.rs](src/catalog.rs). Run `cargo xtask codegen` and review the [generated declarations](../sety/src/core/markers/catalog_generated.rs). Commit them alongside the generator. The library ships ready to compile.

`cargo xtask codegen --check` compares the generated bytes without writing files. Both modes also compare the [host](../sety-macros/src/units/prime.rs) and [target](../sety/src/core/markers/prime.rs) primality implementations. Handwritten symbol resolution lives in the library’s [catalog module](../sety/src/core/markers/catalog.rs).

## Extend a diagnostic fixture

In [the downstream client fixtures](fixtures/clients), the code before the first `// reject:` line must compile on its own. Each block after a marker is appended to that same valid code and checked separately. List all required diagnostic fragments on the marker line, separated by ` | `. For example, the [unit cases](fixtures/clients/units.rs) check that an ordering collision identifies both owners.

## Benchmarks

In GitHub Actions, open [Benchmarks](https://github.com/pveierland/sety/actions/workflows/benchmarks.yml), select **Run workflow**, and choose a branch and sample count. The [workflow](../.github/workflows/benchmarks.yml) runs on demand. Each successful run shows a summary and offers a `sety-benchmarks-<commit>` artifact for 14 days. The regular [checks](../.github/workflows/check.yml) still test the benchmark fixtures on pushes and pull requests.

To collect the same report locally, use x86-64 Linux with Node.js, GNU `size`, `lscpu` and the Rust toolchain above.

```sh
cargo +1.96.0 xtask bench report --samples 3
```

Open `target/benchmarks/summary.md` for the medians. A successful run replaces the local report. Copy it elsewhere before comparing revisions. The directory is ignored by version control.

| File | What it measures |
| --- | --- |
| `environment.txt` | Tool versions, CPU, sample count and the commit in CI |
| `build-1.jsonl` and `build-4.jsonl` | Cold Cargo checks with one and four jobs, including host dependencies |
| `consumer.jsonl` | Clean and incremental checks of a [mixed client](fixtures/benchmarks/consumer.rs), including a method edit and a declaration edit |
| `declarations.jsonl` | Compile time and metadata size as the number of declarations grows |
| `families.txt` | The cost of different representation sets, conversions and operator choices |
| `normalization.jsonl` | Balanced and sequential unit products, cancellation and invalid expressions |
| `runtime.jsonl` | Native timings, primitive controls and executable text size at optimization levels `0`, `3` and `s` |
| `assembly.txt` and `wasm.jsonl` | Native instruction and call counts, Wasm module and code sizes, and 32-bit boundary checks |

Use a single sample to check that the suite runs. Run benchmarks separately from builds and tests. Concurrent Cargo invocations can replace the library under test if they share a target directory. For comparisons, match the compiler, hardware, load and sample count. Hosted runners can vary between runs. Timing differences alone do not fail a job. The checks enforce assembly budgets, compilation results and runtime checksums.

### Individual measurements

Run `cargo xtask bench --help` to list the suites. Redirect stdout to save individual measurements. The build benchmark accepts a workspace as its baseline and alternates the order of the two builds between samples.

```sh
cargo xtask bench build --baseline "$PREVIOUS" --jobs 4
cargo xtask bench consumer --samples 5
cargo xtask bench declarations --kinds quantity position --counts 1 10 100
cargo xtask bench families
cargo xtask bench normalization
cargo xtask bench runtime
```

The `families` baseline must accept the current declaration syntax. The `consumer` and `declarations` baselines use the older pre-v7 syntax. For these three commands, build the appropriate baseline with `cargo build --locked -p sety --features alloc,atomic` in that workspace, enabling its declaration macros if optional. Pass `--baseline <path-to-libsety.rlib>` and keep the adjacent `deps` directory.

## Test the development tool

```sh
cargo test --locked --manifest-path xtask/Cargo.toml
cargo clippy --locked --manifest-path xtask/Cargo.toml --all-targets -- -D warnings
```
