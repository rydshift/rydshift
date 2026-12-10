//! The back end a build generates with: a plugin, a process of its own that the driver asks one
//! request at a time (`rydshift_ir::plugin`), and what the driver holds its capabilities to
//! before anything is classified by them.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};

use rustc_session::config::Sysroot;
use rustc_target::spec::{Target, TargetTuple};
use rydshift_ir::Crate;
use rydshift_ir::backend::{
    BuiltIsland, Capabilities, Codegen, Described, Diagnostics, GeneratedCrate, IslandSupport,
    IslandTarget, Items, Package,
};
use rydshift_ir::plugin::{
    Answer, CheckIsland, Envelope, Generate, IR_VERSION, Installed, Options, PackageRequest,
    PluginSession, Request, ask,
};
use rydshift_ir::plugin::{INSTALLED_FILE, home};

use super::island::toolchain::spec::widened;

/// The plugin a build generates with, as a path to its executable.
pub(super) const PLUGIN_ENV: &str = "RYDSHIFT_PLUGIN";
/// A directory holding each back end's plugin as `rydshift-<name>`, as a cargo build of the
/// plugins' crates leaves them, read when `RYDSHIFT_PLUGIN` names none.
const PLUGIN_DIR_ENV: &str = "RYDSHIFT_PLUGIN_DIR";
/// A build's back end's capabilities, as JSON, which every session of it reads in place of
/// asking again.
pub(super) const CAPABILITIES_ENV: &str = "RYDSHIFT_CAPABILITIES";

/// A back end in a process of its own.
pub(super) struct Plugin {
    path: PathBuf,
    options: Options,
    /// Where the crates of the build keep their IR, which a crate crosses without.
    links: Option<PathBuf>,
    capabilities: OnceLock<Capabilities>,
    /// Whether `capabilities` have already been verified against rustc targets.
    validated: AtomicBool,
}

impl Clone for Plugin {
    fn clone(&self) -> Self {
        let capabilities = match self.capabilities.get() {
            Some(known) => OnceLock::from(known.clone()),
            None => OnceLock::new(),
        };
        Self {
            path: self.path.clone(),
            options: self.options,
            links: self.links.clone(),
            capabilities,
            validated: AtomicBool::new(self.validated.load(Ordering::Relaxed)),
        }
    }
}

impl Plugin {
    /// The plugin of the back end `name`, for a build with `options`: the one `RYDSHIFT_PLUGIN`
    /// names, the one of that name in `RYDSHIFT_PLUGIN_DIR`, or the one installed for it.
    pub(super) fn named(name: &str, options: Options) -> Result<Plugin, String> {
        let path = match (
            std::env::var_os(PLUGIN_ENV),
            std::env::var_os(PLUGIN_DIR_ENV),
        ) {
            (Some(path), _) => PathBuf::from(path),
            (None, Some(directory)) => in_directory(Path::new(&directory), name)?,
            (None, None) => installed(name)?,
        };
        // Every session of the build runs it, from wherever cargo runs the session.
        let path = std::path::absolute(&path)
            .map_err(|error| format!("cannot resolve {}: {error}", path.display()))?;
        Ok(Plugin {
            path,
            options,
            links: None,
            capabilities: OnceLock::new(),
            validated: AtomicBool::new(false),
        })
    }

    /// The plugin the build a session is of generates with, and the capabilities it kept of it.
    pub(super) fn of_build(options: Options) -> Result<Plugin, String> {
        let path = std::env::var_os(PLUGIN_ENV)
            .ok_or_else(|| format!("rydshift: the build named no plugin in {PLUGIN_ENV}"))?;
        let plugin = Plugin {
            path: PathBuf::from(path),
            options,
            links: None,
            capabilities: OnceLock::new(),
            validated: AtomicBool::new(false),
        };
        if let Some(kept) = std::env::var_os(CAPABILITIES_ENV) {
            let capabilities: Capabilities = serde_json::from_str(&kept.to_string_lossy())
                .map_err(|error| format!("cannot read the back end's capabilities: {error}"))?;
            // Only this function sets the cell, once, before anything asks; the parent build
            // already validated these capabilities against rustc.
            plugin.capabilities.get_or_init(|| capabilities);
            plugin.validated.store(true, Ordering::Relaxed);
        }
        Ok(plugin)
    }

    /// The same plugin, for crates that keep their IR in `links`.
    pub(super) fn linking(self, links: Option<PathBuf>) -> Plugin {
        Plugin { links, ..self }
    }

