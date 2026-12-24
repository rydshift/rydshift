//! The cargo rustc wrapper, and the file `compile` is given.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::{Command as Process, ExitCode};

use rustc_driver::Compilation;
use rydshift_ir::backend::Capabilities;
use rydshift_ir::capacity::StringCapacity;
use rydshift_ir::decisions::Chosen;
use rydshift_ir::island::manifest::{Unit, unit_name};
use rydshift_ir::island::path::Forced;
use rydshift_ir::island::shim::values::Families;
use rydshift_ir::link::ItemPath;
use rydshift_ir::places::PublishedAddressed;
use rydshift_ir::plugin::{Islands, Options};
use rydshift_ir::translation::{Declared, Translation};
use rydshift_ir::{Origin, Release};

use super::back_end::{self, Plugin};
use super::build::sourced::named;
use super::callbacks::{Callbacks, Packaging, Role, is_binary_crate_args, run_rustc};
use super::island::file::FileCrate;
use super::island::session;
use super::registry::{Generator, Registry};
use super::resume::{read_told, remove_directory, remove_file};
use super::roles::{is_package, mark, record_unit};
use super::toolchain::Toolchain;
use super::unnamed::{self, Unnamed};
use super::{
    CrateKind, ISLAND_ENV, ISLANDS_ENV, LINKS_ENV, MANIFESTS_ENV, OPT_IN_ENV, OUT_ENV,
    PACKAGED_ENV, PUBLISHED_ENV, REACH_ENV, SOURCED_ENV, TOLD_ENV, TRANSLATION_ENV,
};
use crate::pipeline::settled::Told;

/// Invoked by cargo in place of rustc, as `<wrapper> <rustc> <rustc args...>`.
pub fn run_as_wrapper(args: &[String]) -> ExitCode {
    let [_, rustc_and_args @ ..] = args else {
        eprintln!("error: the rustc wrapper was run without a compiler");
        return ExitCode::FAILURE;
    };
    let Some((rustc, rustc_args)) = rustc_and_args.split_first() else {
        eprintln!("error: the rustc wrapper was run without a compiler");
        return ExitCode::FAILURE;
    };
    if let Err(message) = super::kept::keep(rustc_and_args) {
        eprintln!("error: {message}");
        return ExitCode::FAILURE;
    }
    let out = std::env::var_os(OUT_ENV).map(PathBuf::from);
    let options = Options {
        islands: if std::env::var_os(OPT_IN_ENV).is_some() {
            Islands::Enabled
        } else {
            Islands::Disabled
        },
    };
    let compiled = compiled(rustc_args);
    // An island is compiled with what its manifests write into the package's crates and into
    // the dependencies whose island functions it holds.
    if let (Some(_), Some(manifests)) = (&compiled, std::env::var_os(ISLAND_ENV)) {
        return session::run(rustc_and_args.to_vec(), Path::new(&manifests));
    }
    let links = std::env::var_os(LINKS_ENV).map(PathBuf::from);
    // Only a crate rydshift analyses is classified against the back end.
    let generating = match &compiled {
        Some(compiled) => match generating_with(options, links.clone(), compiled.crate_name) {
            Ok(generating) => Some(generating),
            Err(message) => {
                eprintln!("error: {message}");
                return ExitCode::FAILURE;
            }
        },
        None => None,
    };
    let role = match (compiled, out) {
        (_, _) if std::env::var_os(ISLAND_ENV).is_some() => None,
        (
            Some(Compiled {
                unit: BuildUnit::Package,
                crate_name,
            }),
            Some(out),
        ) => match forced_for(crate_name).and_then(|forced| {
            let kept_as = kept_as(rustc_args, crate_name);
            made_by_this_unit(&out, rustc_args, &kept_as)?;
            let packaging = packaging(rustc_args)?;
            // A crate that has no island any more keeps no manifest in place of the last one.
            if let Some(manifests) = std::env::var_os(MANIFESTS_ENV) {
                remove_file(&Path::new(&manifests).join(format!("{kept_as}.json")))?;
            }
            let told = std::env::var_os(TOLD_ENV).map_or_else(
                || Ok(Told::first(StringCapacity::Unobserved)),
                |file| read_told(Path::new(&file)),
            )?;
            Ok((forced, packaging, told, own_directory(&out, &kept_as)?))
        }) {
            Ok((forced, packaging, told, out)) => Some(Role::Package {
                out,
                forced,
                manifests: std::env::var_os(MANIFESTS_ENV).map(PathBuf::from),
                reach: std::env::var_os(REACH_ENV).map(PathBuf::from),
                packaging,
                told,
            }),
            Err(message) => {
                eprintln!("error: {message}");
                return ExitCode::FAILURE;
            }
        },
        (
            Some(Compiled {
                unit: BuildUnit::Dependency,
                crate_name,
            }),
            Some(_),
        ) if links.is_some() => {
            let Some(generating) = &generating else {
                return ExitCode::FAILURE;
            };
            let generator = Generator::of(&generating.capabilities);
            let interface = generating.translation.interface();
            match dependency_origin(rustc_args, crate_name, &interface, generator) {
                Ok((origin, absent, addressed)) => Some(Role::Dependency {
                    origin,
                    absent,
                    addressed,
                }),
                Err(message) => {
                    eprintln!("error: {message}");
                    return ExitCode::FAILURE;
                }
            }
        }
        _ => None,
    };
    let unnamed = match (&role, value_of(rustc_args, "--crate-name")) {
        (Some(Role::Package { out, .. }), Some(name)) if unnamed::is_shared(name) => out
            .parent()
            .and_then(Path::parent)
            .map_or(Unnamed::Refused, |package| {
                Unnamed::Kept(unnamed::kept_at(package, &kept_as(rustc_args, name)))
            }),
        (Some(Role::Dependency { .. }), Some(name)) if unnamed::is_shared(name) => Unnamed::Noted,
        (_, _) => Unnamed::Refused,
    };
    match (role, generating) {
        (Some(role), Some(generating)) => run_rustc(
            rustc_and_args.to_vec(),
            Callbacks {
                role,
                back_end: generating.plugin,
                translation: generating.translation,
                unnamed,
                links,
                after: Compilation::Continue,
                failed: false,
                island_values: Families::default(),
                rerun: false,
            },
        ),
        (None, _) | (_, None) => compiled_unchanged(rustc, rustc_args),
    }
}

