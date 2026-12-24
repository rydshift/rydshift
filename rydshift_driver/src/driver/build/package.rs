//! The analysis of one package of a build, and what follows it: its crates' code and that of what
//! they reach of their dependencies, put where the build writes.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command as Process;

use rydshift_ir::capacity::{STRING_CAPACITY_ENV, StringCapacity};
use rydshift_ir::plugin::Islands;

use super::settings::Settings;
use super::sourced::sourced;
use super::{Analysed, Build, Extent, Purpose, check};
use crate::driver::back_end::{CAPABILITIES_ENV, PLUGIN_ENV, Plugin};
use crate::driver::dependencies::{self, DependencyIslands};
use crate::driver::link::read_reach;
use crate::driver::messages::FORMAT;
use crate::driver::metadata::Package;
use crate::driver::registry::{Generator, Registry};
use crate::driver::resume::{
    Analysis, PackageFiles, place_generated, remove_directory, write_told,
};
use crate::driver::roles::{forget_package, host_arguments, package_arguments};
use crate::driver::tool::platforms_written;
use crate::driver::unnamed::{self, NAMESAKES_ENV};
use crate::driver::{
    ISLAND_ENV, ISLANDS_ENV, LINKS_ENV, MANIFESTS_ENV, OPT_IN_ENV, OUT_ENV, PACKAGE_ENV,
    PACKAGED_ENV, PUBLISHED_ENV, REACH_ENV, SOURCED_ENV, TOLD_ENV, TRANSLATION_ENV, freshness,
    packaging,
};
use crate::pipeline::settled::Told;

/// What the sessions of a package's analysis are told by their environment.
struct Session<'told> {
    settings: &'told Settings,
    /// The dependencies generated from their source, by spaces.
    sourced: &'told str,
    plugin: &'told Plugin,
    capabilities: &'told str,
    forced: &'told str,
    translation: &'told str,
    links: &'told Path,
}

/// What generating a package's crates and dependencies came to.
enum Settled {
    /// It failed, which was reported.
    Failed,
    /// Every crate decides alike what a program decides whole, and the package's islands hold this
    /// of the dependencies.
    Alike(DependencyIslands),
    /// One of the package's crates was told otherwise than this, which it would come out by.
    Apart(Told),
    /// These published translations are to be generated from their source.
    Sourced(BTreeSet<String>),
}

/// What analysing a package whole came to.
enum Whole {
    /// It failed, which was reported.
    Failed,
    Analysed(Box<Analysed>),
    /// These published translations are to be generated from their source.
    Sourced(BTreeSet<String>),
}

