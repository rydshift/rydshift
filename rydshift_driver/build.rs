//! Links the driver against the pinned toolchain's compiler libraries by absolute path, so the
//! binary runs directly and as cargo's rustc wrapper without a library search path.

use std::process::Command;

fn main() {
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let output = match Command::new(&rustc).args(["--print", "sysroot"]).output() {
        Ok(output) if output.status.success() => output,
        Ok(output) => {
            println!(
                "cargo::error=`{rustc} --print sysroot` failed: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            return;
        }
        Err(error) => {
            println!("cargo::error=cannot run `{rustc} --print sysroot`: {error}");
            return;
        }
    };
    let sysroot = String::from_utf8_lossy(&output.stdout).trim().to_string();
    println!("cargo::rustc-link-arg=-Wl,-rpath,{sysroot}/lib");
    println!("cargo::rerun-if-env-changed=RUSTC");
}
