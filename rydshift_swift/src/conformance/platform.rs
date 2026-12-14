//! The check of a build for a platform this machine does not run: iOS's simulator or Mac
//! Catalyst. The runtime's modules are built for the platform's target, and the library is
//! type-checked against them; nothing is linked or run.

use std::path::{Path, PathBuf};
use std::process::Command;

use rydshift_ir::plugin::conformance::{Arguments, CheckReport, required};

use super::SUPPORT;
use super::check::{Owner, attribute, compiled, owner, swift_files};
use super::islands::Islands;
use super::toolchain::{RuntimePackage, printed};

/// The oldest version of iOS, and of Mac Catalyst, the runtime supports.
const IOS_BASELINE: &str = "18.0";

/// The option a strategy runs the check with to name its platform.
pub(super) const PLATFORM: &str = "platform=";

/// The option a strategy runs the check with to name the oldest version its build runs on.
pub(super) const DEPLOYMENT: &str = "deployment=";

/// The architecture of this machine, as a target triple names it.
pub(super) fn architecture() -> &'static str {
    match std::env::consts::ARCH {
        "aarch64" => "arm64",
        other => other,
    }
}

/// The oldest version the build `options` name runs on, or `baseline` where they name none.
pub(super) fn deployment<'options>(
    options: &'options [String],
    baseline: &'options str,
) -> &'options str {
    options
        .iter()
        .find_map(|option| option.strip_prefix(DEPLOYMENT))
        .unwrap_or(baseline)
}

/// A platform whose builds are only checked.
#[derive(Clone, Copy)]
pub(super) enum Checked {
    Simulator,
    Catalyst,
}

impl Checked {
    /// The platform `options` name, where they name one this machine does not run.
    pub(super) fn of(options: &[String]) -> Result<Option<Checked>, String> {
        let mut found = None;
        for option in options {
            let Some(name) = option.strip_prefix(PLATFORM) else {
                continue;
            };
            found = match name {
                "macos" => None,
                "ios" => Some(Checked::Simulator),
                "maccatalyst" => Some(Checked::Catalyst),
                other => return Err(format!("no platform `{other}` is checked")),
            };
        }
        Ok(found)
    }

    fn name(self) -> &'static str {
        match self {
            Checked::Simulator => "ios",
            Checked::Catalyst => "maccatalyst",
        }
    }

    /// The target triple, of this machine's architecture, at the oldest version the build runs
    /// on.
    fn triple(self, deployment: &str) -> String {
        let arch = architecture();
        match self {
            Checked::Simulator => format!("{arch}-apple-ios{deployment}-simulator"),
            Checked::Catalyst => format!("{arch}-apple-ios{deployment}-macabi"),
        }
    }

    fn sdk_name(self) -> &'static str {
        match self {
            Checked::Simulator => "iphonesimulator",
            Checked::Catalyst => "macosx",
        }
    }
}

/// The path of the SDK of `platform`.
fn sdk(platform: Checked) -> Result<PathBuf, String> {
    let output = Command::new("xcrun")
        .args(["--sdk", platform.sdk_name(), "--show-sdk-path"])
        .output()
        .map_err(|error| format!("cannot run xcrun: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "no SDK for {} is installed\n{}",
            platform.name(),
            printed(&output)
        ));
    }
    let text = String::from_utf8(output.stdout)
        .map_err(|error| format!("xcrun named no path: {error}"))?;
    Ok(PathBuf::from(text.trim()))
}

/// `swiftc` for `platform`, against the modules in `modules`.
fn swiftc(platform: Checked, deployment: &str, sdk: &Path, modules: &Path) -> Command {
    let mut command = Command::new("swiftc");
    command
        .args(["-swift-version", "6", "-parse-as-library"])
        .args(["-Xfrontend", "-debug-diagnostic-names"])
        .args(["-target", &platform.triple(deployment)])
        .arg("-sdk")
        .arg(sdk)
        .arg("-I")
        .arg(modules);
    // A build of many files type-checks them in batches at once: the same diagnostics, on every
    // core.
    if let Some(threads) = super::toolchain::threads() {
        command.args(["-j", &threads]);
    }
    if let Checked::Catalyst = platform {
        // Mac Catalyst's UIKit is the macOS SDK's iOS support.
        command
            .arg("-Fsystem")
            .arg(sdk.join("System/iOSSupport/System/Library/Frameworks"))
            .arg("-I")
            .arg(sdk.join("System/iOSSupport/usr/lib/swift"));
    }
    command
}

