//! The system the program's own crates are compiled for in a WebAssembly island: the one they were
//! analysed for, so an island function is the one the analysis read. Such an island's target is
//! WASI, whose host gives what the analysed system would, and a crate that asks `cfg(unix)` or the
//! name of its system would otherwise be compiled as another crate. The processor stays the
//! island's, whose instructions are WebAssembly's.
//!
//! rustc takes cfgs besides a target's and takes none of a target's away, so what the analysed
//! system lacks of WASI's is renamed where the crate's source asks for it. The dependencies are
//! WASI's, patched where that falls short (`patched.rs`, `copies.rs`).

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

use rustc_lexer::{FrontmatterAllowed, LiteralKind, TokenKind, tokenize};
use rustc_session::config::{Sysroot, host_tuple};
use rustc_span::create_session_if_not_set_then;
use rustc_span::edition::Edition;
use rustc_target::spec::{Target, TargetTuple};

use super::copies::is_copy;
use super::session::value_of;
use crate::driver::tool::for_target;

/// A cfg of a system: its name, and its value where it has one.
type SystemCfg = (&'static str, Option<String>);

/// What the cfgs of the analysed system and of the island's target differ in.
pub(super) struct AnalysedSystem {
    /// The analysed system's that the island's target lacks.
    added: Vec<SystemCfg>,
    /// The island's that the analysed system lacks.
    absent: Vec<SystemCfg>,
}

impl AnalysedSystem {
    /// The system of the crate rustc is given `args` for, where the crate is the program's own, of
    /// its workspace or a path beside it, and its island is WebAssembly. Cargo caps the lints of
    /// every crate that is not.
    pub fn of(args: &[String]) -> Result<Option<AnalysedSystem>, String> {
        let capped = args.iter().any(|argument| argument == "--cap-lints");
        let copied = std::env::var_os("CARGO_MANIFEST_DIR")
            .is_some_and(|directory| is_copy(Path::new(&directory)));
        if capped || copied || !for_target(args) {
            return Ok(None);
        }
        let Some(name) = value_of(args, "--target") else {
            return Ok(None);
        };
        let island = target(name)?;
        if !island.families.iter().any(|family| family == "wasm") {
            return Ok(None);
        }
        Ok(Some(AnalysedSystem::between(
            &cfgs(&target(host_tuple())?),
            &cfgs(&island),
        )))
    }

    fn between(analysed: &BTreeSet<SystemCfg>, island: &BTreeSet<SystemCfg>) -> AnalysedSystem {
        AnalysedSystem {
            added: analysed.difference(island).cloned().collect(),
            absent: island.difference(analysed).cloned().collect(),
        }
    }

    /// The arguments that give rustc the cfgs the island's target lacks, which it denies a user.
    pub fn arguments(&self) -> Vec<String> {
        self.added
            .iter()
            .map(|(name, value)| match value {
                Some(value) => format!("--cfg={name}=\"{value}\""),
                None => format!("--cfg={name}"),
            })
            .chain(["-Aexplicit_builtin_cfgs_in_flags".to_owned()])
            .collect()
    }

    /// `source` with each predicate that names a cfg the analysed system lacks naming a value no
    /// system has, as long as the one it replaces, so nothing of the source moves.
    pub fn reading(&self, source: String) -> String {
        let mut text = String::with_capacity(source.len());
        let mut tokens = Tokens::default();
        let mut offset = 0_usize;
        for token in tokenize(&source, FrontmatterAllowed::Yes) {
            let end = offset.saturating_add(usize::try_from(token.len).unwrap_or(usize::MAX));
            let written = source.get(offset..end).unwrap_or_default();
            offset = end;
            match tokens.value(token.kind, written) {
                Some((name, value)) if self.lacks(name, value) => {
                    text.push('"');
                    text.extend(std::iter::repeat_n('-', value.len()));
                    text.push('"');
                }
                Some(_) | None => text.push_str(written),
            }
        }
        text
    }

    fn lacks(&self, name: &str, value: &str) -> bool {
        self.absent
            .iter()
            .any(|(absent, given)| *absent == name && given.as_deref() == Some(value))
    }
}

/// The tokens just read, as far as they are the start of `name = "value"`.
#[derive(Default)]
struct Tokens<'source> {
    name: Option<&'source str>,
    equals: bool,
}

