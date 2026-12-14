## stdint

Provides C99 integer types such as `uint_fast16_t`, `uint_least16_t` etc. for interfacing with
C libraries that use them in both standard and `no_std` environments. Inspired by Vojtech Kral's [C99](https://github.com/vojtechkral/rust-c99) crate.

Add the dependency to your `Cargo.toml` file:

```toml
[dependencies]
stdint = "1"
```

The crate is always `no_std`, so this works in both environments. The `std` feature has no
effect and only exists for compatibility.

### C compiler requirement

The widths of the `*_fast*` types are built in for targets whose C library fixes them. These need
no C compiler for the target:

| Targets                               | `fast8` | `fast16` | `fast32` |
|---------------------------------------|---------|----------|----------|
| Linux with glibc and Android, 64-bit  | 8       | 64       | 64       |
| Linux with glibc and Android, 32-bit  | 8       | 32       | 32       |
| Linux with musl, Windows (MSVC), WASI | 8       | 32       | 32       |
| Apple, Windows (GNU)                  | 8       | 16       | 32       |
| FreeBSD, OpenBSD                      | 32      | 32       | 32       |

All other targets, such as bare-metal ones, UEFI, `wasm32-unknown-unknown` and Emscripten, need a
working C compiler for the *target*. It is found by the [`cc`](https://docs.rs/cc) crate.

**There, use the same compiler and flags that build your C library.** Compilers can disagree about
the `*_fast*` types on the same target, and a mismatch is not detected: it silently breaks the ABI.
For example, the host GCC on `x86_64` Linux reports a 64-bit `int_fast16_t` for
`x86_64-unknown-uefi`, while freestanding Clang uses 16 bits. Select the compiler through
environment variables:

```shell
$ export CC_x86_64_unknown_uefi=clang
$ export CFLAGS_x86_64_unknown_uefi=-ffreestanding
$ cargo build --target x86_64-unknown-uefi
```

Set `STDINT_PROBE=1` to ask the C compiler on the built-in targets too. Any value has this effect,
even `0`; unset the variable to use the built-in widths. The probe is needed if your C library
does not use the platform's headers, for example because it is built with `-ffreestanding`.

For WebAssembly, only the WASI targets are built in. `wasm32-unknown-unknown` has no C library of its
own, and Emscripten has changed these types between versions.

### Type widths

Note that the platform-dependent aliases (the `*_fast*` family and `intmax_t`/`uintmax_t`)
are resolved at build time, so their exact underlying type depends on the target. For example, [docs.rs](https://docs.rs/stdint/latest/stdint/type.int_fast16_t.html)
builds on `x86_64` Linux, where `int_fast16_t` resolves to a 64-bit integer; on a target such as
`x86_64-unknown-linux-musl` the same alias is 32 bits wide.

The actual guarantees are:

```rust
#[test]
fn int16() {
    assert_eq!(size_of::<int16_t>(), 2);
    assert!(size_of::<int_least16_t>() >= 2);
    assert!(size_of::<int_fast16_t>() >= 2);

    assert_eq!(size_of::<uint16_t>(), 2);
    assert!(size_of::<uint_least16_t>() >= 2);
    assert!(size_of::<uint_fast16_t>() >= 2);
}
```

### Types of defined sizes

| N    | Exact size (N bits)   | Smallest type with at least N bits | Fastest type with at least N bits |
|------|-----------------------|------------------------------------|-----------------------------------|
| `8`  | `int8_t`, `uint8_t`   | `int_least8_t`, `uint_least8_t`    | `int_fast8_t`, `uint_fast8_t`     |
| `16` | `int16_t`, `uint16_t` | `int_least16_t`, `uint_least16_t`  | `int_fast16_t`, `uint_fast16_t`   |
| `32` | `int32_t`, `uint32_t` | `int_least32_t`, `uint_least32_t`  | `int_fast32_t`, `uint_fast32_t`   |
| `64` | `int64_t`, `uint64_t` | `int_least64_t`, `uint_least64_t`  | `int_fast64_t`, `uint_fast64_t`   |

### Special types

| Type                    | Purpose                         |
|-------------------------|---------------------------------|
| `intptr_t`, `uintptr_t` | Type capable of holding `*void` |
| `intmax_t`, `uintmax_t` | Largest integer type available  |

### Constants

According `MIN` and `MAX` constants defined in `stdint.h` are exposed through
the `consts` module such as `INT_FAST16_MIN` and `INT_FAST16_MAX`. Due to Rust's type system,
these value are identical to `int_fast16_t::MIN` and `int_fast16_t::MAX`.
