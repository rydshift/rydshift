//! A build of a package: the analysis of its crates and their dependencies, and what follows it.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use rydshift_ir::plugin::{Islands, Options};
use serde::Deserialize;

use super::back_end::{CAPABILITIES_ENV, PLUGIN_ENV, Plugin};
use super::config::Config;
use super::link::{Reach, read_reach};
use super::registry::Generator;
use super::tool::platforms_written;
use super::toolchain::Toolchain;
use super::{
    ISLAND_ENV, ISLANDS_ENV, LINKS_ENV, MANIFESTS_ENV, OPT_IN_ENV, OUT_ENV, PACKAGE_ENV,
    PACKAGED_ENV, REACH_ENV, STRING_CAPACITY_ENV, TRANSLATION_ENV, back_end, dependencies,
    freshness, island, packaging, registry,
};
use rydshift_ir::capacity::StringCapacity;

/// The parts of `cargo metadata` the build reads. Cargo adds fields over time, so unknown ones
/// are ignored on purpose.
#[derive(Deserialize)]
struct Metadata {
    target_directory: PathBuf,
    workspace_root: PathBuf,
    packages: Vec<Package>,
}

#[derive(Deserialize)]
struct Package {
    name: String,
    version: String,
    license: Option<String>,
    manifest_path: PathBuf,
    targets: Vec<Target>,
}

/// A target of a package, as `cargo metadata` describes it.
#[derive(Deserialize)]
struct Target {
    name: String,
    /// What it is built as: `lib`, `bin`, and others.
    kind: Vec<String>,
}

fn metadata(toolchain: &Toolchain, manifest_path: Option<&Path>) -> Result<Metadata, String> {
    let mut cargo = toolchain.cargo();
    cargo.args(["metadata", "--no-deps", "--format-version", "1"]);
    if let Some(manifest_path) = manifest_path {
        cargo.arg("--manifest-path").arg(manifest_path);
    }
    let output = cargo
        .output()
        .map_err(|error| format!("cannot run cargo metadata: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "cargo metadata failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    serde_json::from_slice(&output.stdout)
        .map_err(|error| format!("cannot read cargo metadata: {error}"))
}

/// The package to translate: the one named, or the one the manifest belongs to.
fn select_package<'metadata>(
    metadata: &'metadata Metadata,
    manifest_path: Option<&Path>,
    package: Option<&str>,
) -> Result<&'metadata Package, String> {
    if let Some(package) = package {
        return metadata
            .packages
            .iter()
            .find(|candidate| candidate.name == package)
            .ok_or_else(|| format!("no package `{package}` in the workspace"));
    }
    let manifest = manifest_path.map_or_else(|| PathBuf::from("Cargo.toml"), Path::to_path_buf);
    let manifest = std::fs::canonicalize(&manifest)
        .map_err(|error| format!("cannot resolve {}: {error}", manifest.display()))?;
    let own = metadata.packages.iter().find(|candidate| {
        std::fs::canonicalize(&candidate.manifest_path).is_ok_and(|path| path == manifest)
    });
    match (own, metadata.packages.as_slice()) {
        (Some(package), _) => Ok(package),
        (None, [only]) => Ok(only),
        (None, _) => Err(format!(
            "{} is a workspace manifest; pass -p <package>",
            manifest.display()
        )),
    }
}

/// What a build is for.
pub(super) enum Purpose {
    /// The package's library and binaries, with what they reach of their dependencies.
    Generate,
    /// The package's library alone, every item of it that can be translated, as a package to
    /// publish under `name`, which code imports by `specifier`.
    Package {
        name: String,
        specifier: Option<String>,
    },
}

impl Purpose {
    /// Where a build for it writes when the command names nowhere: its own directory under
    /// rydshift's, `target_dir`, for the back end `back_end`.
    fn default_out(&self, target_dir: &Path, back_end: &str) -> PathBuf {
        match self {
            Purpose::Generate => target_dir.join(back_end),
            Purpose::Package { .. } => target_dir.join("package").join(back_end),
        }
    }

    /// What the analysis is for, as the stamp of a build tells it: a library packaged is analysed
    /// whole and laid out as the package, which a later build must not link as its dependency.
    fn setting(&self) -> String {
        match self {
            Purpose::Generate => "generate".to_owned(),
            Purpose::Package { name, specifier } => format!("package {name} {specifier:?}"),
        }
    }
}

