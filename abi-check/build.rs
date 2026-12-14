//! Compiles the C side of the ABI check with the target's C compiler.

/// Builds and links `src/layout.c`.
fn main() {
    println!("cargo:rerun-if-changed=src/layout.c");
    cc::Build::new().file("src/layout.c").compile("abi_check");
}