    /// The executable, whose bytes the analysis of a build depends on.
    pub(super) fn path(&self) -> &Path {
        &self.path
    }

    /// Validated capabilities of this plugin, skipping repeated rustc target checks once verified.
    pub(super) fn validated_capabilities(&self) -> Result<Capabilities, String> {
        let capabilities = self.capabilities()?;
        if self.validated.load(Ordering::Relaxed) {
            return Ok(capabilities);
        }
        validate_capabilities(&capabilities)?;
        self.validated.store(true, Ordering::Relaxed);
        Ok(capabilities)
    }

    /// Opens a persistent `--serve` worker session for this plugin.
    pub(super) fn session(&self) -> Result<PluginSession, String> {
        PluginSession::spawn(&self.path)
    }

    /// Transpiles `krate` through a live `session`, optionally writing output files directly into
    /// `output_dir` inside the plugin process.
    pub(super) fn transpile_crate_in(
        &self,
        session: &mut PluginSession,
        mut krate: Crate,
        diagnostics: &dyn Diagnostics,
        items: &Items,
        output_dir: Option<&Path>,
    ) -> Result<GeneratedCrate, String> {
        let linked = krate.unlink();
        let restore_bodies = self.links.is_some() && has_held_bodies(&krate.modules);
        let request = Request::Generate(Box::new(Generate {
            krate,
            links: self.links.clone(),
            linked,
            items: items.clone(),
            restore_bodies,
            output_dir: output_dir.map(Path::to_path_buf),
        }));
        let Answer::Generated {
            generated,
            reported,
        } = session.ask(&Envelope {
            options: self.options,
            request,
        })?
        else {
            return Err(unanswered("a crate's code"));
        };
        for report in reported {
            report.replay(diagnostics);
        }
        Ok(generated)
    }

    /// Asks `request`.
    fn ask(&self, request: Request) -> Result<Answer, String> {
        ask(
            &self.path,
            &Envelope {
                options: self.options,
                request,
            },
        )
    }
}

/// The executable of the plugin installed for the back end `name`, under the launcher's home.
fn installed(name: &str) -> Result<PathBuf, String> {
    let file = home()?.join(INSTALLED_FILE);
    let installed: Installed = match std::fs::read_to_string(&file) {
        Ok(text) => toml::from_str(&text).map_err(|error| {
            format!(
                "rydshift: the list of installed plugins at {} cannot be read: {error}",
                file.display()
            )
        })?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Installed::default(),
        Err(error) => return Err(format!("cannot read {}: {error}", file.display())),
    };
    installed.of(name).map(|plugin| plugin.path.clone()).ok_or_else(|| {
        format!(
            "rydshift: no plugin of the back end `{name}` is installed: install it with `cargo rydshift install <crate>`"
        )
    })
}

/// The plugin of the back end `name` in `directory`, named as its crate's executable is.
fn in_directory(directory: &Path, name: &str) -> Result<PathBuf, String> {
    let path = directory.join(format!("rydshift-{name}{}", std::env::consts::EXE_SUFFIX));
    if path.is_file() {
        Ok(path)
    } else {
        Err(format!(
            "rydshift: no plugin of the back end `{name}` is in {} ({PLUGIN_DIR_ENV}): it is looked for at {}",
            directory.display(),
            path.display()
        ))
    }
}

/// That the back end answered `asked` with another answer.
fn unanswered(asked: &str) -> String {
    format!("rydshift: the back end answered a request for {asked} with something else")
}

impl Codegen for Plugin {
    fn capabilities(&self) -> Result<Capabilities, String> {
        if let Some(capabilities) = self.capabilities.get() {
            return Ok(capabilities.clone());
        }
        let Answer::Capabilities(capabilities) = self.ask(Request::Capabilities)? else {
            return Err(unanswered("its capabilities"));
        };
        Ok(self.capabilities.get_or_init(|| *capabilities).clone())
    }

    fn transpile_crate(
        &self,
        mut krate: Crate,
        diagnostics: &dyn Diagnostics,
        items: &Items,
    ) -> Result<GeneratedCrate, String> {
        let linked = krate.unlink();
        let restore_bodies = self.links.is_some() && has_held_bodies(&krate.modules);
        let request = Request::Generate(Box::new(Generate {
            krate,
            links: self.links.clone(),
            linked,
            items: items.clone(),
            restore_bodies,
            output_dir: None,
        }));
        let Answer::Generated {
            generated,
            reported,
        } = self.ask(request)?
        else {
            return Err(unanswered("a crate's code"));
        };
        for report in reported {
            report.replay(diagnostics);
        }
        Ok(generated)
    }

