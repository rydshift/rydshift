use std::{env, path::PathBuf, process::Command};

/// Bakes the building toolchain's rustdoc JSON directory into the binary, so the
/// stdlib registry reads the `rust-docs-json` component pinned in `rust-toolchain.toml`.
fn main() {
    let rustc = env::var("RUSTC").expect("cargo sets RUSTC for build scripts");
    let output = Command::new(&rustc)
        .args(["--print", "sysroot"])
        .output()
        .unwrap_or_else(|error| panic!("failed to run `{rustc} --print sysroot`: {error}"));
    assert!(
        output.status.success(),
        "`{rustc} --print sysroot` failed: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let sysroot = PathBuf::from(String::from_utf8_lossy(&output.stdout).trim());
    println!(
        "cargo:rustc-env=RYDSHIFT_RUSTDOC_JSON_DIR={}",
        sysroot.join("share/doc/rust/json").display()
    );
    println!("cargo:rerun-if-changed=build.rs");
}
