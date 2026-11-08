//! The steps of `verify`, each a check the repository holds itself to, in the order a full run
//! takes them, and the commands each runs.

use std::path::Path;
use std::process::Command;

use serde::{Deserialize, Serialize};

/// Whether a run may rewrite the tree.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Fixes {
    /// Format the code and accept the snapshots the parity suite keeps, then check.
    Apply,
    /// Leave the tree as it is and report.
    Check,
}

/// How a parity suite step is run: whole, or going on with an earlier attempt at it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Attempt {
    /// Every part of the suite.
    Whole,
    /// The parts a stopped attempt did not finish (`test-runner --resume`).
    Stopped,
    /// What a finished attempt failed (`test-runner --failed`).
    Failed,
}

/// A step, by the name `--pipeline` takes.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
#[serde(rename_all = "kebab-case")]
pub(crate) enum Step {
    Fmt,
    Build,
    Mirror,
    MirrorSwift,
    MirrorSwiftAborting,
    Typescript,
    Swift,
    Snapshots,
    Clippy,
    Unit,
    Playground,
}

impl Step {
    /// Every step, in the order a full run takes them: what builds before what uses it, and
    /// the snapshots after the suites, which keep the code they compare.
    pub(crate) const ALL: [Step; 11] = [
        Step::Fmt,
        Step::Build,
        Step::Mirror,
        Step::MirrorSwift,
        Step::MirrorSwiftAborting,
        Step::Typescript,
        Step::Swift,
        Step::Snapshots,
        Step::Clippy,
        Step::Unit,
        Step::Playground,
    ];

    /// The name `--pipeline` takes.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Step::Fmt => "fmt",
            Step::Build => "build",
            Step::Mirror => "mirror",
            Step::MirrorSwift => "mirror-swift",
            Step::MirrorSwiftAborting => "mirror-swift-aborting",
            Step::Typescript => "typescript",
            Step::Swift => "swift",
            Step::Snapshots => "snapshots",
            Step::Clippy => "clippy",
            Step::Unit => "unit",
            Step::Playground => "playground",
        }
    }

    /// Whether the step readies the tree for the others: a resumed run takes it again, as
    /// what was fixed since has to be formatted and built before anything is checked.
    pub(crate) const fn readies(self) -> bool {
        match self {
            Step::Fmt | Step::Build => true,
            Step::Mirror
            | Step::MirrorSwift
            | Step::MirrorSwiftAborting
            | Step::Typescript
            | Step::Swift
            | Step::Snapshots
            | Step::Clippy
            | Step::Unit
            | Step::Playground => false,
        }
    }

    pub(crate) fn parse(name: &str) -> Option<Step> {
        Step::ALL.into_iter().find(|step| step.name() == name)
    }

    pub(crate) const fn label(self) -> &'static str {
        match self {
            Step::Fmt => "rustfmt",
            Step::Build => "the workspace, the TypeScript runtime and the aborting runtime",
            Step::Mirror => "the TypeScript runtime's tests",
            Step::MirrorSwift => "the Swift runtime's tests",
            Step::MirrorSwiftAborting => "the aborting Swift runtime's tests",
            Step::Typescript => "the parity suite, TypeScript",
            Step::Swift => "the parity suite, Swift",
            Step::Snapshots => "the generated code's snapshots",
            Step::Clippy => "clippy, every target and feature",
            Step::Unit => "unit tests and the gates on the tree",
            Step::Playground => "the vanilla playground in Chromium, Firefox and WebKit",
        }
    }

    /// Runs the step from `root`; whether it passed.
    pub(crate) fn run(self, root: &Path, fixes: Fixes, attempt: Attempt) -> bool {
        let command = |program: &str, arguments: &[&str]| {
            let mut made = Command::new(program);
            made.args(arguments).current_dir(root);
            made
        };
        let pixi = |task: &str| command("pixi", &["run", task]);
        match self {
            Step::Fmt => match fixes {
                Fixes::Apply => passes(command("cargo", &["fmt", "--all"])),
                Fixes::Check => passes(command("cargo", &["fmt", "--all", "--", "--check"])),
            },
            // The aborting runtime is written from the runtime, as the formatted code from
            // the code: a run that may change the tree writes it, and the unit step checks it.
            Step::Build => {
                passes(pixi("build"))
                    && passes(pixi("build:mirror"))
                    && (fixes == Fixes::Check || passes(pixi("generate:aborting")))
            }
            Step::Mirror => passes(pixi("test:mirror")),
            Step::MirrorSwift => passes(pixi("test:mirror-swift")),
            Step::MirrorSwiftAborting => passes(pixi("test:mirror-swift-aborting")),
            Step::Typescript => passes(suite(root, "typescript", attempt)),
            Step::Swift => passes(suite(root, "swift", attempt)),
            Step::Snapshots => {
                let mut snapshots =
                    command("cargo", &["test", "-p", "tooling", "--test", "generated"]);
                if fixes == Fixes::Apply {
                    snapshots.env("INSTA_UPDATE", "always");
                }
                passes(snapshots)
            }
            Step::Clippy => passes(command(
                "cargo",
                &[
                    "clippy",
                    "--workspace",
                    "--all-targets",
                    "--all-features",
                    "--",
                    "-D",
                    "warnings",
                ],
            )),
            Step::Unit => passes(pixi("test:unit")),
            Step::Playground => {
                let playground = root.join("playground/vanilla");
                let in_playground = |arguments: &[&str]| {
                    let mut made = Command::new("pixi");
                    made.args(arguments).current_dir(&playground);
                    made
                };
                passes(in_playground(&[
                    "run",
                    "deno",
                    "run",
                    "-A",
                    "scripts/transpile.ts",
                ])) && passes(in_playground(&["run", "npx", "playwright", "test"]))
            }
        }
    }
}

/// The parity suite of `back_end`, whole or going on with an earlier attempt.
fn suite(root: &Path, back_end: &str, attempt: Attempt) -> Command {
    let mut runner = Command::new(root.join("target/debug/test-runner"));
    runner.current_dir(root);
    match attempt {
        Attempt::Whole => runner.args(["--backend", back_end]),
        Attempt::Stopped => runner.arg("--resume"),
        Attempt::Failed => runner.args(["--backend", back_end, "--failed"]),
    };
    runner
}

/// Runs `command` with the terminal's streams; whether it succeeded.
fn passes(mut command: Command) -> bool {
    match command.status() {
        Ok(status) => status.success(),
        Err(error) => {
            eprintln!("verify: cannot run {:?}: {error}", command.get_program());
            false
        }
    }
}
