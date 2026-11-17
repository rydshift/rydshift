//! The machines a native island is compiled for: the one the program is built on, a Mac or a
//! Linux machine, on x86_64 or aarch64. What differs between them is how a C symbol is spelled
//! in the object format, and which libraries of the system rustc links a static library with.

use rydshift_ir::backend::{CrateType, IslandArtifact, IslandTarget};

/// A machine a native island is compiled for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Native {
    MacX86,
    MacArm,
    LinuxX86,
    LinuxArm,
}

impl Native {
    /// The machine the program is built on, where it hosts islands.
    pub(crate) fn host() -> Result<Native, String> {
        match (std::env::consts::OS, std::env::consts::ARCH) {
            ("macos", "x86_64") => Ok(Native::MacX86),
            ("macos", "aarch64") => Ok(Native::MacArm),
            ("linux", "x86_64") => Ok(Native::LinuxX86),
            ("linux", "aarch64") => Ok(Native::LinuxArm),
            (os, arch) => Err(format!(
                "rydshift: the Swift back end hosts islands on macOS and Linux on x86_64 and aarch64, and this is {os} on {arch}"
            )),
        }
    }

    /// The machine rustc's `triple` names, where it is one.
    pub(crate) fn of_triple(triple: &str) -> Option<Native> {
        [
            Native::MacX86,
            Native::MacArm,
            Native::LinuxX86,
            Native::LinuxArm,
        ]
        .into_iter()
        .find(|native| native.triple() == triple)
    }

    /// The target rustc compiles for it.
    pub(crate) fn triple(self) -> &'static str {
        match self {
            Native::MacX86 => "x86_64-apple-darwin",
            Native::MacArm => "aarch64-apple-darwin",
            Native::LinuxX86 => "x86_64-unknown-linux-gnu",
            Native::LinuxArm => "aarch64-unknown-linux-gnu",
        }
    }

    /// What its object format puts before a C name in a symbol: Mach-O an underscore, ELF
    /// nothing.
    pub(crate) fn symbol_prefix(self) -> &'static str {
        match self {
            Native::MacX86 | Native::MacArm => "_",
            Native::LinuxX86 | Native::LinuxArm => "",
        }
    }

    /// The libraries of the system rustc links a static library of its target with, in its
    /// order, as `--print native-static-libs` names them.
    pub(crate) fn libraries(self) -> &'static [&'static str] {
        match self {
            Native::MacX86 | Native::MacArm => &["System", "c", "m"],
            Native::LinuxX86 | Native::LinuxArm => {
                &["gcc_s", "util", "rt", "pthread", "m", "dl", "c"]
            }
        }
    }

    /// Its island: a static library, a binary's too, which the Swift program links and whose
    /// standard library is the target's own, which unwinds.
    pub(crate) fn target(self) -> IslandTarget {
        let archive = IslandArtifact {
            crate_type: Some(CrateType::Staticlib),
            flags: Vec::new(),
            prefix: "lib".to_owned(),
            suffix: ".a".to_owned(),
        };
        IslandTarget {
            triple: self.triple().to_owned(),
            pointer_width: 64,
            widens: None,
            build_std: false,
            library: archive.clone(),
            binary: archive,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::process::Command;

    use super::Native;

    /// The libraries the host's rustc names for a static library are those the island's module
    /// links.
    #[test]
    fn the_libraries_linked_are_those_rustc_names() -> Result<(), String> {
        let Ok(native) = Native::host() else {
            return Ok(());
        };
        let directory =
            std::env::temp_dir().join(format!("rydshift-native-libraries-{}", std::process::id()));
        std::fs::create_dir_all(&directory)
            .map_err(|error| format!("cannot make {}: {error}", directory.display()))?;
        let source = directory.join("empty.rs");
        std::fs::write(&source, "pub fn kept() {}\n")
            .map_err(|error| format!("cannot write {}: {error}", source.display()))?;
        let output = Command::new("rustc")
            .args(["--crate-type", "staticlib", "--print", "native-static-libs"])
            .args(["--target", native.triple()])
            .arg(&source)
            .arg("--out-dir")
            .arg(&directory)
            .output()
            .map_err(|error| format!("cannot run rustc: {error}"))?;
        let removed = std::fs::remove_dir_all(&directory);
        assert!(output.status.success(), "rustc failed: {output:?}");
        assert!(removed.is_ok(), "cannot remove {}", directory.display());
        let printed = String::from_utf8_lossy(&output.stderr);
        let named: Vec<&str> = printed
            .lines()
            .find_map(|line| line.strip_prefix("note: native-static-libs: "))
            .ok_or_else(|| format!("rustc named no libraries: {printed}"))?
            .split_whitespace()
            .filter_map(|flag| flag.strip_prefix("-l"))
            .collect();
        assert_eq!(named, native.libraries());
        Ok(())
    }

    #[test]
    fn each_machine_is_found_by_its_triple() {
        for native in [
            Native::MacX86,
            Native::MacArm,
            Native::LinuxX86,
            Native::LinuxArm,
        ] {
            assert_eq!(Native::of_triple(native.triple()), Some(native));
        }
        assert_eq!(Native::of_triple("wasm32-wasip1"), None);
    }
}
