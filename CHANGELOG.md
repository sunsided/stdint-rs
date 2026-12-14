# Changelog

All notable changes to this project will be documented in this file.
This project uses [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.2.0] - 2026-12-14

[1.2.0]: https://github.com/sunsided/stdint-rs/releases/tag/v1.2.0

### Changed

- Building no longer requires libclang. Common targets (Linux with glibc or musl, Android, Apple,
  Windows, WASI, FreeBSD and OpenBSD) use built-in type widths and need no C compiler for the
  target. Set `STDINT_PROBE=1` to ask the C compiler there too.
- All other targets now require a working C compiler for the target. When cross-compiling, install
  one or select it with `CC_<target>` and `CFLAGS_<target>`.
- On those other targets, the `int_fast*` and `uint_fast*` types can have a different width than in
  1.1.0 if C compilers disagree, for example on bare metal. They now follow the target's C compiler
  instead of libclang. Set the variables above to the compiler and flags that build your C library.
- The crate is now always `no_std`. The `std` feature is kept for compatibility but has no effect.

### Fixed

- Building for targets without `std` no longer requires disabling default features.
- The build now fails if the C headers report a type width that C99 forbids.

### Internal

- Replaced `bindgen` with a C preprocessor probe run through the `cc` crate.
- Enabled Windows builds in CI and added checks for `wasm32-unknown-unknown` and
  `x86_64-unknown-none`.
- Added tests that compare every type's size, alignment and signedness with the C compiler.

## [1.1.0] - 2026-04-12

[1.1.0]: https://github.com/sunsided/stdint-rs/releases/tag/v1.1.0

### Internal

- Upgraded `bindgen` to `0.72.1`.

## [1.0.1] - 2026-04-12

[1.0.1]: https://github.com/sunsided/stdint-rs/releases/tag/v1.0.1

### Added

- Added a pre-commit configuration.

### Fixed

- Fixed documentation and improved the test suite.
- Added a patch toward Windows builds; Windows CI remains disabled for now.

## [1.0.0] - 2024-06-03

[1.0.0]: https://github.com/sunsided/stdint-rs/releases/tag/v1.0.0

### Internal

- Set MSRV to `1.70.0` and Rust Edition to `2021`.
- Added CI/CD integration tests and bumped version to stable `1.0.0`.

## [0.2.0] - 2022-12-27

[0.2.0]: https://github.com/sunsided/stdint-rs/releases/tag/0.2.0

### Added

- Added support for `no_std` environments.

## 0.1.0 - 2022-12-22

### Added

- Initial release providing the default `stdint` and `stdio` types.
