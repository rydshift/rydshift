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
    Advisories,
    Build,
    Mirror,
    MirrorSwift,
    MirrorSwiftAborting,
    Parity,
    Snapshots,
    Clippy,
    Unit,
}

impl Step {
    /// Every step, in the order a full run takes them: what builds before what uses it, and
    /// the snapshots after the suites, which keep the code they compare.
    pub(crate) const ALL: [Step; 10] = [
        Step::Fmt,
        Step::Advisories,
        Step::Build,
        Step::Mirror,
        Step::MirrorSwift,
        Step::MirrorSwiftAborting,
        Step::Parity,
        Step::Snapshots,
        Step::Clippy,
        Step::Unit,
    ];

    /// The name `--pipeline` takes.
    pub(crate) const fn name(self) -> &'static str {
        match self {
            Step::Fmt => "fmt",
            Step::Advisories => "advisories",
            Step::Build => "build",
            Step::Mirror => "mirror",
            Step::MirrorSwift => "mirror-swift",
            Step::MirrorSwiftAborting => "mirror-swift-aborting",
            Step::Parity => "parity",
            Step::Snapshots => "snapshots",
            Step::Clippy => "clippy",
            Step::Unit => "unit",
        }
    }

    /// Whether the step readies the tree for the others: a resumed run takes it again, as
    /// what was fixed since has to be formatted and built before anything is checked.
    pub(crate) const fn readies(self) -> bool {
        match self {
            Step::Fmt | Step::Build => true,
            Step::Advisories
            | Step::Mirror
            | Step::MirrorSwift
            | Step::MirrorSwiftAborting
            | Step::Parity
            | Step::Snapshots
            | Step::Clippy
            | Step::Unit => false,
        }
    }

    /// The steps whose output this one checks: a resumed run that takes one of them takes this
    /// one again, as the snapshots compare the code the suites keep.
    pub(crate) const fn checks_output_of(self) -> &'static [Step] {
        match self {
            Step::Snapshots => &[Step::Parity],
            Step::Fmt
            | Step::Advisories
            | Step::Build
            | Step::Mirror
            | Step::MirrorSwift
            | Step::MirrorSwiftAborting
            | Step::Parity
            | Step::Clippy
            | Step::Unit => &[],
        }
    }

    pub(crate) fn parse(name: &str) -> Option<Step> {
        Step::ALL.into_iter().find(|step| step.name() == name)
    }

    pub(crate) const fn label(self) -> &'static str {
        match self {
            Step::Fmt => "rustfmt",
            Step::Advisories => "the dependencies' advisories and yanked releases",
            Step::Build => {
                "the workspace, the TypeScript runtime, the island probe and the aborting runtime"
            }
            Step::Mirror => "the TypeScript runtime's tests",
            Step::MirrorSwift => "the Swift runtime's tests",
            Step::MirrorSwiftAborting => "the aborting Swift runtime's tests",
            Step::Parity => "the parity suite and the projects, every back end",
            Step::Snapshots => "the generated code's snapshots",
            Step::Clippy => "clippy, biome and swiftlint",
            Step::Unit => "unit tests and the gates on the tree",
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
        // A task whose dependencies the build step has built.
        let built = |task: &str| command("pixi", &["run", "--skip-deps", task]);
        match self {
            Step::Fmt => match fixes {
                Fixes::Apply => passes(command("cargo", &["fmt", "--all"])),
                Fixes::Check => passes(command("cargo", &["fmt", "--all", "--", "--check"])),
            },
            Step::Advisories => passes(pixi("check:advisories")),
            // The aborting runtime is written from the runtime, as the formatted code from
            // the code: a run that may change the tree writes what of it is stale, and the unit
            // step checks it.
            Step::Build => {
                passes(pixi("build"))
                    && passes(pixi("build:mirror"))
                    && passes(built("build:island-probe"))
                    && (fixes == Fixes::Check || passes(pixi("generate:aborting")))
            }
            Step::Mirror => passes(built("test:mirror")),
            Step::MirrorSwift => passes(pixi("test:mirror-swift")),
            Step::MirrorSwiftAborting => passes(pixi("test:mirror-swift-aborting")),
            // Every back end in one run, which runs each native entry once for all of them.
            Step::Parity => passes(suite(root, attempt)),
            Step::Snapshots => {
                let mut snapshots = pixi("test:snapshots");
                if fixes == Fixes::Apply {
                    snapshots.env("INSTA_UPDATE", "always");
                }
                passes(snapshots)
            }
            Step::Clippy => {
                passes(command(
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
                )) && passes(pixi("lint:ts"))
                    && passes(pixi("lint:swift"))
            }
            Step::Unit => passes(built("test:unit")),
        }
    }
}

/// The parity suite of every back end, whole or going on with an earlier attempt.
fn suite(root: &Path, attempt: Attempt) -> Command {
    let mut runner = Command::new(root.join("target/debug/test-runner"));
    runner.current_dir(root);
    match attempt {
        Attempt::Whole => {}
        Attempt::Stopped => {
            runner.arg("--resume");
        }
        Attempt::Failed => {
            runner.arg("--failed");
        }
    }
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
