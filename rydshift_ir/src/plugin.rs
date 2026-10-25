//! The contract between the driver and a back end in a process of its own: one request on the
//! back end's standard input and one answer on its standard output, each JSON. The back end's
//! `main` is `serve`. A crate crosses without the crates it links, which the back end reads from
//! where each was kept, as the driver did.

use std::cell::RefCell;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::ExitCode;

use serde::{Deserialize, Serialize};

use crate::Crate;
use crate::backend::{
    Backend, BuiltIsland, Capabilities, Described, Diagnostics, GeneratedCrate, IslandTarget,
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

/// What a back end reports, kept to be answered with.
#[derive(Default)]
struct Kept(RefCell<Vec<Reported>>);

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
fn answer(back_end: &dyn Backend, request: Request) -> Result<Answer, String> {
    match request {
        Request::Capabilities => Ok(Answer::Capabilities(Box::new(back_end.capabilities()?))),
        Request::Generate(generate) => {
            let Generate {
                mut krate,
                links,
                linked,
                items,
            } = *generate;
            match &links {
                Some(links) => krate.relink(links, &linked)?,
                None if linked.is_empty() => {}
                None => {
                    return Err(
                        "rydshift: a crate that links others was handed over without where they are kept"
                            .to_owned(),
                    );
                }
            }
            let kept = Kept::default();
            let generated = back_end.generate_crate(krate, &kept, &items)?;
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
            files: &package.files,
        })?)),
    }
}

/// Answers the request on standard input with the back end `make` makes for the build's options,
/// on standard output.
pub fn serve<B: Backend>(make: impl FnOnce(Options) -> B) -> ExitCode {
    let mut input = Vec::new();
    if let Err(error) = std::io::stdin().lock().read_to_end(&mut input) {
        eprintln!("error: cannot read the request: {error}");
        return ExitCode::FAILURE;
    }
    let envelope: Envelope = match serde_json::from_slice(&input) {
        Ok(envelope) => envelope,
        Err(error) => {
            eprintln!("error: cannot read the request: {error}");
            return ExitCode::FAILURE;
        }
    };
    drop(input);
    let back_end = make(envelope.options);
    let answered = answer(&back_end, envelope.request).unwrap_or_else(Answer::Failed);
    let mut output = std::io::BufWriter::new(std::io::stdout().lock());
    let written = serde_json::to_writer(&mut output, &answered)
        .map_err(|error| error.to_string())
        .and_then(|()| output.flush().map_err(|error| error.to_string()));
    match written {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("error: cannot write the answer: {error}");
            ExitCode::FAILURE
        }
    }
}
