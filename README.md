# Toolsy
Toolsy is a Windows app for keeping a list of installed programs and installing or upgrading them in one go. It supports winget, Scoop, uv, Chocolatey, Cargo, and custom download URLs.

## Documentation

For a comprehensive guide to using Toolsy, see the [user manual](doc/readme.md).

## Building

To build, you'll need Cargo, as well as CMake and Ninja for building wxDragon. You also need LLVM from [LLVM.org](https://llvm.org/).

```
cargo build --release
```

This generates the executable at `target/release/toolsy.exe`.

### Packaging

```
cargo release
```

This builds the release executable, then creates a portable zip (`toolsy-<arch>.zip`) and an Inno Setup installer (`toolsy_setup-<arch>.exe`) in `target/release`. These names are the ones the updater looks for. [shipfitter](https://github.com/accessware/shipfitter) downloads Inno Setup if it isn't installed.

Toolsy updates itself with [ship-shape](https://github.com/accessware/ship-shape).

Toolsy uses [homeport](https://github.com/accessware/homeport) to decide where its files go. The portable copy keeps `toolsy.toml` beside the executable. The installed copy, which has an `unins000.exe` beside it, uses `%APPDATA%\Toolsy`.

### Toolchains

* Stable Rust, edition 2024 or newer, is required.
* Nightly Rust is only required for formatting with `cargo +nightly fmt`.
* Clippy runs with `clippy::all` denied and `clippy::pedantic` and `clippy::nursery` enabled as warnings. CI treats all warnings as errors.

## Before Committing

Run the formatter before you commit changes:

```
cargo +nightly fmt
```

Set up the repository pre-commit hooks from the repository root:

```
cargo install prek
prek install
```

Run the same checks that CI expects:

```
cargo +nightly fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

## License

This project is licensed under the [MIT License](LICENSE).