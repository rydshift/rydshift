//! The contract between the driver and a back end in a process of its own: one request on the
//! back end's standard input and one answer on its standard output, each JSON. The back end's
//! `main` is `serve`. A crate crosses without the crates it links, which the back end reads from
//! where each was kept, as the driver did.

pub mod conformance;
pub mod session;

pub use session::PluginSession;

use std::cell::RefCell;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode, Stdio};

use serde::{Deserialize, Serialize};

use crate::Crate;
use crate::backend::{
    BuiltIsland, Capabilities, Codegen, Described, Diagnostics, GeneratedCrate, IslandTarget,
    Items, Package,
};
use crate::island::manifest::Manifest;
use crate::symbol::{CrateKey, SpanId};

/// The version of `rydshift_ir` a back end is built against: the driver runs only one built
/// against its own.
pub const IR_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Whether the build opted in to islands for what the back end's language cannot express.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Islands {
    Disabled,
    Enabled,
}

/// What a build tells its back end.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Options {
    pub islands: Islands,
}

/// What the driver asks, with the build's options.
#[derive(Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Envelope {
    pub options: Options,
    pub request: Request,
}

/// One request.
#[derive(Serialize, Deserialize, Debug)]
pub enum Request {
    Capabilities,
    Generate(Box<Generate>),
    CheckIsland(CheckIsland),
    Package(PackageRequest),
}

/// Generate `items` of `krate`, which links the crates `linked` kept in `links`.
#[derive(Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct Generate {
    pub krate: Crate,
    pub links: Option<PathBuf>,
    pub linked: Vec<CrateKey>,
    pub items: Items,
    /// When true, the crate's function bodies remain on disk in `links` and are restored inside
    /// the plugin instead of serialized over the IPC pipe.
    #[serde(default)]
    pub restore_bodies: bool,
    /// When set, the plugin writes generated files directly into this directory when no errors
    /// were reported, and omits file contents from the IPC reply.
    #[serde(default)]
    pub output_dir: Option<PathBuf>,
}

/// Check the island at `path`, compiled for `target`, which holds the crates of `held`.
#[derive(Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct CheckIsland {
    pub path: PathBuf,
    pub held: Vec<Manifest>,
    pub target: IslandTarget,
}

/// Describe a package to the output language's registry.
#[derive(Serialize, Deserialize, Debug)]
#[serde(deny_unknown_fields)]
pub struct PackageRequest {
    pub name: String,
    pub version: String,
    pub license: Option<String>,
    pub files: Vec<PathBuf>,
}

/// One answer.
#[derive(Serialize, Deserialize, Debug)]
pub enum Answer {
    Capabilities(Box<Capabilities>),
    Generated {
        generated: GeneratedCrate,
        reported: Vec<Reported>,
    },
    Checked,
    Packaged(Described),
    /// The request could not be answered.
    Failed(String),
}

/// What the back end reported while it generated.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub enum Reported {
    Error { span: SpanId, message: String },
    Unplaced { message: String },
    Note { span: SpanId, message: String },
}

impl Reported {
    /// Reports this again through `diagnostics`.
    pub fn replay(self, diagnostics: &dyn Diagnostics) {
        match self {
            Reported::Error { span, message } => diagnostics.error(span, message),
            Reported::Unplaced { message } => diagnostics.error_unplaced(message),
            Reported::Note { span, message } => diagnostics.note(span, message),
        }
    }
}

/// What a back end reports, kept to be answered with, or reported once it is known to stand.
#[derive(Default)]
pub struct Kept(RefCell<Vec<Reported>>);

impl Kept {
    /// Reports what was kept through `diagnostics`.
    pub fn replay(self, diagnostics: &dyn Diagnostics) {
        for report in self.0.into_inner() {
            report.replay(diagnostics);
        }
    }

    fn has_errors(&self) -> bool {
        self.0
            .borrow()
            .iter()
            .any(|report| matches!(report, Reported::Error { .. } | Reported::Unplaced { .. }))
    }
}

impl Diagnostics for Kept {
    fn error(&self, span: SpanId, message: String) {
        self.0.borrow_mut().push(Reported::Error { span, message });
    }

    fn error_unplaced(&self, message: String) {
        self.0.borrow_mut().push(Reported::Unplaced { message });
    }

    fn note(&self, span: SpanId, message: String) {
        self.0.borrow_mut().push(Reported::Note { span, message });
    }
}

