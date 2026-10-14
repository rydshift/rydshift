//! The rustc session that compiles an island: the crate as it is, with an export for each
//! island function and what the exports stand on written into the source as it is read.

use std::collections::BTreeMap;
use std::io;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::Arc;

use rustc_driver::Compilation;
use rustc_interface::interface::{Compiler, Config};
use rustc_middle::ty::TyCtxt;
use rustc_span::source_map::{FileLoader, RealFileLoader};

use super::read_manifest;
use crate::island::manifest::{Injection, Manifest, inject};
use crate::resolve::classify::layout::layout_facts;

/// Reads source files from disk, and writes into the ones the manifest names.
struct Loader {
    /// What is written into each file, by the file as it is found on disk.
    injections: BTreeMap<PathBuf, Vec<Injection>>,
}

impl Loader {
    fn new(manifest: &Manifest) -> Self {
        let mut injections: BTreeMap<PathBuf, Vec<Injection>> = BTreeMap::new();
        for injection in &manifest.injections {
            injections
                .entry(injection.file.clone())
                .or_default()
                .push(injection.clone());
        }
        Loader { injections }
    }
}

impl FileLoader for Loader {
    fn file_exists(&self, path: &Path) -> bool {
        RealFileLoader.file_exists(path)
    }

    fn read_file(&self, path: &Path) -> io::Result<String> {
        let text = RealFileLoader.read_file(path)?;
        match self.injections.get(&std::fs::canonicalize(path)?) {
            Some(injections) => inject(text, injections)
                .map_err(|misplaced| io::Error::other(format!("rydshift: {misplaced}"))),
            None => Ok(text),
        }
    }

    fn read_binary_file(&self, path: &Path) -> io::Result<Arc<[u8]>> {
        RealFileLoader.read_binary_file(path)
    }

    fn current_directory(&self) -> io::Result<PathBuf> {
        RealFileLoader.current_directory()
    }
}

struct Callbacks {
    manifest: Manifest,
    /// The loader, until the session takes it.
    loader: Option<Loader>,
    failed: bool,
}

impl rustc_driver::Callbacks for Callbacks {
    fn config(&mut self, config: &mut Config) {
        if let Some(loader) = self.loader.take() {
            config.file_loader = Some(Box::new(loader));
        }
    }

    fn after_crate_root_parsing(
        &mut self,
        compiler: &Compiler,
        _krate: &mut rustc_ast::Crate,
    ) -> Compilation {
        let session = &compiler.sess;
        let same = session.overflow_checks() == self.manifest.overflow_checks
            && session.opts.debug_assertions == self.manifest.debug_assertions;
        if same {
            return Compilation::Continue;
        }
        session.dcx().err(
            "rydshift: the island is not compiled with the overflow checks and debug assertions the crate was analysed with",
        );
        self.failed = true;
        Compilation::Stop
    }

    fn after_analysis<'tcx>(&mut self, _compiler: &Compiler, tcx: TyCtxt<'tcx>) -> Compilation {
        if tcx.dcx().has_errors().is_some() {
            return Compilation::Stop;
        }
        // A type is laid out for the island's target here, and was laid out for another when
        // the crate was analysed.
        for (fact, span) in layout_facts(tcx) {
            let disagreement = self
                .manifest
                .layouts
                .iter()
                .filter(|analysed| fact.is_asked_where(analysed))
                .find_map(|analysed| fact.disagreement(analysed));
            if let Some(message) = disagreement {
                tcx.dcx().span_err(span, message);
                self.failed = true;
            }
        }
        if self.failed {
            Compilation::Stop
        } else {
            Compilation::Continue
        }
    }
}

/// Compiles the island of the crate these rustc arguments name, as the manifest at
/// `manifest` says.
pub(in crate::driver) fn run(mut args: Vec<String>, manifest: &Path) -> ExitCode {
    let manifest = match read_manifest(manifest) {
        Ok(manifest) => manifest,
        Err(message) => {
            eprintln!("error: {message}");
            return ExitCode::FAILURE;
        }
    };
    // The crate's lints ran when it was analysed, and what is written into it is not the
    // crate's to answer for.
    if !args.iter().any(|argument| argument == "--cap-lints") {
        args.extend(["--cap-lints".to_string(), "allow".to_string()]);
    }
    // The bodies are read again after analysis, for what they ask of layouts.
    args.push("-Zno-steal-thir".to_string());
    let mut callbacks = Callbacks {
        loader: Some(Loader::new(&manifest)),
        manifest,
        failed: false,
    };
    let code =
        rustc_driver::catch_with_exit_code(|| rustc_driver::run_compiler(&args, &mut callbacks));
    if callbacks.failed {
        return ExitCode::FAILURE;
    }
    code
}