/// What the library these rustc arguments compile is packaged as, where the build packages it.
fn packaging(rustc_args: &[String]) -> Result<Option<Packaging>, String> {
    let Some(kept) = std::env::var_os(PACKAGED_ENV) else {
        return Ok(None);
    };
    Ok(Some(Packaging {
        kept: PathBuf::from(kept),
        features: features(rustc_args),
        published: Release {
            specifier: std::env::var(PUBLISHED_ENV)
                .map_err(|error| format!("rydshift: cannot read {PUBLISHED_ENV}: {error}"))?,
            version: std::env::var("CARGO_PKG_VERSION").map_err(|error| {
                format!("rydshift: cargo compiles the library without its version: {error}")
            })?,
        },
    }))
}

/// The name the package's files have for its crate `crate_name`, which these rustc arguments
/// compile.
fn kept_as(rustc_args: &[String], crate_name: &str) -> String {
    let unit = if is_binary_crate_args(rustc_args) {
        Unit::Binary
    } else {
        Unit::Library
    };
    unit_name(unit, crate_name)
}

/// Marks the unit these rustc arguments are of as the package's, and says beside `generated` that
/// the crate's files are the ones it makes.
fn made_by_this_unit(generated: &Path, rustc_args: &[String], kept_as: &str) -> Result<(), String> {
    let (Some(out_dir), Some(package)) = (value_of(rustc_args, "--out-dir"), generated.parent())
    else {
        return Err(format!(
            "rydshift: cargo compiles `{kept_as}` with no output directory"
        ));
    };
    mark(Path::new(out_dir))?;
    record_unit(package, kept_as, Path::new(out_dir))
}

/// The directory under `generated` of the code of the crate kept as `kept_as`, emptied of what an
/// earlier session of it generated.
fn own_directory(generated: &Path, kept_as: &str) -> Result<PathBuf, String> {
    let directory = generated.join(kept_as);
    remove_directory(&directory)?;
    Ok(directory)
}