/// Answers `request` with `back_end`.
fn answer(back_end: &dyn Codegen, request: Request) -> Result<Answer, String> {
    match request {
        Request::Capabilities => Ok(Answer::Capabilities(Box::new(back_end.capabilities()?))),
        Request::Generate(generate) => {
            let Generate {
                mut krate,
                links,
                linked,
                items,
                restore_bodies,
                output_dir,
            } = *generate;
            let back_end_name = back_end.capabilities()?.name;
            match &links {
                Some(links) => {
                    krate.relink(links, &linked)?;
                    for linked in &mut krate.linked {
                        linked.addressed =
                            crate::link::read_addressed(links, linked.key, &back_end_name)?;
                    }
                    // A dependency is generated after the crates that link it, which hold what its
                    // generation whole kept, and with what the program keeps.
                    if matches!(items, Items::Reached(_)) {
                        let own = crate::link::read_addressed(links, krate.key, &back_end_name)?;
                        krate.addressed = krate.addressed.joined(&own);
                    }
                    if restore_bodies {
                        crate::link::restore_bodies_for(
                            links,
                            krate.key,
                            &mut krate.modules,
                            &items,
                        )?;
                    }
                }
                None if linked.is_empty() && !restore_bodies => {}
                None => {
                    return Err(
                        "rydshift: a crate that links others was handed over without where they are kept"
                            .to_owned(),
                    );
                }
            }
            let kept = Kept::default();
            let key = krate.key;
            let whole = matches!(items, Items::All);
            let mut generated = back_end.transpile_crate(krate, &kept, &items)?;
            // What a program that reaches part of a dependency keeps is that program's alone.
            if let Some(links) = &links
                && whole
                && !kept.has_errors()
            {
                crate::link::write_addressed(links, key, &back_end_name, &generated.addressed)?;
            }
            if let Some(dir) = output_dir
                && !kept.has_errors()
            {
                for file in &mut generated.files {
                    let path = dir.join(&file.path);
                    path.parent()
                        .map_or(Ok(()), std::fs::create_dir_all)
                        .and_then(|()| std::fs::write(&path, &file.code))
                        .map_err(|error| {
                            format!("rydshift: cannot write {}: {error}", path.display())
                        })?;
                    file.code.clear();
                }
            }
            Ok(Answer::Generated {
                generated,
                reported: kept.0.into_inner(),
            })
        }
        Request::CheckIsland(check) => {
            let bytes = std::fs::read(&check.path)
                .map_err(|error| format!("cannot read {}: {error}", check.path.display()))?;
            let held: Vec<&Manifest> = check.held.iter().collect();
            back_end.check_island(&BuiltIsland {
                path: &check.path,
                bytes: &bytes,
                held: &held,
                target: &check.target,
            })?;
            Ok(Answer::Checked)
        }
        Request::Package(package) => Ok(Answer::Packaged(back_end.package(&Package {
            name: &package.name,
            version: &package.version,
            license: package.license.as_deref(),
            files: &package.files,
        })?)),
    }
}

