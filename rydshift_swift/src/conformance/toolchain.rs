//! The Swift toolchain the output is compiled with, and the runtime built for it.

use std::path::{Path, PathBuf};
use std::process::Command;

use super::SUPPORT;

/// The oldest Swift the output is held to: the conformance suite runs on it, and nothing older
/// is tested.
const OLDEST: (u32, u32) = (6, 4);

/// The runtime's package, under the root.
const RUNTIME_PACKAGE: &str = "mirror/swift";

/// What a command printed, for an error.
pub(super) fn printed(output: &std::process::Output) -> String {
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

/// `swift build` of the runtime's release build, as `build_runtime` builds it.
fn swift_build(root: &Path) -> Command {
    let mut command = Command::new("swift");
    command
        .args(["build", "-c", "release"])
        .arg("--package-path")
        .arg(root.join(RUNTIME_PACKAGE))
        .arg("--scratch-path")
        .arg(runtime_build(root));
    command
}

/// The directory of the runtime's library and module, as SwiftPM lays out its build.
pub(super) fn runtime(root: &Path) -> Result<PathBuf, String> {
    let output = swift_build(root)
        .arg("--show-bin-path")
        .output()
        .map_err(|error| format!("cannot run swift build: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "cannot find where the runtime is built\n{}",
            printed(&output)
        ));
    }
    let text = String::from_utf8(output.stdout)
        .map_err(|error| format!("swift build named no path: {error}"))?;
    Ok(PathBuf::from(text.trim()))
}

/// Builds the runtime, optimized, as every program compiled from the output links it.
pub(super) fn build_runtime(root: &Path) -> Result<(), String> {
    for product in ["RydshiftMirror", "RydshiftApple"] {
        let output = swift_build(root)
            .args(["--product", product])
            .output()
            .map_err(|error| format!("cannot run swift build: {error}"))?;
        if !output.status.success() {
            return Err(format!("{product} did not build\n{}", printed(&output)));
        }
    }
    Ok(())
}

/// `swiftc`, optimizing a whole module at once, against the runtime built in `runtime`, for this
/// Mac at the oldest version of macOS `deployment` the build runs on. Each diagnostic is named,
/// which the check tells the warnings it allows from the rest by.
/// How many threads the machine runs, as swiftc's options take it; none where it cannot say, and
/// swiftc then runs on one.
pub(super) fn threads() -> Option<String> {
    match std::thread::available_parallelism() {
        Ok(threads) => Some(threads.to_string()),
        Err(error) => {
            eprintln!(
                "rydshift: cannot read how many threads this machine runs ({error}), so swiftc compiles on one"
            );
            None
        }
    }
}

pub(super) fn swiftc(runtime: &Path, deployment: &str) -> Command {
    let mut command = Command::new("swiftc");
    // A whole-module build runs LLVM on one thread unless told how many: the same code, split
    // across the machine's cores.
    if let Some(threads) = threads() {
        command.args(["-num-threads", &threads]);
    }
    command
        .args(["-O", "-wmo", "-swift-version", "6"])
        .args([
            "-target",
            &format!(
                "{}-apple-macos{deployment}",
                super::platform::architecture()
            ),
        ])
        .args(["-Xfrontend", "-debug-diagnostic-names"])
        .arg("-I")
        .arg(runtime)
        .arg("-L")
        .arg(runtime);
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
