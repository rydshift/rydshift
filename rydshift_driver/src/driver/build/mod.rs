//! A build of a package, or of every package of a workspace: the analysis of each package's crates
//! and their dependencies, and then the islands, whose crates the packages share.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use rydshift_ir::plugin::Islands;

use super::back_end::Plugin;
use super::dependencies::DependencyIslands;
use super::island::build::Cargo;
use super::island::program::{Program, build_islands};
use super::metadata::{Metadata, Packages, metadata, select_packages};
use super::toolchain::Toolchain;

mod check;
mod package;
mod settings;
pub(super) mod sourced;

use check::Checked;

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
    /// Where a build for it of `extent` writes when the command names nowhere: its own directory
    /// under rydshift's, `target_dir`, for the back end `back_end`.
    fn default_out(&self, extent: Extent, target_dir: &Path, back_end: &str) -> PathBuf {
        match (self, extent) {
            (Purpose::Generate, Extent::Package) => target_dir.join(back_end),
            (Purpose::Generate, Extent::Workspace) => target_dir.join("workspace").join(back_end),
            (Purpose::Package { .. }, _) => target_dir.join("package").join(back_end),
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

/// How much of its workspace a build is of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Extent {
    Package,
    Workspace,
}

/// Which packages a build is of, and where cargo builds, as cargo's own options say.
pub(super) struct Selection<'selection> {
    pub manifest_path: Option<&'selection Path>,
    pub packages: Packages,
    /// The target directory, in place of the workspace's.
    pub target_dir: Option<&'selection Path>,
}

/// What a build generates with, where the command line says: the back end, and whether the build
/// opts in to islands.
pub(super) struct Generation<'generation> {
    pub back_end: Option<&'generation str>,
    pub islands: Islands,
}

/// What the build of each package is given.
struct Build<'build> {
    /// This program, which cargo runs in place of rustc.
    exe: PathBuf,
    toolchain: Toolchain,
    metadata: &'build Metadata,
    manifest_path: Option<&'build Path>,
    generation: &'build Generation<'build>,
    purpose: &'build Purpose,
    extent: Extent,
    /// Rydshift's directory under cargo's target directory.
    target_dir: PathBuf,
    /// Where the command says to write.
    out: Option<PathBuf>,
}

/// A package whose crates are analysed and generated, and whose islands are still to be built.
struct Analysed {
    name: String,
    /// The cargo target directory its crates were analysed in.
    directory: PathBuf,
    /// Where its crates keep how their islands are built.
    manifests: PathBuf,
    checked: Checked,
    out: PathBuf,
    dependencies: DependencyIslands,
    back_end: Plugin,
    platforms: String,
    binaries: Vec<String>,
    /// The arguments every cargo run for the package takes.
    arguments: Vec<String>,
    island_jobs: Option<std::num::NonZeroUsize>,
}

/// A build: cargo runs this binary as rustc for every crate of the target, which analyses the
/// packages' crates and their dependencies. A crate with functions set aside for an island is
/// then compiled once more, for the island's target.
pub(super) fn build(
    selection: &Selection<'_>,
    generation: &Generation<'_>,
    out: Option<&Path>,
    purpose: &Purpose,
) -> Result<ExitCode, String> {
    let toolchain = Toolchain::linked()?;
    let metadata = metadata(&toolchain, selection.manifest_path)?;
    let selected = select_packages(&metadata, selection.manifest_path, &selection.packages)?;
    let absolute = |path: &Path| {
        std::path::absolute(path)
            .map_err(|error| format!("cannot resolve {}: {error}", path.display()))
    };
    let build = Build {
        exe: std::env::current_exe()
            .map_err(|error| format!("cannot locate the rydshift executable: {error}"))?,
        toolchain,
        metadata: &metadata,
        manifest_path: selection.manifest_path,
        generation,
        purpose,
        extent: match selection.packages {
            Packages::One(_) => Extent::Package,
            Packages::Workspace { .. } => Extent::Workspace,
        },
        // A target directory of its own, so rydshift's rustc never shares artifacts with plain
        // builds.
        target_dir: match selection.target_dir {
            Some(target_dir) => absolute(target_dir)?,
            None => metadata.target_directory.clone(),
        }
        .join("rydshift"),
        out: out.map(absolute).transpose()?,
    };
    let mut analysed = Vec::with_capacity(selected.len());
    let mut noted = BTreeSet::new();
    for package in selected {
        let Some(package) = build.analyse(package, &mut noted)? else {
            return Ok(ExitCode::FAILURE);
        };
        analysed.push(package);
    }
    build.build_islands(&analysed)?;
    for package in &analysed {
        eprintln!("note: wrote {}", package.out.display());
    }
    Ok(ExitCode::SUCCESS)
}

impl Build<'_> {
    /// Builds the islands of every package once all are analysed, those analysed in one directory
    /// together: what each writes into the crates they share is written once.
    fn build_islands(&self, analysed: &[Analysed]) -> Result<(), String> {
        let directories: BTreeSet<&Path> = analysed
            .iter()
            .map(|package| package.directory.as_path())
            .collect();
        for directory in directories {
            let programs: Vec<Program<'_>> = analysed
                .iter()
                .filter(|package| package.directory == directory)
                .map(|package| Program {
                    cargo: Cargo {
                        toolchain: &self.toolchain,
                        back_end: &package.back_end,
                        exe: &self.exe,
                        arguments: &package.arguments,
                        platforms: &package.platforms,
                        package: &package.name,
                        manifest_path: self.manifest_path,
                        target_dir: &package.directory,
                        binaries: &package.binaries,
                        jobs: package.island_jobs,
                    },
                    manifests: &package.manifests,
                    crates: &package.checked.crates,
                    linked: &package.checked.linked,
                    out: &package.out,
                    dependencies: &package.dependencies,
                })
                .collect();
            build_islands(&programs, &directory.join("islands"))?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{Extent, Purpose};

    #[test]
    fn a_build_and_a_package_write_apart_under_rydshifts_target_directory() {
        let target = Path::new("/work/target/rydshift");
        let package = Purpose::Package {
            name: "@scope/base".to_owned(),
            specifier: None,
        };
        assert_eq!(
            Purpose::Generate.default_out(Extent::Package, target, "typescript"),
            target.join("typescript")
        );
        assert_eq!(
            package.default_out(Extent::Package, target, "typescript"),
            target.join("package/typescript")
        );
        assert_eq!(
            Purpose::Generate.default_out(Extent::Workspace, target, "typescript"),
            target.join("workspace/typescript")
        );
        assert_ne!(
            Purpose::Generate.default_out(Extent::Package, target, "swift"),
            Purpose::Generate.default_out(Extent::Package, target, "typescript")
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