/// Asks the plugin at `path` `envelope`, and gives its answer, or why there is none. A plugin is
/// given no deadline: what it does is bounded by what it is handed, as what rustc compiles is.
pub fn ask(path: &Path, envelope: Envelope) -> Result<Answer, String> {
    // A proof the request holds in many places is written once, and read back shared.
    let bytes = crate::shared::sharing(|| crate::wire::to_vec(&envelope))
        .map_err(|error| format!("cannot write the request to the back end: {error}"))?;
    drop(envelope);
    let mut child = Command::new(path)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| {
            format!(
                "rydshift: cannot run the back end at {}: {error}",
                path.display()
            )
        })?;
    let mut input = child
        .stdin
        .take()
        .ok_or("rydshift: the back end's input was not opened")?;
    // Written beside the reading of its answer, so neither waits on a full pipe.
    let writer = std::thread::spawn(move || input.write_all(&bytes));
    let output = child.wait_with_output().map_err(|error| {
        format!(
            "rydshift: the back end at {} cannot be waited on: {error}",
            path.display()
        )
    })?;
    let written = writer.join().map_err(|payload| {
        drop(payload);
        "rydshift: the request to the back end was not written".to_owned()
    })?;
    if !output.status.success() {
        return Err(format!(
            "rydshift: the back end at {} failed ({}): {}",
            path.display(),
            output.status,
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    written.map_err(|error| format!("cannot write the request to the back end: {error}"))?;
    match crate::wire::from_slice(&output.stdout) {
        Ok(Answer::Failed(message)) => Err(message),
        Ok(answer) => Ok(answer),
        Err(error) => Err(format!(
            "rydshift: the back end at {} answered what is not an answer: {error}",
            path.display()
        )),
    }
}

/// Where the launcher keeps what it installs, which it names to the driver it runs.
pub const HOME_ENV: &str = "RYDSHIFT_HOME";

/// Where the launcher keeps what it installs: where `RYDSHIFT_HOME` says, by default `rydshift`
/// in cargo's home.
pub fn home() -> Result<std::path::PathBuf, String> {
    if let Some(home) = std::env::var_os(HOME_ENV) {
        return Ok(std::path::PathBuf::from(home));
    }
    let cargo = match std::env::var_os("CARGO_HOME") {
        Some(cargo) => std::path::PathBuf::from(cargo),
        None => std::env::home_dir()
            .ok_or("rydshift: there is no home directory to keep the driver in: set RYDSHIFT_HOME")?
            .join(".cargo"),
    };
    Ok(cargo.join("rydshift"))
}

/// The file under the launcher's home the installed plugins are listed in.
pub const INSTALLED_FILE: &str = "plugins.toml";

/// The plugins installed, by the back end each is.
#[derive(Serialize, Deserialize, Clone, Default, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub struct Installed {
    #[serde(default, rename = "plugin")]
    pub plugins: Vec<InstalledPlugin>,
}

/// One plugin installed.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct InstalledPlugin {
    /// The back end it is, by the name a build names it by.
    pub back_end: String,
    /// The crate it was built from, and its version.
    #[serde(rename = "crate")]
    pub krate: String,
    pub version: String,
    /// Its executable.
    pub path: PathBuf,
    /// The `rydshift_ir` it is built against.
    pub ir_version: String,
}

impl Installed {
    /// The plugin of the back end `name`.
    pub fn of(&self, name: &str) -> Option<&InstalledPlugin> {
        self.plugins.iter().find(|plugin| plugin.back_end == name)
    }
}

/// The stack of the thread a back end answers on: reading the IR and generating from it recurse as
/// deep as it nests, which a body of many statements makes deep.
const STACK: usize = 1 << 30;

/// Answers the request on standard input with the back end `make` makes for the build's options,
/// on standard output, on a thread whose stack holds as deep a program as the IR nests. With
/// `--serve`, serves length-prefixed binary frames in a loop until EOF.
pub fn serve<B: Codegen>(make: impl Fn(Options) -> B + Send) -> ExitCode {
    let persistent = std::env::args().skip(1).any(|arg| arg == "--serve");
    std::thread::scope(|scope| {
        let answering = std::thread::Builder::new()
            .name("back end".to_owned())
            .stack_size(STACK)
            .spawn_scoped(scope, move || {
                if persistent {
                    session::serve_loop(make)
                } else {
                    answer_request(make)
                }
            });
        match answering.map(|thread| thread.join()) {
            Ok(Ok(code)) => code,
            Ok(Err(_)) => {
                eprintln!("error: the back end's thread panicked");
                ExitCode::FAILURE
            }
            Err(error) => {
                eprintln!("error: cannot start the back end's thread: {error}");
                ExitCode::FAILURE
            }
        }
    })
}

/// Reads the request on standard input and writes its answer on standard output.
fn answer_request<B: Codegen>(make: impl FnOnce(Options) -> B) -> ExitCode {
    let mut input = Vec::new();
    if let Err(error) = std::io::stdin().lock().read_to_end(&mut input) {
        eprintln!("error: cannot read the request: {error}");
        return ExitCode::FAILURE;
    }
    let read = crate::shared::sharing(|| crate::wire::from_slice::<Envelope>(&input));
    let envelope = match read {
        Ok(envelope) => envelope,
        Err(error) => {
            eprintln!("error: cannot read the request: {error}");
            return ExitCode::FAILURE;
        }
    };
    drop(input);
    let back_end = make(envelope.options);
    let answered = answer(&back_end, envelope.request).unwrap_or_else(Answer::Failed);
    let bytes = match crate::wire::to_vec(&answered) {
        Ok(bytes) => bytes,
        Err(error) => {
            eprintln!("error: cannot write the answer: {error}");
            return ExitCode::FAILURE;
        }
    };
    let mut output = std::io::stdout().lock();
    let written = output
        .write_all(&bytes)
        .and_then(|()| output.flush())
        .map_err(|error| error.to_string());
    match written {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: cannot write the answer: {error}");
            ExitCode::FAILURE
        }
    }
}