    fn check_island(&self, island: &BuiltIsland<'_>) -> Result<(), String> {
        let request = Request::CheckIsland(CheckIsland {
            path: island.path.to_path_buf(),
            held: island
                .held
                .iter()
                .map(|manifest| (*manifest).clone())
                .collect(),
            target: island.target.clone(),
        });
        match self.ask(request)? {
            Answer::Checked => Ok(()),
            _ => Err(unanswered("the check of an island")),
        }
    }

    fn package(&self, package: &Package<'_>) -> Result<Described, String> {
        let request = Request::Package(PackageRequest {
            name: package.name.to_owned(),
            version: package.version.to_owned(),
            license: package.license.map(str::to_owned),
            files: package.files.to_vec(),
        });
        match self.ask(request)? {
            Answer::Packaged(described) => Ok(described),
            _ => Err(unanswered("what describes a package")),
        }
    }
}

/// The capabilities of `plugin`, the back end a build names `name`, as `capabilities` does.
pub(super) fn named_capabilities(plugin: &Plugin, name: &str) -> Result<Capabilities, String> {
    let capabilities = plugin.validated_capabilities()?;
    if capabilities.name == name {
        Ok(capabilities)
    } else {
        Err(format!(
            "rydshift: the plugin at {} is the back end `{}`, and the build names `{name}`",
            plugin.path().display(),
            capabilities.name
        ))
    }
}

/// The capabilities of `back_end`, built against the `rydshift_ir` of the driver, each target it
/// compiles islands for one rustc knows, with the pointers rustc says it has, or one the driver
/// makes of such a target: an island function's integers cross by that width.
pub(super) fn capabilities(back_end: &dyn Codegen) -> Result<Capabilities, String> {
    let capabilities = back_end.capabilities()?;
    validate_capabilities(&capabilities)?;
    Ok(capabilities)
}

fn validate_capabilities(capabilities: &Capabilities) -> Result<(), String> {
    if capabilities.ir_version != IR_VERSION {
        return Err(format!(
            "rydshift: the back end `{}` {} is built against rydshift_ir {}, and the driver against {IR_VERSION}",
            capabilities.name, capabilities.version, capabilities.ir_version
        ));
    }
    if let IslandSupport::Enabled(host) = &capabilities.islands {
        for target in [&host.target, &host.threaded] {
            held_to_rustc(target)?;
        }
    }
    Ok(())
}

/// Whether any function in `modules` keeps its body in the crate's on-disk bodies file.
fn has_held_bodies(modules: &[rydshift_ir::Module]) -> bool {
    let is_held = |function: &rydshift_ir::item::Function| {
        matches!(
            function.code,
            rydshift_ir::item::Code::Declared { held: Some(_), .. }
        )
    };
    modules.iter().any(|module| {
        module.items.iter().any(|item| match item {
            rydshift_ir::item::Item::Function(function) => is_held(function),
            rydshift_ir::item::Item::Impl(implementation) => {
                implementation.functions.iter().any(is_held)
            }
            rydshift_ir::item::Item::Trait(trait_item) => trait_item
                .methods
                .iter()
                .filter_map(|method| method.default.as_ref())
                .any(is_held),
            rydshift_ir::item::Item::Adt(_)
            | rydshift_ir::item::Item::TypeAlias(_)
            | rydshift_ir::item::Item::Constant(_) => false,
        })
    })
}

fn held_to_rustc(target: &IslandTarget) -> Result<(), String> {
    let sysroot = Sysroot::new(None).default;
    if let Some(base) = &target.widens {
        // Whether the target can be made at all, which no width of its atomics changes.
        let host = TargetTuple::from_tuple(rustc_session::config::host_tuple());
        let (host, _) = Target::search(&host, &sysroot, true)
            .map_err(|error| format!("rydshift: rustc does not know its own host: {error}"))?;
        return widened(target, base, host.max_atomic_width()).map(drop);
    }
    let (known, _) = Target::search(&TargetTuple::from_tuple(&target.triple), &sysroot, true)
        .map_err(|error| {
            format!(
                "rydshift: the back end compiles islands for `{}`, which rustc does not know: {error}",
                target.triple
            )
        })?;
    if u32::from(known.pointer_width) == target.pointer_width {
        Ok(())
    } else {
        Err(format!(
            "rydshift: the back end says a pointer is {} bits on `{}`, where rustc says it is {}",
            target.pointer_width, target.triple, known.pointer_width
        ))
    }
}