/// Runs `rustc` on `args` in place of the wrapper, which holds no memory while it compiles, where
/// the system can replace a process; elsewhere as a child, whose exit is the wrapper's.
pub(super) fn compiled_unchanged(rustc: &str, args: &[String]) -> ExitCode {
    let mut process = Process::new(rustc);
    process.args(args);
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        let error = process.exec();
        eprintln!("error: cannot run rustc: {error}");
        ExitCode::FAILURE
    }
    #[cfg(not(unix))]
    match process.status() {
        Ok(status) if status.success() => ExitCode::SUCCESS,
        Ok(status) => ExitCode::from(u8::try_from(status.code().unwrap_or(1)).unwrap_or(1)),
        Err(error) => {
            eprintln!("error: cannot run rustc: {error}");
            ExitCode::FAILURE
        }
    }
}

/// What a session that analyses a crate generates with: the build's back end, what it can do,
/// and what decides the crate's translation.
struct Generating {
    plugin: Plugin,
    capabilities: Capabilities,
    translation: Translation,
}

/// What the session of the crate `crate_name` generates with, its crates keeping their IR in
/// `links`.
fn generating_with(
    options: Options,
    links: Option<PathBuf>,
    crate_name: &str,
) -> Result<Generating, String> {
    let plugin = Plugin::of_build(options)?.linking(links);
    let capabilities = plugin.validated_capabilities()?;
    let translation = translation_for(crate_name, &capabilities.decisions)?;
    Ok(Generating {
        plugin,
        capabilities,
        translation,
    })
}

/// What `[island]` sets aside of the crate `crate_name`.
fn forced_for(crate_name: &str) -> Result<Forced, String> {
    let Some(written) = std::env::var_os(ISLANDS_ENV) else {
        return Ok(Forced::default());
    };
    let forced: Forced = serde_json::from_str(&written.to_string_lossy())
        .map_err(|error| format!("cannot read what `[island]` sets aside: {error}"))?;
    Ok(forced.of_crate(crate_name))
}

/// What `[translation]` decides of the crate `crate_name`.
fn translation_for(crate_name: &str, declared: &[Declared]) -> Result<Translation, String> {
    let Some(written) = std::env::var_os(TRANSLATION_ENV) else {
        return Ok(Translation::of_back_end(declared.to_vec()));
    };
    let translation: Translation = serde_json::from_str(&written.to_string_lossy())
        .map_err(|error| format!("cannot read what `[translation]` decides: {error}"))?;
    Ok(translation.of_crate(crate_name))
}

/// A crate a rustc invocation of a build compiles, which rydshift analyses.
struct Compiled<'args> {
    unit: BuildUnit,
    crate_name: &'args str,
}

/// What a rustc invocation of a build compiles, of what rydshift analyses.
#[derive(Clone, Copy, PartialEq, Eq)]
enum BuildUnit {
    /// A library or a binary of the package being translated.
    Package,
    /// A crate the package depends on, compiled for the build's target.
    Dependency,
}

/// The value rustc is given for `flag`.
fn value_of<'args>(rustc_args: &'args [String], flag: &str) -> Option<&'args String> {
    rustc_args
        .iter()
        .skip_while(|argument| *argument != flag)
        .nth(1)
}

/// What these rustc arguments compile, when rydshift analyses it. A build script and a proc
/// macro run at build time and are compiled normally, and so is whatever only they use, which
/// cargo compiles for the host and not for the build's target. Source read from standard input
/// is cargo asking rustc what it knows of a target, and compiles no crate.
fn compiled(rustc_args: &[String]) -> Option<Compiled<'_>> {
    let crate_name = value_of(rustc_args, "--crate-name")?;
    if rustc_args.iter().any(|argument| argument == "-")
        || crate_name.starts_with("build_script_")
        || value_of(rustc_args, "--crate-type").is_some_and(|crate_type| crate_type == "proc-macro")
    {
        return None;
    }
    let unit = if is_package() {
        BuildUnit::Package
    } else if value_of(rustc_args, "--target").is_some() {
        BuildUnit::Dependency
    } else {
        return None;
    };
    Some(Compiled { unit, crate_name })
}

