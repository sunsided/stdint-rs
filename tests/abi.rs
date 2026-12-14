//! Compares every exported alias with the type the C compiler uses.

use abi_check::{c_layout, Layout};
use std::mem::{align_of, size_of};

/// Asserts that each listed alias has the same size, alignment and signedness
/// as the C type of the same name.
macro_rules! assert_matches_c {
    ($($ty:ident)+) => {$(
        let rust = Layout {
            size: size_of::<stdint::$ty>(),
            align: align_of::<stdint::$ty>(),
            is_signed: stdint::$ty::MIN != 0,
        };
        assert_eq!(Some(rust), c_layout(stringify!($ty)), "{}", stringify!($ty));
    )+};
}

/// Exact-width types.
#[test]
fn exact_types_match_c() {
    assert_matches_c!(int8_t int16_t int32_t int64_t uint8_t uint16_t uint32_t uint64_t);
}

/// Types resolved by the build-time probe.
#[test]
fn probed_types_match_c() {
    assert_matches_c!(
        int_fast8_t int_fast16_t int_fast32_t int_fast64_t
        uint_fast8_t uint_fast16_t uint_fast32_t uint_fast64_t
        intmax_t uintmax_t
    );
}

/// `least` types, which the crate assumes equal the exact-width types.
#[test]
fn least_types_match_c() {
    assert_matches_c!(
        int_least8_t int_least16_t int_least32_t int_least64_t
        uint_least8_t uint_least16_t uint_least32_t uint_least64_t
    );
}

/// Pointer-sized types, which the crate assumes equal `isize` and `usize`.
#[test]
fn pointer_sized_types_match_c() {
    assert_matches_c!(intptr_t uintptr_t size_t);
}

/// `ssize_t` is POSIX only; Windows headers do not define it.
#[cfg(not(windows))]
#[test]
fn ssize_matches_c() {
    assert_matches_c!(ssize_t);
}
