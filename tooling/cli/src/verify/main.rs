//! `verify`: every check the repository holds itself to, as a pipeline of named steps. Each run
//! keeps its progress in `.verify/<id>.json`, so a run stopped partway, by a failure or by its
//! process ending, resumes with the steps that did not pass: a parity suite that was stopped
//! goes on where it stopped (`test-runner --resume`), and one that failed runs what failed
//! (`test-runner --failed`).
//!
//! A run formats the code and accepts the snapshots the parity suite keeps, then checks;
//! `--check` leaves the tree as it is and only reports.

mod record;
mod step;

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use record::{Outcome, RunRecord};
use step::{Attempt, Fixes, Step};

const USAGE: &str =
    "usage: verify [--check] [--fail-fast] [--pipeline <step,step,...> | --resume [<id>]]
steps: fmt, build, mirror, mirror-swift, mirror-swift-aborting, typescript, swift, snapshots, clippy, unit";

/// Where a run comes from.
enum Source {
    /// A new run of these steps, in order.
    Pipeline(Vec<Step>),
    /// An earlier run, by id, else the latest.
    Resume(Option<String>),
}

struct Options {
    source: Source,
    fixes: Fixes,
    fail_fast: bool,
}

fn parse(arguments: &[String]) -> Result<Options, String> {
    let mut fixes = Fixes::Apply;
    let mut fail_fast = false;
    let mut pipeline: Option<Vec<Step>> = None;
    let mut resume: Option<Option<String>> = None;
    let mut remaining = arguments.iter().peekable();
    while let Some(argument) = remaining.next() {
        match argument.as_str() {
            "--check" => fixes = Fixes::Check,
            "--fail-fast" => fail_fast = true,
            "--pipeline" => {
                let names = remaining
                    .next()
                    .ok_or_else(|| "--pipeline needs a list of steps".to_owned())?;
                let steps = names
                    .split(',')
                    .map(|name| {
                        Step::parse(name).ok_or_else(|| format!("no step is named `{name}`"))
                    })
                    .collect::<Result<Vec<Step>, String>>()?;
                pipeline = Some(steps);
            }
            "--resume" => {
                let id = remaining.next_if(|next| !next.starts_with('-')).cloned();
                resume = Some(id);
            }
            other => return Err(format!("unknown argument `{other}`\n{USAGE}")),
        }
    }
    let source = match (pipeline, resume) {
        (Some(_), Some(_)) => {
            return Err("--resume runs the steps of its run; name no --pipeline".to_owned());
        }
        (_, Some(id)) => Source::Resume(id),
        (Some(steps), None) => Source::Pipeline(steps),
        (None, None) => Source::Pipeline(Step::ALL.to_vec()),
    };
    Ok(Options {
        source,
        fixes,
        fail_fast,
    })
}

fn head_commit(root: &Path) -> Result<String, String> {
    let output = Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(root)
        .output()
        .map_err(|error| format!("cannot run git: {error}"))?;
    if !output.status.success() {
        return Err(format!(
            "git rev-parse HEAD failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}

/// The workspace root: two directories above the `cli` crate this is built from.
fn workspace_root() -> Result<PathBuf, String> {
    let cli = Path::new(env!("CARGO_MANIFEST_DIR"));
    cli.ancestors()
        .nth(2)
        .map(Path::to_path_buf)
        .ok_or_else(|| {
            format!(
                "{} is not two directories below the workspace root",
                cli.display()
            )
        })
}

fn verify(options: Options) -> Result<bool, String> {
    let root = workspace_root()?;
    let head = head_commit(&root)?;
    let mut record = match options.source {
        Source::Pipeline(steps) => RunRecord::start(&root, &steps, head)?,
        Source::Resume(id) => {
            let record = RunRecord::load(&root, id.as_deref())?;
            if record.commit != head {
                println!(
                    "resuming `{}`, begun on {}; HEAD is now {head}",
                    record.id, record.commit
                );
            }
            record
        }
    };
    println!("verify run `{}`", record.id);
    // A resumed run readies the tree again where anything is left to check in it.
    let unchecked = record
        .steps
        .iter()
        .any(|step| !step.step.readies() && step.outcome != Outcome::Passed);
    for position in 0..record.steps.len() {
        let Some((step, earlier)) = record
            .steps
            .get(position)
            .filter(|step| step.outcome != Outcome::Passed || (unchecked && step.step.readies()))
            .map(|step| (step.step, step.outcome))
        else {
            continue;
        };
        // A suite stopped partway goes on; one that failed runs what failed.
        let attempt = match earlier {
            Outcome::Running => Attempt::Stopped,
            Outcome::Failed => Attempt::Failed,
            Outcome::Pending | Outcome::Passed => Attempt::Whole,
        };
        record.set(&root, position, Outcome::Running)?;
        println!("\n=== {} ({}) ===", step.label(), step.name());
        let outcome = if step.run(&root, options.fixes, attempt) {
            Outcome::Passed
        } else {
            Outcome::Failed
        };
        record.set(&root, position, outcome)?;
        if outcome == Outcome::Failed && options.fail_fast {
            break;
        }
    }
    let unfinished: Vec<_> = record
        .steps
        .iter()
        .filter(|step| step.outcome != Outcome::Passed)
        .collect();
    if unfinished.is_empty() {
        println!("\n=== every step passed (run `{}`) ===", record.id);
        return Ok(true);
    }
    eprintln!(
        "\n=== verify failed: {} of {} steps ===",
        unfinished.len(),
        record.steps.len()
    );
    for step in &unfinished {
        let state = match step.outcome {
            Outcome::Failed => "FAIL",
            Outcome::Pending | Outcome::Running => "NOT RUN",
            Outcome::Passed => "PASS",
        };
        eprintln!("  {state}: {} ({})", step.step.label(), step.step.name());
    }
    eprintln!("resume with `pixi run verify --resume {}`", record.id);
    Ok(false)
}

fn main() -> ExitCode {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    if arguments
        .iter()
        .any(|argument| argument == "-h" || argument == "--help")
    {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    }
    let outcome = parse(&arguments).and_then(verify);
    match outcome {
        Ok(true) => ExitCode::SUCCESS,
        Ok(false) => ExitCode::FAILURE,
        Err(problem) => {
            eprintln!("verify: {problem}");
            ExitCode::FAILURE
        }
    }
}
