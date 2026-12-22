//! The toolchain the driver is a driver of: a nightly with the compiler's own crates, which
//! rustup installs where it is missing. A stable toolchain runs the launcher, and nothing else.

use std::path::PathBuf;
use std::process::{Command, Output};

/// The nightly the driver is built against, as `rust-toolchain.toml` pins it.
pub(crate) const CHANNEL: &str = "nightly-2026-10-23";

/// What the driver needs of the toolchain beyond a compiler: the compiler's own crates, the
/// standard library's source, which an island compiles, and the tools it links with.
pub(crate) const COMPONENTS: [&str; 3] = ["rustc-dev", "rust-src", "llvm-tools"];

/// A run of rustup that must succeed, with what it printed when it did not.
fn rustup(arguments: &[&str]) -> Result<Output, String> {
    let output = Command::new("rustup")
        .args(arguments)
        .output()
        .map_err(|error| {
            format!("rydshift: cannot run rustup, which installs the driver's toolchain: {error}")
        })?;
    if output.status.success() {
        Ok(output)
    } else {
        Err(format!(
            "rydshift: `rustup {}` failed: {}",
            arguments.join(" "),
            String::from_utf8_lossy(&output.stderr)
        ))
    }
}

/// Whether rustup lists `component` among `installed`, which names a component with its host.
fn has(installed: &str, component: &str) -> bool {
    installed.lines().any(|line| {
        line == component
            || line
                .strip_prefix(component)
                .is_some_and(|host| host.starts_with('-'))
    })
}

/// Fast filesystem probe for the pinned toolchain and its three required components, avoiding two
/// synchronous `rustup` subprocess spawns on every invocation when already installed.
fn installed_sysroot() -> Option<PathBuf> {
    let rustup_home = std::env::var_os("RUSTUP_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::home_dir().map(|home| home.join(".rustup")))?;
    let toolchains = rustup_home.join("toolchains");
    let prefix = format!("{CHANNEL}-");
    let mut matched: Option<(PathBuf, String)> = None;
    for entry in std::fs::read_dir(&toolchains).ok()?.flatten() {
        let name = entry.file_name();
        let name = name.to_str()?;
        let Some(host) = name.strip_prefix(&prefix) else {
            continue;
        };
        if matched.is_some() {
            // Multiple host toolchains match; let rustup disambiguate.
            return None;
        }
        matched = Some((entry.path(), host.to_owned()));
    }
    let (sysroot, host) = matched?;
    let exe = std::env::consts::EXE_SUFFIX;
    if !sysroot.join("bin").join(format!("rustc{exe}")).is_file() {
        return None;
    }
    if !sysroot.join("lib/rustlib/src/rust/library").is_dir() {
        return None;
    }
    if !sysroot
        .join("lib/rustlib")
        .join(&host)
        .join("bin")
        .join(format!("llvm-ar{exe}"))
        .is_file()
    {
        return None;
    }
    let has_rustc_dev = std::fs::read_dir(sysroot.join("lib/rustlib").join(&host).join("lib"))
        .ok()?
        .flatten()
        .any(|entry| {
            entry.file_name().to_str().is_some_and(|name| {
                name.starts_with("librustc_driver") || name.starts_with("rustc_driver")
            })
        });
    has_rustc_dev.then_some(sysroot)
}

/// Installs the toolchain and each component it lacks, and gives its sysroot.
pub(crate) fn ensure() -> Result<PathBuf, String> {
    if let Some(sysroot) = installed_sysroot() {
        return Ok(sysroot);
    }
    let listed = Command::new("rustup")
        .args(["component", "list", "--installed", "--toolchain", CHANNEL])
        .output()
        .map_err(|error| {
            format!("rydshift: cannot run rustup, which installs the driver's toolchain: {error}")
        })?;
    if listed.status.success() {
        let installed = String::from_utf8_lossy(&listed.stdout);
        for component in COMPONENTS
            .iter()
            .filter(|component| !has(&installed, component))
        {
            rustup(&["component", "add", "--toolchain", CHANNEL, component])?;
        }
    } else {
        eprintln!("note: installing {CHANNEL}, which the rydshift driver is built against");
        let mut install = vec!["toolchain", "install", CHANNEL, "--profile", "minimal"];
        for component in COMPONENTS {
            install.extend(["--component", component]);
        }
        rustup(&install)?;
    }
    let printed = rustup(&["run", CHANNEL, "rustc", "--print", "sysroot"])?;
    Ok(PathBuf::from(
        String::from_utf8_lossy(&printed.stdout).trim(),
    ))
}

#[cfg(test)]
mod tests {
    use super::{CHANNEL, COMPONENTS, has};

    /// The pin is the repository's: the driver is built with what `rust-toolchain.toml` says.
    #[test]
    fn the_pin_is_the_repository_s() -> Result<(), String> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../rust-toolchain.toml");
        let text = std::fs::read_to_string(&path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        let written: toml::Table = text
            .parse()
            .map_err(|error: toml::de::Error| error.to_string())?;
        let toolchain = written
            .get("toolchain")
            .and_then(toml::Value::as_table)
            .ok_or("no [toolchain]")?;
        assert_eq!(
            toolchain.get("channel").and_then(toml::Value::as_str),
            Some(CHANNEL)
        );
        let components: Vec<&str> = toolchain
            .get("components")
            .and_then(toml::Value::as_array)
            .ok_or("no components")?
            .iter()
            .filter_map(toml::Value::as_str)
            .collect();
        for component in COMPONENTS {
            assert!(components.contains(&component), "{component} is not pinned");
        }
        Ok(())
    }

    #[test]
    fn a_component_is_listed_with_or_without_its_host() {
        let installed = "rust-src\nrustc-dev-x86_64-apple-darwin\nrustc-x86_64-apple-darwin\n";
        assert!(has(installed, "rust-src"));
        assert!(has(installed, "rustc-dev"));
        assert!(!has(installed, "llvm-tools"));
        // A longer name is another component.
        assert!(!has("rustc-devtools-x86_64-apple-darwin", "rustc-dev"));
    }
}
