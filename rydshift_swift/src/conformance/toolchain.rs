//! The Swift toolchain the output is compiled with, and the runtime built for it.

use std::path::{Path, PathBuf};
use std::process::Command;

use super::SUPPORT;

/// The oldest Swift the output is held to: the conformance suite runs on it, and nothing older
/// is tested.
const OLDEST: (u32, u32) = (6, 4);

/// The runtime a program links: the one in which a panic unwinds, or the one written for a
/// program that aborts on one, which its output names (`paths::RUNTIME_FILE`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum RuntimePackage {
    Unwinding,
    Aborting,
}

impl RuntimePackage {
    const ALL: [RuntimePackage; 2] = [RuntimePackage::Unwinding, RuntimePackage::Aborting];

    /// The runtime the program whose output is in `out` links.
    pub(super) fn of(out: &Path) -> Result<RuntimePackage, String> {
        let named = out.join(crate::paths::RUNTIME_FILE);
        if !named.exists() {
            return Ok(RuntimePackage::Unwinding);
        }
        let text = std::fs::read_to_string(&named)
            .map_err(|error| format!("cannot read {}: {error}", named.display()))?;
        if text.trim() == crate::paths::ABORTING_RUNTIME {
            Ok(RuntimePackage::Aborting)
        } else {
            Err(format!(
                "{} names a runtime that is none of the Swift back end's: {}",
                named.display(),
                text.trim()
            ))
        }
    }

    /// Its package, under the root.
    pub(super) fn package(self) -> &'static str {
        match self {
            RuntimePackage::Unwinding => "mirror/swift",
            RuntimePackage::Aborting => "mirror/swift-aborting",
        }
    }

    /// Where it is built, under the support directory.
    fn build(self) -> &'static str {
        match self {
            RuntimePackage::Unwinding => "runtime",
            RuntimePackage::Aborting => "runtime-aborting",
        }
    }
}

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

/// `swift build` of `package`'s release build, as `build_runtime` builds it.
fn swift_build(root: &Path, package: RuntimePackage) -> Command {
    let mut command = Command::new("swift");
    command
        .args(["build", "-c", "release"])
        .arg("--package-path")
        .arg(root.join(package.package()))
        .arg("--scratch-path")
        .arg(root.join(SUPPORT).join(package.build()));
    // SwiftPM's own sandbox cannot start inside another one, such as an agent's.
    if std::env::var_os(SWIFTPM_SANDBOX).is_some_and(|setting| setting == "off") {
        command.arg("--disable-sandbox");
    }
    command
}

/// Set to `off`, the runtimes are built without SwiftPM's sandbox.
const SWIFTPM_SANDBOX: &str = "RYDSHIFT_SWIFTPM_SANDBOX";

/// A runtime as it is built for this machine.
pub(super) struct BuiltRuntime {
    /// The directory of its libraries and modules, as SwiftPM lays out its build.
    directory: PathBuf,
    /// The directory of the module map of its C target, which its module imports where the C
    /// library is GNU's, and which every module that imports the runtime then reads too.
    system: PathBuf,
}

/// `package` as it is built for this machine.
pub(super) fn runtime(root: &Path, package: RuntimePackage) -> Result<BuiltRuntime, String> {
    let output = swift_build(root, package)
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
    Ok(BuiltRuntime {
        directory: PathBuf::from(text.trim()),
        system: root
            .join(package.package())
            .join("Sources/RydshiftSystem/include"),
    })
}

/// The runtime's libraries this machine builds, as its package declares them: `RydshiftApple`
/// stands between Apple's frameworks and the runtime, which only an Apple platform has.
pub(super) const RUNTIME_PRODUCTS: &[&str] = if cfg!(target_vendor = "apple") {
    &["RydshiftMirror", "RydshiftApple"]
} else {
    &["RydshiftMirror"]
};

/// Builds each runtime, optimized, as every program compiled from the output links one.
pub(super) fn build_runtime(root: &Path) -> Result<(), String> {
    for package in RuntimePackage::ALL {
        for product in RUNTIME_PRODUCTS {
            let output = swift_build(root, package)
                .args(["--product", product])
                .output()
                .map_err(|error| format!("cannot run swift build: {error}"))?;
            if !output.status.success() {
                return Err(format!(
                    "{product} of {} did not build\n{}",
                    package.package(),
                    printed(&output)
                ));
            }
        }
    }
    Ok(())
}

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

/// How `swiftc` spreads an optimized build across the machine.
#[derive(Clone, Copy)]
pub(super) enum Compilation {
    /// A program of a few files, optimized as one module, LLVM on every core.
    WholeModule,
    /// A module of many files, optimized file by file in batches on every core. A whole-module
    /// build runs the SIL optimizer on one thread, which a suite's library outgrows the build's
    /// time on; the code behaves the same and draws the same diagnostics. Every batch runs
    /// when one fails, so one build reports each file that does not compile.
    Batched,
}

/// `swiftc`, optimizing as `compilation` says, against the runtime built in `runtime`, for this
/// machine: on a Mac, at the oldest version of macOS `deployment` the build runs on. Each diagnostic is named,
/// which the check tells the warnings it allows from the rest by.
pub(super) fn swiftc(
    runtime: &BuiltRuntime,
    deployment: &str,
    compilation: Compilation,
) -> Command {
    let mut command = Command::new("swiftc");
    command.arg("-O");
    match (compilation, threads()) {
        (Compilation::WholeModule, Some(threads)) => {
            command.args(["-wmo", "-num-threads", &threads]);
        }
        (Compilation::WholeModule, None) => {
            command.arg("-wmo");
        }
        (Compilation::Batched, Some(threads)) => {
            command.args(["-j", &threads, "-continue-building-after-errors"]);
        }
        (Compilation::Batched, None) => {
            command.arg("-continue-building-after-errors");
        }
    }
    command.args(["-swift-version", "6"]);
    // A Mac builds for the oldest macOS the program runs on; any other host for itself, which
    // has no versions to deploy to.
    if cfg!(target_vendor = "apple") {
        command.args([
            "-target",
            &format!(
                "{}-apple-macos{deployment}",
                super::platform::architecture()
            ),
        ]);
    }
    command
        .args(["-Xfrontend", "-debug-diagnostic-names"])
        .arg("-I")
        .arg(&runtime.directory)
        .arg("-I")
        .arg(&runtime.system)
        .arg("-L")
        .arg(&runtime.directory);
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