/// Where the generated code of the dependency these rustc arguments compile is: the package
/// the registry has a translation of it in, with the items that translation does not have and
/// what its functions keep of shared references, or else a directory of the output named for the
/// crate and its version. Once rustc exposes the stable crate key, the callback appends it so
/// distinct instances never share an output path.
fn dependency_origin(
    rustc_args: &[String],
    crate_name: &str,
    interface: &Chosen,
    generator: Generator<'_>,
) -> Result<(Origin, BTreeSet<ItemPath>, PublishedAddressed), String> {
    let version = std::env::var("CARGO_PKG_VERSION").map_err(|error| {
        format!(
            "rydshift: cargo compiles the dependency `{crate_name}` without its version: {error}"
        )
    })?;
    let sourced = std::env::var(SOURCED_ENV).is_ok_and(|sourced| {
        let own = named(crate_name, &version);
        sourced.split(' ').any(|one| one == own)
    });
    let registry = Registry::load()?;
    let published = registry
        .find(
            crate_name,
            &version,
            &features(rustc_args),
            interface,
            generator,
        )
        .filter(|_| !sourced);
    match published {
        Some(entry) => Ok((
            Origin::Published(Release {
                specifier: entry.specifier.clone(),
                version,
            }),
            entry.absent()?,
            entry.addressed()?,
        )),
        None => Ok((
            Origin::Dependency {
                directory: format!("{crate_name}-{version}"),
            },
            BTreeSet::new(),
            PublishedAddressed::default(),
        )),
    }
}

/// The features these rustc arguments enable, which cargo hands rustc as `feature` cfgs.
pub(super) fn features(rustc_args: &[String]) -> Vec<String> {
    rustc_args
        .iter()
        .zip(rustc_args.iter().skip(1))
        .filter(|(flag, _)| *flag == "--cfg")
        .filter_map(|(_, cfg)| {
            cfg.strip_prefix("feature=\"")?
                .strip_suffix('"')
                .map(str::to_owned)
        })
        .collect()
}

/// `rydshift compile`: the file is analysed here, as a crate of its own. When something in
/// it needs an island, the island is built from a package written around the file.
pub(super) fn compile_file(
    file: &Path,
    kind: CrateKind,
    back_end: &str,
    islands: Islands,
    out: &Path,
) -> ExitCode {
    let plugin = match Plugin::named(back_end, Options { islands }) {
        Ok(plugin) => plugin,
        Err(message) => {
            eprintln!("error: {message}");
            return ExitCode::FAILURE;
        }
    };
    let capabilities = match back_end::named_capabilities(&plugin, back_end) {
        Ok(capabilities) => capabilities,
        Err(message) => {
            eprintln!("error: {message}");
            return ExitCode::FAILURE;
        }
    };
    let crate_type = match kind {
        CrateKind::Library => "lib",
        CrateKind::Binary => "bin",
    };
    let alone = match FileCrate::of(file, kind, back_end, out) {
        Ok(alone) => alone,
        Err(message) => {
            eprintln!("error: {message}");
            return ExitCode::FAILURE;
        }
    };
    if let Err(message) = alone.clear_manifests() {
        eprintln!("error: {message}");
        return ExitCode::FAILURE;
    }
    let args = vec![
        "rustc".to_string(),
        alone.file.display().to_string(),
        "--crate-name".to_string(),
        alone.crate_name.clone(),
        "--crate-type".to_string(),
        crate_type.to_string(),
        "--edition".to_string(),
        "2024".to_string(),
    ];
    let callbacks = Callbacks {
        role: Role::Package {
            out: out.to_path_buf(),
            forced: Forced::default(),
            manifests: Some(alone.manifests()),
            reach: None,
            packaging: None,
            told: Told::first(StringCapacity::Unobserved),
        },
        back_end: plugin.clone(),
        translation: Translation::of_back_end(capabilities.decisions),
        unnamed: Unnamed::Refused,
        links: None,
        after: Compilation::Stop,
        island_values: Families::default(),
        rerun: false,
        failed: false,
    };
    let analysed = run_rustc(args, callbacks);
    if analysed != ExitCode::SUCCESS {
        return analysed;
    }
    let exe = match std::env::current_exe() {
        Ok(exe) => exe,
        Err(error) => {
            eprintln!("error: cannot locate the rydshift executable: {error}");
            return ExitCode::FAILURE;
        }
    };
    let built = Toolchain::linked()
        .and_then(|toolchain| alone.build_islands(&toolchain, &plugin, &exe, out));
    match built {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::FAILURE
        }
    }
}