/// Every Swift file under `directory`, in order.
fn every_swift_file(directory: &Path) -> Result<Vec<PathBuf>, String> {
    let mut found = swift_files(directory)?;
    let listing = std::fs::read_dir(directory)
        .map_err(|error| format!("cannot list {}: {error}", directory.display()))?;
    for entry in listing {
        let path = entry
            .map_err(|error| format!("cannot list {}: {error}", directory.display()))?
            .path();
        if path.is_dir() {
            found.extend(every_swift_file(&path)?);
        }
    }
    found.sort();
    Ok(found)
}

/// Builds the modules of `package`, a runtime, for `platform` into `modules`, each of its sources.
fn runtime_modules(
    root: &Path,
    package: RuntimePackage,
    platform: Checked,
    sdk: &Path,
    modules: &Path,
) -> Result<(), String> {
    std::fs::create_dir_all(modules)
        .map_err(|error| format!("cannot make {}: {error}", modules.display()))?;
    for module in ["RydshiftMirror", "RydshiftApple"] {
        let sources = every_swift_file(&root.join(package.package()).join("Sources").join(module))?;
        let mut command = swiftc(platform, IOS_BASELINE, sdk, modules);
        command
            .args(["-emit-module", "-module-name", module])
            .arg("-emit-module-path")
            .arg(modules.join(format!("{module}.swiftmodule")))
            .args(&sources);
        if let Some(reported) = compiled(command)? {
            return Err(format!(
                "the runtime does not build for {}\n{reported}",
                platform.name()
            ));
        }
    }
    Ok(())
}

/// What is wrong with the library of a build for `platform`, type-checked module by module as
/// the build for this machine is compiled.
pub(super) fn check(arguments: &Arguments, platform: Checked) -> Result<CheckReport, String> {
    let root = arguments.root()?;
    let out = required(arguments.out.as_deref(), "--out")?;
    let krate = required(arguments.krate.as_deref(), "--crate")?;
    let sdk = sdk(platform)?;
    let deployment = deployment(&arguments.options, IOS_BASELINE);
    let package = RuntimePackage::of(out)?;
    let modules = root.join(SUPPORT).join(match package {
        RuntimePackage::Unwinding => format!("runtime-{}", platform.name()),
        RuntimePackage::Aborting => format!("runtime-aborting-{}", platform.name()),
    });
    runtime_modules(root, package, platform, &sdk, &modules)?;
    let mut report = CheckReport::default();
    // Each crate's C module, which its code imports its island's functions from: a type-check
    // reads the declarations alone, and nothing is linked.
    let islands = Islands::of(out, &arguments.packages)?;
    // Each dependency's module, which the library is checked against.
    let dependency_modules =
        super::build_directory(out).join(format!("Modules-{}", platform.name()));
    std::fs::create_dir_all(&dependency_modules)
        .map_err(|error| format!("cannot make {}: {error}", dependency_modules.display()))?;
    for dependency in super::dependencies::dependencies(out, &arguments.packages)? {
        let mut command = swiftc(platform, deployment, &sdk, &modules);
        islands.include(&mut command);
        command
            .arg("-I")
            .arg(&dependency_modules)
            .args(["-emit-module", "-module-name", &dependency.module])
            .arg("-emit-module-path")
            .arg(dependency_modules.join(format!("{}.swiftmodule", dependency.module)))
            .args(&dependency.files);
        if let Some(reported) = compiled(command)? {
            attribute(out, &arguments.shared, &reported, &mut report);
            return Ok(report);
        }
    }
    let checked: Vec<&str> = arguments.modules.iter().map(String::as_str).collect();
    let mut library: Vec<PathBuf> = swift_files(out)?
        .into_iter()
        .filter(|file| match owner(out, file) {
            Owner::Module(module) => {
                checked.contains(&module.as_str()) || arguments.shared.contains(&module)
            }
            Owner::Binary(_) | Owner::Global => true,
        })
        .collect();
    while !library.is_empty() {
        let mut command = swiftc(platform, deployment, &sdk, &modules);
        islands.include(&mut command);
        command
            .arg("-I")
            .arg(&dependency_modules)
            .args(["-typecheck", "-module-name", krate])
            .args(&library);
        let Some(reported) = compiled(command)? else {
            break;
        };
        let mut attempt = CheckReport::default();
        attribute(out, &arguments.shared, &reported, &mut attempt);
        let failing: Vec<String> = attempt.per_module.keys().cloned().collect();
        for (module, errors) in attempt.per_module {
            report.per_module.entry(module).or_default().extend(errors);
        }
        if failing.is_empty() || !attempt.global.is_empty() {
            report.global.extend(attempt.global);
            return Ok(report);
        }
        library.retain(
            |file| !matches!(owner(out, file), Owner::Module(module) if failing.contains(&module)),
        );
    }
    Ok(report)
}