/// Which package a build is of, and where cargo builds, as cargo's own options say.
pub(super) struct Selection<'selection> {
    pub manifest_path: Option<&'selection Path>,
    pub package: Option<&'selection str>,
    /// The target directory, in place of the workspace's.
    pub target_dir: Option<&'selection Path>,
}

/// What a build generates with, where the command line says: the back end, and whether the build
/// opts in to islands.
pub(super) struct Generation<'generation> {
    pub back_end: Option<&'generation str>,
    pub islands: Islands,
}

/// A build: cargo runs this binary as rustc for every crate of the target, which analyses the
/// package's crates and its dependencies. A crate with functions set aside for an island is
/// then compiled once more, for the island's target.
pub(super) fn build(
    selection: &Selection<'_>,
    generation: &Generation<'_>,
    out: Option<&Path>,
    purpose: &Purpose,
) -> Result<ExitCode, String> {
    let manifest_path = selection.manifest_path;
    let exe = std::env::current_exe()
        .map_err(|error| format!("cannot locate the rydshift executable: {error}"))?;
    let toolchain = Toolchain::linked()?;
    let metadata = metadata(&toolchain, manifest_path)?;
    let selected = select_package(&metadata, manifest_path, selection.package)?;
    let package_directory = selected.manifest_path.parent().unwrap_or(Path::new("."));
    let config = Config::load(&[package_directory, &metadata.workspace_root])?;
    let islands = if config.islands {
        Islands::Enabled
    } else {
        generation.islands
    };
    let name = generation
        .back_end
        .or(config.back_end.as_deref())
        .ok_or("rydshift: the build names no back end: set `backend = \"<name>\"` in rydshift.toml, or pass `--backend <name>`")?;
    let options = Options { islands };
    let plugin = Plugin::named(name, options)?;
    let capabilities = back_end::named_capabilities(&plugin, name)?;
    let translation = config.translation(capabilities.decisions.clone())?;
    let package = selected.name.clone();
    let library = selected
        .targets
        .iter()
        .find(|target| {
            target
                .kind
                .iter()
                .any(|kind| kind == "lib" || kind == "rlib")
        })
        .map(|target| target.name.replace('-', "_"));
    // A path names a crate of the package: its library or one of its binaries.
    let crates: Vec<String> = selected
        .targets
        .iter()
        .filter(|target| {
            target
                .kind
                .iter()
                .any(|kind| kind == "bin" || kind == "lib" || kind == "rlib")
        })
        .map(|target| target.name.replace('-', "_"))
        .collect();
    if let Some(path) = config
        .forced
        .paths()
        .find(|path| !crates.contains(&path.crate_name))
    {
        return Err(format!(
            "rydshift: `[island]` sets `{path}` aside, and the package `{package}` has no crate `{}`",
            path.crate_name
        ));
    }
    if let Some(scoped) = translation
        .modules
        .iter()
        .find(|scoped| !crates.contains(&scoped.module.crate_name))
    {
        return Err(format!(
            "rydshift: `[translation.modules.\"{}\"]` names a module of `{}`, and the package `{package}` has no such crate",
            scoped.module, scoped.module.crate_name
        ));
    }
    if !config.forced.is_empty() && islands == Islands::Disabled {
        return Err(
            "rydshift: `[island]` sets items aside for the island, and the build has not opted in to islands: set `islands = true`"
                .to_owned(),
        );
    }
    let forced = serde_json::to_string(&config.forced)
        .map_err(|error| format!("cannot pass on what `[island]` sets aside: {error}"))?;
    for line in translation.report() {
        eprintln!("note: {line}");
    }
    let translation_json = serde_json::to_string(&translation)
        .map_err(|error| format!("cannot pass on what `[translation]` decides: {error}"))?;
    // A target directory of its own, so rydshift's rustc never shares artifacts with plain
    // builds. The crates are analysed for the host, named as a target: a crate built for it is
    // translated, and a build script, a proc macro and what only they use are not.
    let workspace_target = match selection.target_dir {
        Some(target_dir) => std::path::absolute(target_dir)
            .map_err(|error| format!("cannot resolve {}: {error}", target_dir.display()))?,
        None => metadata.target_directory.clone(),
    };
    let target_dir = workspace_target.join("rydshift");
    let out = match out {
        Some(out) => std::path::absolute(out)
            .map_err(|error| format!("cannot resolve {}: {error}", out.display()))?,
        // The default is rydshift's own, so what an earlier build wrote there is no module of
        // this one.
        None => {
            let out = purpose.default_out(&target_dir, name);
            match std::fs::remove_dir_all(&out) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => return Err(format!("cannot empty {}: {error}", out.display())),
            }
            out
        }
    };
    let host = rustc_session::config::host_tuple();
    let manifests = target_dir.join("islands");
    let links = target_dir.join("links");
    let reach = target_dir.join("reach");
    let packaged = target_dir.join("packaged.json");
    let plugin = plugin.linking(Some(links.clone()));
    let capabilities_json = serde_json::to_string(&capabilities)
        .map_err(|error| format!("cannot keep the back end's capabilities: {error}"))?;
    let islands_setting = match islands {
        Islands::Enabled => "islands",
        Islands::Disabled => "no islands",
    };
    let registry = registry::Registry::text()?;
    // What the crates are classified against is the back end's: its executable, and what it
    // says it does for this build.
    // The package's features, which `cargo clean` does not take, so they are apart from the
    // arguments every run takes.
    let features = if config.features.is_empty() {
        Vec::new()
    } else {
        vec!["--features".to_string(), config.features.join(",")]
    };
    let stamp = freshness::analysis_stamp(
        &[&exe, plugin.path()],
        &[
            islands_setting,
            &capabilities_json,
            &forced,
            &translation_json,
            &registry,
            &purpose.setting(),
            &features.join(" "),
        ],
    )?;
    freshness::refresh(&target_dir, host, &links, &stamp)?;
    let mut common = vec![
        "-p".to_string(),
        package.clone(),
        "--target-dir".to_string(),
        target_dir.display().to_string(),
    ];
    if let Some(manifest_path) = manifest_path {
        common.push("--manifest-path".to_string());
        common.push(manifest_path.display().to_string());
    }
    // Always re-analyze the package so its output is regenerated.
    let analyse = |string_capacity: Option<StringCapacity>| -> Result<bool, String> {
        let clean = toolchain
            .cargo()
            .arg("clean")
            .args(&common)
            .args(["--target", host])
            .status()
            .map_err(|error| format!("cannot run cargo clean: {error}"))?;
        if !clean.success() {
            return Err("`cargo clean` failed".to_string());
        }
        // A dependency's IR is kept for as long as cargo keeps the dependency.
        for directory in [&manifests, &reach] {
            match std::fs::remove_dir_all(directory) {
                Ok(()) => {}
                Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
                Err(error) => {
                    return Err(format!("cannot empty {}: {error}", directory.display()));
                }
            }
        }
        match std::fs::remove_file(&packaged) {
            Ok(()) => {}
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("cannot remove {}: {error}", packaged.display())),
        }
        let mut check = toolchain.cargo();
        check
            .arg("check")
            .args(&common)
            .args(&features)
            .args(["--target", host])
            .env("RUSTC_WRAPPER", &exe)
            .env_remove("RUSTC_WORKSPACE_WRAPPER")
            .env(OUT_ENV, &out)
            .env(PACKAGE_ENV, &package)
            .env(MANIFESTS_ENV, &manifests)
            .env(LINKS_ENV, &links)
            .env(REACH_ENV, &reach)
            .env(ISLANDS_ENV, &forced)
            .env(TRANSLATION_ENV, &translation_json)
            .env(PLUGIN_ENV, plugin.path())
            .env(CAPABILITIES_ENV, &capabilities_json)
            .env_remove(ISLAND_ENV);
        match islands {
            Islands::Enabled => check.env(OPT_IN_ENV, "1"),
            Islands::Disabled => check.env_remove(OPT_IN_ENV),
        };
        match purpose {
            Purpose::Generate => check.env_remove(PACKAGED_ENV),
            // Only the library is packaged: a binary is not something to import.
            Purpose::Package { .. } => check.arg("--lib").env(PACKAGED_ENV, &packaged),
        };
        match string_capacity {
            Some(StringCapacity::Observed) => check.env(STRING_CAPACITY_ENV, "observed"),
            Some(StringCapacity::Unobserved) | None => check.env_remove(STRING_CAPACITY_ENV),
        };
        let status = check
            .status()
            .map_err(|error| format!("cannot run cargo check: {error}"))?;
        Ok(status.success())
    };
    // What the environment decides, as a test builds a program as one that reads a string's
    // capacity, holds for every crate.
    let decided = std::env::var_os(STRING_CAPACITY_ENV).map(|_| StringCapacity::Observed);
    if !analyse(decided)? {
        return Ok(ExitCode::FAILURE);
    }
    // A crate of the package that reads a string's capacity decides it for every crate of the
    // program; one analysed before it, which could not see it, is analysed again knowing it.
    let reaches = read_reach(&reach)?;
    let program = program_string_capacity(&reaches);
    if reaches
        .iter()
        .any(|crate_reach| crate_reach.string_capacity != program)
        && !analyse(Some(program))?
    {
        return Ok(ExitCode::FAILURE);
    }
    freshness::keep(&target_dir, &stamp)?;
    let mut dependency_islands = dependencies::DependencyIslands::default();
    match purpose {
        Purpose::Generate => {
            let generated = dependencies::generate(&links, &reach, &out, &plugin)?;
            if generated.failed {
                return Ok(ExitCode::FAILURE);
            }
            dependency_islands = generated.islands;
        }
        Purpose::Package { name, specifier } => {
            let library = library.ok_or_else(|| {
                format!("rydshift: the package `{package}` has no library to package")
            })?;
            packaging::finish(&packaging::Packaged {
                crate_name: &library,
                name,
                version: &selected.version,
                license: selected.license.as_deref(),
                specifier: specifier.as_deref(),
                back_end: &plugin,
                links: &links,
                reach: &reach,
                packaged: &packaged,
                out: &out,
                interface: translation.interface(),
                generator: Generator::of(&capabilities),
            })?;
        }
    }
    let binaries: Vec<String> = selected
        .targets
        .iter()
        .filter(|target| target.kind.iter().any(|kind| kind == "bin"))
        .map(|target| target.name.clone())
        .collect();
    let dependency_packages: Vec<String> = dependency_islands
        .manifests
        .iter()
        .filter_map(|(package, _)| package.as_ref().map(rydshift_ir::link::PackageId::spec))
        .collect();
    let cargo = island::build::Cargo {
        toolchain: &toolchain,
        back_end: &plugin,
        exe: &exe,
        common: &common,
        features: &features,
        platforms: &platforms_written(&capabilities.hosts),
        package: &package,
        target_dir: &target_dir,
        targets: &target_dir.join("targets"),
        binaries: &binaries,
        dependencies: &dependency_packages,
    };
    island::program::build_islands(&cargo, &manifests, &out, &dependency_islands)?;
    eprintln!("rydshift: wrote {}", out.display());
    Ok(ExitCode::SUCCESS)
}

