//! The toolchain rydshift is a driver of. Every cargo run of a build uses its cargo and its
//! rustc, wherever the build was started: a crate analysed by one compiler cannot read what
//! another compiled, and an island is built with flags only that nightly takes.

use std::path::{Path, PathBuf};
use std::process::Command as Process;

use rustc_session::config::Sysroot;

pub(super) struct Toolchain {
    cargo: PathBuf,
    rustc: PathBuf,
    sysroot: PathBuf,
}

impl Toolchain {
    /// The toolchain of the compiler this program links.
    pub(super) fn linked() -> Result<Toolchain, String> {
        Toolchain::at(&Sysroot::new(None).default)
    }

    fn at(sysroot: &Path) -> Result<Toolchain, String> {
        let binary = |name: &str| {
            let path = sysroot
                .join("bin")
                .join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
            if path.is_file() {
                Ok(path)
            } else {
                Err(format!(
                    "rydshift: the toolchain rydshift is built with, at {}, has no {name}",
                    sysroot.display()
                ))
            }
        };
        Ok(Toolchain {
            cargo: binary("cargo")?,
            rustc: binary("rustc")?,
            sysroot: sysroot.to_path_buf(),
        })
    }

    /// Where the toolchain's standard library is.
    pub(super) fn sysroot(&self) -> &Path {
        &self.sysroot
    }

    /// The source of the toolchain's standard library, which `rust-src` installs.
    pub(super) fn library(&self) -> PathBuf {
        self.sysroot
            .join("lib")
            .join("rustlib")
            .join("src")
            .join("rust")
            .join("library")
    }

    /// The toolchain's cargo, which compiles with the toolchain's rustc.
    pub(super) fn cargo(&self) -> Process {
        let mut cargo = Process::new(&self.cargo);
        cargo.env("RUSTC", &self.rustc);
        cargo
    }
}

#[cfg(test)]
mod tests {
    use super::Toolchain;

    #[test]
    fn the_linked_toolchain_has_a_cargo_and_a_rustc() {
        assert!(Toolchain::linked().is_ok());
        let missing = std::env::temp_dir().join("rydshift-no-toolchain");
        assert!(Toolchain::at(&missing).is_err_and(|message| message.contains("has no cargo")));
    }
}
