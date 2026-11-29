Wrapper around [Servo](https://github.com/servo/servo) for HTML rendering
in [CS16Client](https://github.com/FWGS/CS16Client). The C++ client loads a
compiled `cdylib` built from the Rust crate in `rust/`.

## Requirements

- CMake ≥ 3.10 (for the C++ client build)
- Rust toolchain (stable, edition 2021+; install via `rustup`)

## Build

```bash
# release
cargo build --release --target <target-triple>

# debug (includes debuginfo symbols by default)
cargo build --target <target-triple>
```

Example target triple for Linux x86_64:

```bash
cargo build --release --target x86_64-unknown-linux-gnu
```

## Artifacts

```
rust/target/<target-triple>/release/libcswebservo.so    # Linux
rust/target/<target-triple>/release/libcswebservo.dylib # macOS
rust/target/<target-triple>/release/cswebservo.dll      # Windows
```

(debug builds use `debug/` instead of `release/`.)

## Layout

```
include/        C headers for the client
rust/           Rust crate `csweb` (cdylib)
CMakeLists.txt
```