/// What a program of the package's crates decides of strings' capacity.
fn program_string_capacity(reaches: &[Reach]) -> StringCapacity {
    reaches
        .iter()
        .fold(StringCapacity::Unobserved, |decided, crate_reach| {
            decided.with(crate_reach.string_capacity)
        })
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::Purpose;

    #[test]
    fn a_build_and_a_package_write_apart_under_rydshifts_target_directory() {
        let target = Path::new("/work/target/rydshift");
        let package = Purpose::Package {
            name: "@scope/base".to_owned(),
            specifier: None,
        };
        assert_eq!(
            Purpose::Generate.default_out(target, "typescript"),
            target.join("typescript")
        );
        assert_eq!(
            package.default_out(target, "typescript"),
            target.join("package/typescript")
        );
        assert_ne!(
            Purpose::Generate.default_out(target, "swift"),
            Purpose::Generate.default_out(target, "typescript")
        );
    }

    #[test]
    fn a_package_is_analysed_apart_from_a_build_and_from_another_package() {
        let package = |name: &str, specifier: Option<&str>| Purpose::Package {
            name: name.to_owned(),
            specifier: specifier.map(str::to_owned),
        };
        let settings = [
            Purpose::Generate.setting(),
            package("@scope/base", None).setting(),
            package("@scope/base", Some("")).setting(),
            package("@scope/base", Some("npm:@scope/base")).setting(),
            package("@scope/other", None).setting(),
        ];
        for (index, setting) in settings.iter().enumerate() {
            assert!(
                settings
                    .iter()
                    .skip(index + 1)
                    .all(|other| other != setting),
                "{setting} is told apart from every other"
            );
        }
    }
}
