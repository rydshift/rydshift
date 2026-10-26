//! The Swift toolchain the output is compiled with, and the runtime built for it.

use std::path::{Path, PathBuf};
use std::process::Command;

use super::SUPPORT;

/// The oldest Swift the output compiles with: typed throws and `Int128` are Swift 6's.
const OLDEST: (u32, u32) = (6, 0);

/// The runtime's package, under the root.
const RUNTIME_PACKAGE: &str = "mirror/swift";

/// What a command printed, for an error.
fn printed(output: &std::process::Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

/// The major and minor version of `text`, which `swiftc --version` printed.
fn version(text: &str) -> Option<(u32, u32)> {
    let after = text.split("Swift version ").nth(1)?;
    let mut parts = after
        .split(|character: char| !character.is_ascii_digit())
        .filter(|part| !part.is_empty());
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next()?.parse().ok()?;
    Some((major, minor))
}

/// Refuses a `swiftc` older than the output needs.
pub(super) fn require_swift() -> Result<(), String> {
    let output = Command::new("swiftc")
        .arg("--version")
        .output()
        .map_err(|error| format!("cannot run swiftc: {error}"))?;
    let text = printed(&output);
    let found =
        version(&text).ok_or_else(|| format!("cannot read the version of swiftc: {text}"))?;
    if found < OLDEST {
        return Err(format!(
            "swiftc {}.{} is older than Swift {}.{}, which the output needs",
            found.0, found.1, OLDEST.0, OLDEST.1
        ));
    }
    Ok(())
}

/// Where the runtime is built, under the root.
fn runtime_build(root: &Path) -> PathBuf {
    root.join(SUPPORT).join("runtime")
}

/// The directory of the runtime's library, and of its module.
pub(super) fn runtime(root: &Path) -> (PathBuf, PathBuf) {
    let release = runtime_build(root).join("release");
    let modules = release.join("Modules");
    (release, modules)
}

/// Builds the runtime, optimized, as every program compiled from the output links it.
pub(super) fn build_runtime(root: &Path) -> Result<(), String> {
    let output = Command::new("swift")
        .args(["build", "-c", "release", "--product", "RydshiftMirror"])
        .arg("--package-path")
        .arg(root.join(RUNTIME_PACKAGE))
        .arg("--scratch-path")
        .arg(runtime_build(root))
        .output()
        .map_err(|error| format!("cannot run swift build: {error}"))?;
    if !output.status.success() {
        return Err(format!("the runtime did not build\n{}", printed(&output)));
    }
    Ok(())
}

/// `swiftc`, optimizing a whole module at once, against the runtime.
pub(super) fn swiftc(root: &Path) -> Command {
    let (library, modules) = runtime(root);
    let mut command = Command::new("swiftc");
    command
        .args(["-O", "-wmo", "-swift-version", "6"])
        .arg("-I")
        .arg(modules)
        .arg("-L")
        .arg(library);
    command
}

#[cfg(test)]
mod tests {
    use super::version;

    #[test]
    fn the_version_is_read_from_what_swiftc_prints() {
        assert_eq!(
            version(
                "swift-driver version: 1.148.6 Apple Swift version 6.3.2 (swiftlang-6.3.2.1.108)"
            ),
            Some((6, 3))
        );
        assert_eq!(
            version("Swift version 6.0 (swift-6.0-RELEASE)"),
            Some((6, 0))
        );
        assert_eq!(version("no version here"), None);
    }
}