impl<'source> Tokens<'source> {
    /// The name and value the token `written` ends, where it is a string after `name =`.
    fn value(
        &mut self,
        kind: TokenKind,
        written: &'source str,
    ) -> Option<(&'source str, &'source str)> {
        match kind {
            TokenKind::Whitespace
            | TokenKind::LineComment { .. }
            | TokenKind::BlockComment { .. } => None,
            TokenKind::Ident => {
                *self = Tokens {
                    name: Some(written),
                    equals: false,
                };
                None
            }
            TokenKind::Eq if !self.equals => {
                self.equals = true;
                None
            }
            TokenKind::Literal {
                kind: LiteralKind::Str { terminated: true },
                suffix_start: _,
            } if self.equals => {
                let Tokens { name, equals: _ } = std::mem::take(self);
                let value = written.strip_prefix('"')?.strip_suffix('"')?;
                Some((name?, value))
            }
            _ => {
                *self = Tokens::default();
                None
            }
        }
    }
}

/// The target `name` is for rustc: one it knows, or the specification in the file `name`.
fn target(name: &str) -> Result<Target, String> {
    let unknown = |error: &dyn std::fmt::Display| {
        format!("rydshift: rustc does not know the target `{name}` of an island's crate: {error}")
    };
    let tuple = if name.ends_with(".json") {
        TargetTuple::from_path(Path::new(name)).map_err(|error| unknown(&error))?
    } else {
        TargetTuple::from_tuple(name)
    };
    let sysroot: PathBuf = Sysroot::new(None).default;
    Target::search(&tuple, &sysroot, true)
        .map(|(target, _)| target)
        .map_err(|error| unknown(&error))
}

/// The cfgs rustc gives a crate compiled for `target` that name its system.
fn cfgs(target: &Target) -> BTreeSet<SystemCfg> {
    // The vendor is given as a symbol alone, which is interned where a session is.
    let vendor = create_session_if_not_set_then(Edition::Edition2024, |_| {
        target.vendor_symbol().to_string()
    });
    let mut cfgs = BTreeSet::from([
        ("target_os", Some(target.os.desc().to_owned())),
        ("target_env", Some(target.env.desc().to_owned())),
        ("target_abi", Some(target.cfg_abi.desc().to_owned())),
        ("target_vendor", Some(vendor)),
    ]);
    for family in target.families.iter() {
        cfgs.insert(("target_family", Some(family.to_string())));
        match family.as_ref() {
            "unix" => {
                cfgs.insert(("unix", None));
            }
            "windows" => {
                cfgs.insert(("windows", None));
            }
            _ => {}
        }
    }
    cfgs
}

#[cfg(test)]
mod tests {
    use super::{AnalysedSystem, cfgs, target};

    fn linux_over_wasi() -> AnalysedSystem {
        AnalysedSystem::between(
            &cfgs(&target("x86_64-unknown-linux-gnu").expect("a target rustc knows")),
            &cfgs(&target("wasm32-wasip1-threads").expect("a target rustc knows")),
        )
    }

    #[test]
    fn an_islands_crate_is_given_the_system_it_was_analysed_for() {
        let arguments = linux_over_wasi().arguments();
        for cfg in [
            "--cfg=unix",
            "--cfg=target_family=\"unix\"",
            "--cfg=target_os=\"linux\"",
            "--cfg=target_env=\"gnu\"",
        ] {
            assert!(arguments.contains(&cfg.to_owned()), "{cfg}: {arguments:?}");
        }
        assert!(!arguments.iter().any(|argument| argument.contains("vendor")));
    }

    #[test]
    fn a_predicate_of_wasi_alone_is_renamed_in_place() {
        let source = "#[cfg(any(target_os = \"wasi\", target_family /* family */ =\"wasm\"))]\nfn wasi() {}\n#[cfg(target_os = \"linux\")]\nfn linux() {}\n";
        let read = linux_over_wasi().reading(source.to_owned());
        assert_eq!(
            read,
            "#[cfg(any(target_os = \"----\", target_family /* family */ =\"----\"))]\nfn wasi() {}\n#[cfg(target_os = \"linux\")]\nfn linux() {}\n"
        );
        assert_eq!(read.len(), source.len());
    }

    #[test]
    fn text_that_is_no_predicate_stays() {
        let source = "//! target_os = \"wasi\"\nconst TEXT: &str = \"target_os = \\\"wasi\\\"\";\nconst RAW: &str = r#\"target_os = \"wasi\"\"#;\nfn same(target_os: &str) -> bool { target_os == \"wasi\" }\n";
        assert_eq!(linux_over_wasi().reading(source.to_owned()), source);
    }
}