impl Build<'_> {
    /// Analyses `package` and generates its crates and what they reach of their dependencies, or
    /// gives nothing where that failed, which was reported. `noted` are the notes on settings the
    /// build has made.
    pub(super) fn analyse(
        &self,
        package: &Package,
        noted: &mut BTreeSet<String>,
    ) -> Result<Option<Analysed>, String> {
        let settings = Settings::of(package, self.metadata, self.generation)?;
        for line in settings.translation.report() {
            if noted.insert(line.clone()) {
                eprintln!("note: {line}");
            }
        }
        let mut sourced = BTreeSet::new();
        loop {
            match self.analysed_with(package, &settings, &sourced)? {
                Whole::Failed => return Ok(None),
                Whole::Analysed(analysed) => return Ok(Some(*analysed)),
                Whole::Sourced(more) => {
                    for name in &more {
                        let note = format!(
                            "`{name}` is generated from its source, as the program reads the addresses of references its published translation holds as values"
                        );
                        if noted.insert(note.clone()) {
                            eprintln!("note: {note}");
                        }
                    }
                    sourced.extend(more);
                }
            }
        }
    }

    /// `analyse`, with the dependencies `sourced` generated from their source whatever published
    /// translation the registry has of them.
    fn analysed_with(
        &self,
        package: &Package,
        settings: &Settings,
        sourced: &BTreeSet<String>,
    ) -> Result<Whole, String> {
        let out = self.out(package, &settings.back_end)?;
        let sourced = sourced.iter().cloned().collect::<Vec<_>>().join(" ");
        let forced = serde_json::to_string(&settings.config.forced)
            .map_err(|error| format!("cannot pass on what `[island]` sets aside: {error}"))?;
        let translation = serde_json::to_string(&settings.translation)
            .map_err(|error| format!("cannot pass on what `[translation]` decides: {error}"))?;
        let capabilities = serde_json::to_string(&settings.capabilities)
            .map_err(|error| format!("cannot keep the back end's capabilities: {error}"))?;
        let features = settings.config.features.join(",");
        let islands = match settings.islands {
            Islands::Enabled => "islands",
            Islands::Disabled => "no islands",
        };
        let purpose = self.purpose.setting();
        // Packages are analysed together whatever features each enables, which cargo tells apart.
        let directory = self
            .target_dir
            .join("cache")
            .join(freshness::configuration_key(&[
                &settings.back_end,
                islands,
                &translation,
                &purpose,
                &sourced,
            ]));
        // The dependencies are analysed for what the back end can do, and the package's crates are
        // generated by it.
        let stamp = freshness::stamp(
            &[],
            &[
                freshness::ANALYSIS_SOURCES,
                islands,
                &capabilities,
                &translation,
                &Registry::text()?,
                &purpose,
            ],
        )?;
        let host = rustc_session::config::host_tuple();
        let mut analysis = Analysis::open(&directory, host, &stamp)?;
        let links = analysis.links();
        let files = analysis.package(&package.name);
        let plugin = settings.plugin.clone().linking(Some(links.clone()));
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
                &package.crates().join(" "),
                &features,
                &forced,
                match decided {
                    StringCapacity::Observed => "observed",
                    StringCapacity::Unobserved => "unobserved",
                },
            ],
        )?;
        let arguments = self.arguments(package, &directory, &features);
        let target = directory.join(host);
        let clean = |name: &str| forget_package(&target.join("debug"), name);
        let told = Session {
            settings,
            sourced: &sourced,
            plugin: &plugin,
            capabilities: &capabilities,
            forced: &forced,
            translation: &translation,
            links: &links,
        };
        let first = Told::first(decided);
        let mut program =
            analysis.ready_package(&package.name, &package_stamp, first.clone(), &clean)?;
        // What an earlier build told a package whose sources changed since may be of code it no
        // longer has.
        let mut from_earlier = !program.addressed.is_empty();
        let (checked, dependencies) = loop {
            write_told(&files.told(), &program)?;
            let checked = check::analyse(
                &|| self.check(package, &arguments, &files, &told),
                &package.manifest_path,
                &files,
                &target,
            )?;
            let Some(checked) = checked else {
                return Ok(Whole::Failed);
            };
            if unnamed::report(package, files.directory())? {
                return Ok(Whole::Failed);
            }
            // What one crate of the program decides is decided for every other: one told
            // otherwise, as one analysed before it, is analysed again knowing it.
            let next = if from_earlier && checked.renewed {
                first.clone()
            } else {
                match self.generated(package, &told, &files, &out, &first)? {
                    Settled::Failed => return Ok(Whole::Failed),
                    Settled::Sourced(more) => return Ok(Whole::Sourced(more)),
                    Settled::Alike(dependencies) => break (checked, dependencies),
                    Settled::Apart(next) if next.adds_to(&program) => next,
                    Settled::Apart(_) => {
                        return Err(format!(
                            "rydshift: the crates of `{}` do not agree on what the program decides, told all of it; this is a bug in rydshift",
                            package.name
                        ));
                    }
                }
            };
            from_earlier = false;
            analysis.restart_package(&package.name, &package_stamp, &next, &clean)?;
            program = next;
        };
        Ok(Whole::Analysed(Box::new(Analysed {
            name: package.name.clone(),
            directory,
            manifests: files.manifests(),
            checked,
            out,
            dependencies,
            platforms: platforms_written(&settings.capabilities.hosts),
            back_end: plugin,
            binaries: package.binaries(),
            arguments,
            island_jobs: settings.config.island_jobs,
        })))
    }

    /// Where the build writes `package` for the back end `back_end`. What is there by default is
    /// rydshift's own, and is emptied, so what an earlier build wrote there is no module of this
    /// one.
    fn out(&self, package: &Package, back_end: &str) -> Result<PathBuf, String> {
        let out = match &self.out {
            Some(out) => out.clone(),
            None => self
                .purpose
                .default_out(self.extent, &self.target_dir, back_end),
        };
        let out = match self.extent {
            Extent::Package => out,
            Extent::Workspace => out.join(&package.name),
        };
        if self.out.is_none() {
            remove_directory(&out)?;
        }
        Ok(out)
    }

    /// The arguments every cargo run for `package` takes, building in `directory`.
    fn arguments(&self, package: &Package, directory: &Path, features: &str) -> Vec<String> {
        let mut arguments = vec![
            "-p".to_owned(),
            package.name.clone(),
            "--target-dir".to_owned(),
            directory.display().to_string(),
        ];
        if let Some(manifest_path) = self.manifest_path {
            arguments.push("--manifest-path".to_owned());
            arguments.push(manifest_path.display().to_string());
        }
        if !features.is_empty() {
            arguments.push("--features".to_owned());
            arguments.push(features.to_owned());
        }
        arguments
    }

    /// The cargo run that analyses `package`. The crates are analysed for the
    /// host, named as a target: a crate built for it is translated, and a build script, a proc
    /// macro and what only they use are not.
    fn check(
        &self,
        package: &Package,
        arguments: &[String],
        files: &PackageFiles,
        told: &Session<'_>,
    ) -> Process {
        let mut check = self.toolchain.cargo();
        check
            .arg("check")
            .args(arguments)
            .args(package_arguments(&package.name))
            .args(host_arguments())
            .args(["--target", rustc_session::config::host_tuple()])
            .arg(FORMAT)
            .env("RUSTC_WRAPPER", &self.exe)
            .env_remove("RUSTC_WORKSPACE_WRAPPER")
            .env(OUT_ENV, files.generated())
            .env(PACKAGE_ENV, &package.name)
            .env(MANIFESTS_ENV, files.manifests())
            .env(LINKS_ENV, told.links)
            .env(REACH_ENV, files.reach())
            .env(TOLD_ENV, files.told())
            .env(SOURCED_ENV, told.sourced)
            .env(NAMESAKES_ENV, self.metadata.namesakes().join(" "))
            .env(ISLANDS_ENV, told.forced)
            .env(TRANSLATION_ENV, told.translation)
            .env(PLUGIN_ENV, told.plugin.path())
            .env(CAPABILITIES_ENV, told.capabilities)
            .env_remove(ISLAND_ENV);
        match told.settings.islands {
            Islands::Enabled => check.env(OPT_IN_ENV, "1"),
            Islands::Disabled => check.env_remove(OPT_IN_ENV),
        };
        match self.purpose {
            Purpose::Generate => check.env_remove(PACKAGED_ENV).env_remove(PUBLISHED_ENV),
            // Only the library is packaged: a binary is not something to import.
            Purpose::Package { name, specifier } => check
                .arg("--lib")
                .env(PACKAGED_ENV, files.packaged())
                .env(PUBLISHED_ENV, specifier.as_ref().unwrap_or(name)),
        };
        check
    }

    /// Puts together what `package`'s crates generated, and generates what they reach of its
    /// dependencies, or describes the package it is made into. What each crate found is decided for
    /// the program from `first` on: the dependencies are generated until they agree on it.
    fn generated(
        &self,
        package: &Package,
        told: &Session<'_>,
        files: &PackageFiles,
        out: &Path,
        first: &Told,
    ) -> Result<Settled, String> {
        let (settings, links, plugin) = (told.settings, told.links, told.plugin);
        let reaches = read_reach(&files.reach())?;
        let mut program = reaches.iter().fold(first.clone(), |program, crate_reach| {
            program.with(&crate_reach.found)
        });
        let apart = |program: &Told| {
            reaches
                .iter()
                .any(|crate_reach| crate_reach.found.differs(program))
        };
        let sourced_by = |program: &Told| {
            let linked = reaches.iter().flat_map(|crate_reach| &crate_reach.linked);
            sourced(
                links,
                &settings.back_end,
                linked.copied(),
                &program.addressed,
            )
        };
        match self.purpose {
            Purpose::Generate => {
                let islands = loop {
                    let more = sourced_by(&program)?;
                    if !more.is_empty() {
                        return Ok(Settled::Sourced(more));
                    }
                    let reach = files.reach();
                    let generated = dependencies::generate(links, &reach, out, plugin, &program)?;
                    if generated.failed {
                        generated.report();
                        return Ok(Settled::Failed);
                    }
                    if generated.addressed == program.addressed {
                        generated.report();
                        break generated.islands;
                    }
                    program.addressed = generated.addressed;
                };
                if apart(&program) {
                    return Ok(Settled::Apart(program));
                }
                place_generated(&files.generated(), out)?;
                Ok(Settled::Alike(islands))
            }
            Purpose::Package { name, specifier } => {
                // A package imports what it uses of its dependencies, each published.
                let more = sourced_by(&program)?;
                if !more.is_empty() {
                    return Err(format!(
                        "rydshift: the package reads the addresses of references that the published translations it imports hold as values in their types, their traits or what they call: {}",
                        more.into_iter().collect::<Vec<_>>().join(", ")
                    ));
                }
                if apart(&program) {
                    return Ok(Settled::Apart(program));
                }
                place_generated(&files.generated(), out)?;
                let library = package.library().ok_or_else(|| {
                    format!(
                        "rydshift: the package `{}` has no library to package",
                        package.name
                    )
                })?;
                packaging::finish(&packaging::Packaged {
                    crate_name: &library,
                    name,
                    version: &package.version,
                    license: package.license.as_deref(),
                    specifier: specifier.as_deref(),
                    back_end: plugin,
                    links,
                    reach: &files.reach(),
                    packaged: &files.packaged(),
                    out,
                    interface: settings.translation.interface(),
                    generator: Generator::of(&settings.capabilities),
                })?;
                dependencies::published(links, &files.reach()).map(Settled::Alike)
            }
        }
    }
}
