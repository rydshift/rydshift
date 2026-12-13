//! A build of a package: the analysis of its crates and their dependencies, and what follows it.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use rydshift_ir::plugin::{Islands, Options};

use super::back_end::{CAPABILITIES_ENV, PLUGIN_ENV, Plugin};
use super::config::Config;
use super::link::{Reach, read_reach};
use super::metadata::{metadata, select_package};
use super::registry::Generator;
use super::resume::{self, Analysis};
use super::tool::platforms_written;
use super::toolchain::Toolchain;
use super::{
    ISLAND_ENV, ISLANDS_ENV, LINKS_ENV, MANIFESTS_ENV, OPT_IN_ENV, OUT_ENV, PACKAGE_ENV,
    PACKAGED_ENV, REACH_ENV, STRING_CAPACITY_ENV, TRANSLATION_ENV, back_end, dependencies,
    freshness, island, packaging, registry,
};
use rydshift_ir::capacity::StringCapacity;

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
    let library = selected.library();
    // A path names a crate of the package: its library or one of its binaries.
    let crates = selected.crates();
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
    let capabilities_json = serde_json::to_string(&capabilities)
        .map_err(|error| format!("cannot keep the back end's capabilities: {error}"))?;
    let islands_setting = match islands {
        Islands::Enabled => "islands",
        Islands::Disabled => "no islands",
    };
    let registry = registry::Registry::text()?;
    let features = if config.features.is_empty() {
        Vec::new()
    } else {
        vec!["--features".to_string(), config.features.join(",")]
    };
    let features_key = features.join(" ");
    let purpose_key = purpose.setting();
    let config_key = freshness::configuration_key(&[
        name,
        islands_setting,
        &forced,
        &translation_json,
        &purpose_key,
        &features_key,
    ]);
    let analysis_dir = target_dir.join("cache").join(&config_key);
    // The dependencies are analysed for what the back end can do, and the package's crates are
    // generated by it.
    let stamp = freshness::stamp(
        &[],
        &[
            freshness::ANALYSIS_SOURCES,
            islands_setting,
            &capabilities_json,
            &forced,
            &translation_json,
            &registry,
            &purpose_key,
            &features_key,
        ],
    )?;
    let mut analysis = Analysis::open(&analysis_dir, host, &stamp)?;
    let links = analysis.links();
    let reach = analysis.reach();
    let packaged = analysis.packaged();
    let plugin = plugin.linking(Some(links.clone()));
    // What the environment decides, as a test builds a program as one that reads a string's
    // capacity, holds for every crate.
    let decided = match std::env::var_os(STRING_CAPACITY_ENV) {
        Some(_) => StringCapacity::Observed,
        None => StringCapacity::Unobserved,
    };
    let package_stamp = freshness::stamp(
        &[plugin.path()],
        &[
            freshness::DRIVER_SOURCES,
            &crates.join(" "),
            match decided {
                StringCapacity::Observed => "observed",
                StringCapacity::Unobserved => "unobserved",
            },
        ],
    )?;
    let mut common = vec![
        "-p".to_string(),
        package.clone(),
        "--target-dir".to_string(),
        analysis_dir.display().to_string(),
    ];
    if let Some(manifest_path) = manifest_path {
        common.push("--manifest-path".to_string());
        common.push(manifest_path.display().to_string());
    }
    // The last package built here need not be one this one's cargo knows.
    let clean = |name: &str| {
        island::cache::purge(
            &analysis_dir.join(host).join("debug"),
            &[name.replace('-', "_")],
        )
    };
    // Cargo runs the sessions of the crates that are not analysed, or whose source changed since.
    let analyse = |analysis: &Analysis, told: StringCapacity| -> Result<bool, String> {
        let mut check = toolchain.cargo();
        check
            .arg("check")
            .args(&common)
            .args(&features)
            .args(["--target", host])
            .env("RUSTC_WRAPPER", &exe)
            .env_remove("RUSTC_WORKSPACE_WRAPPER")
            .env(OUT_ENV, analysis.generated())
            .env(PACKAGE_ENV, &package)
            .env(MANIFESTS_ENV, analysis.manifests())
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
        match told {
            StringCapacity::Observed => check.env(STRING_CAPACITY_ENV, "observed"),
            StringCapacity::Unobserved => check.env_remove(STRING_CAPACITY_ENV),
        };
        let status = check
            .status()
            .map_err(|error| format!("cannot run cargo check: {error}"))?;
        Ok(status.success())
    };
    let told = analysis.ready_package(&package, &package_stamp, decided, &clean)?;
    if !analyse(&analysis, told)? {
        return Ok(ExitCode::FAILURE);
    }
    // A crate of the package that reads a string's capacity decides it for every crate of the
    // program; one told otherwise, as one analysed before it, is analysed again knowing it.
    let reaches = read_reach(&reach)?;
    let program = program_string_capacity(&reaches, decided);
    if reaches
        .iter()
        .any(|crate_reach| crate_reach.string_capacity != program)
    {
        analysis.restart_package(&package, &package_stamp, program, &clean)?;
        if !analyse(&analysis, program)? {
            return Ok(ExitCode::FAILURE);
        }
    }
    resume::place_generated(&analysis.generated(), &out)?;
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
    let binaries = selected.binaries();
    let cargo = island::build::Cargo {
        toolchain: &toolchain,
        back_end: &plugin,
        exe: &exe,
        common: &common,
        features: &features,
        platforms: &platforms_written(&capabilities.hosts),
        package: &package,
        manifest_path,
        target_dir: &analysis_dir,
        binaries: &binaries,
        jobs: config.island_jobs,
    };
    // The island's build writes into the manifests what other crates have written there, so it is
    // given copies of those the sessions kept.
    let manifests = analysis_dir.join("islands");
    resume::remove_directory(&manifests)?;
    resume::copy_files(&analysis.manifests(), &manifests)?;
    island::program::build_islands(&cargo, &manifests, &out, &dependency_islands)?;
    eprintln!("note: wrote {}", out.display());
    Ok(ExitCode::SUCCESS)
}

/// What a program of the package's crates decides of strings' capacity, with what the build
/// `decided`.
fn program_string_capacity(reaches: &[Reach], decided: StringCapacity) -> StringCapacity {
    reaches.iter().fold(decided, |decided, crate_reach| {
        decided.with(crate_reach.read_capacity)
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
