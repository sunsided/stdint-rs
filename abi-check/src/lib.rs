//! Test helper that reports how the target's C compiler lays out the C99
//! integer types, so that tests can compare the `stdint` aliases against it.

use std::ffi::{c_char, c_int, CString};

extern "C" {
    /// Looks up `name` in the table in `src/layout.c`. Returns 1 and writes the
    /// outputs if the type is known, 0 otherwise.
    fn abi_check_layout(
        name: *const c_char,
        size: *mut usize,
        align: *mut usize,
        is_signed: *mut c_int,
    ) -> c_int;
}

/// Properties of an integer type that must match across the FFI boundary.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Layout {
    /// Size in bytes.
    pub size: usize,
    /// Alignment in bytes.
    pub align: usize,
    /// Whether the type can represent negative values.
    pub is_signed: bool,
}

/// Returns the C compiler's layout of the type called `name`, or `None` if
/// `src/layout.c` does not list it.
///
/// # Panics
///
/// Panics if `name` contains a NUL byte.
#[must_use]
pub fn c_layout(name: &str) -> Option<Layout> {
    let name = CString::new(name).expect("type names contain no NUL byte");
    let (mut size, mut align, mut is_signed) = (0, 0, 0);

    // SAFETY: `name` is NUL-terminated and, like the three outputs, valid for
    // the whole call. The C function keeps none of the pointers.
    let found = unsafe { abi_check_layout(name.as_ptr(), &mut size, &mut align, &mut is_signed) };

    (found != 0).then_some(Layout {
        size,
        align,
        is_signed: is_signed != 0,
    })
}
