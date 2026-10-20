//! A build script, which the build compiles for the host and runs as it is: what it hands the
//! crate is read by translated code.

fn main() {
    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rustc-env=FIXTURES_BASE_BUILT=by its build script");
}
