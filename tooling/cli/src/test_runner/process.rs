//! Workspace discovery and timeout-bound child process execution.

use std::env;
use std::fs;
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use rydshift_ir::plugin::conformance::Description;

use super::arguments::RunnerError;
use super::held::Held;

pub(super) const RUN_TIMEOUT: Duration = Duration::from_secs(30);
pub(super) const TOOL_TIMEOUT: Duration = Duration::from_secs(300);
/// A build of a package runs cargo once for the analysis and once more for each island, each
/// optimized, while the suite's other builds share the machine.
pub(super) const BUILD_TIMEOUT: Duration = Duration::from_secs(900);
/// A back end's preparation builds each runtime it has, optimized and from nothing where the
/// target directory is empty.
pub(super) const PREPARE_TIMEOUT: Duration = Duration::from_secs(2700);
/// A back end's check compiles the whole output of a suite, optimized, and then each binary
/// and the program that runs its entries, as a variant's check compiles its own beside it.
pub(super) const CHECK_TIMEOUT: Duration = Duration::from_secs(2700);

#[derive(Clone)]
pub(super) struct ProcessOutput {
    pub(super) status: ExitStatus,
    pub(super) stdout: Vec<u8>,
    pub(super) stderr: Vec<u8>,
    pub(super) timed_out: bool,
}

fn is_root(path: &Path) -> bool {
    path.join("rydshift_driver").is_dir() && path.join("tooling/fixtures").is_dir()
}

pub(super) fn workspace_root() -> Result<PathBuf, RunnerError> {
    if let Some(value) = env::var_os("RYDSHIFT_ROOT") {
        let path = PathBuf::from(value);
        if !is_root(&path) {
            return Err(RunnerError::Message(format!(
                "RYDSHIFT_ROOT={} does not contain rydshift_driver/ and tooling/fixtures/",
                path.display()
            )));
        }
        return fs::canonicalize(&path).map_err(|error| {
            RunnerError::io(format!("failed to resolve {}", path.display()), error)
        });
    }
    let current = env::current_dir()
        .map_err(|error| RunnerError::io("failed to read current directory", error))?;
    for ancestor in current.ancestors() {
        if is_root(ancestor) {
            return fs::canonicalize(ancestor).map_err(|error| {
                RunnerError::io(format!("failed to resolve {}", ancestor.display()), error)
            });
        }
    }
    Err(RunnerError::Message(format!(
        "could not find the workspace root above {}; set RYDSHIFT_ROOT",
        current.display()
    )))
}

pub(super) fn required_binary(root: &Path, name: &str) -> Result<PathBuf, RunnerError> {
    let path = root
        .join("target/debug")
        .join(format!("{name}{}", env::consts::EXE_SUFFIX));
    if path.is_file() {
        Ok(path)
    } else {
        Err(RunnerError::Message(format!(
            "required binary {} is missing; run `pixi run build` first",
            path.display()
        )))
    }
}

/// The compiler as the runner runs it: the launcher, with the driver built in the tree.
#[derive(Clone)]
pub(super) struct Compiler {
    launcher: PathBuf,
    driver: PathBuf,
    /// Where a file compiled alone has its island built: under the tree's target directory,
    /// not the user's cache.
    compile_dir: PathBuf,
}

impl Compiler {
    pub(super) fn of(root: &Path) -> Result<Compiler, RunnerError> {
        Ok(Compiler {
            launcher: required_binary(root, "cargo-rydshift")?,
            driver: required_binary(root, "rydshift-driver")?,
            compile_dir: root.join("target").join("test-runner").join("compile"),
        })
    }

    /// A run of the compiler's `subcommand` with `back_end`, to be given its arguments.
    pub(super) fn command(&self, back_end: &BackEnd, subcommand: &str) -> Command {
        let mut command = Command::new(&self.launcher);
        command
            .arg(subcommand)
            .args(["--backend", &back_end.name])
            .env("RYDSHIFT_DRIVER", &self.driver)
            .env("RYDSHIFT_PLUGIN", &back_end.plugin)
            .env("RYDSHIFT_COMPILE_DIR", &self.compile_dir);
        command
    }
}

/// A back end the runner checks: its plugin, built in the tree, and what it says of its output.
pub(super) struct BackEnd {
    pub(super) name: String,
    plugin: PathBuf,
    pub(super) description: Description,
    /// What `docs/capabilities/` holds the back end to.
    pub(super) held: Held,
}

impl BackEnd {
    /// The back end `name`, whose plugin is `rydshift-<name>`.
    pub(super) fn of(root: &Path, name: &str, verbose: bool) -> Result<BackEnd, RunnerError> {
        let plugin = required_binary(root, &format!("rydshift-{name}"))?;
        let mut command = Command::new(&plugin);
        command.args(["conformance", "describe"]);
        let output = run_command(command, root, TOOL_TIMEOUT, verbose)?;
        if !output.status.success() || output.timed_out {
            return Err(RunnerError::Message(format!(
                "the back end `{name}` did not describe its output\n{}",
                process_failure(&output)
            )));
        }
        let description = serde_json::from_slice(&output.stdout).map_err(|error| {
            RunnerError::Message(format!(
                "the back end `{name}` described its output as what is not a description: {error}"
            ))
        })?;
        let held = Held::of(root, name, &description)?;
        Ok(BackEnd {
            name: name.to_owned(),
            plugin,
            description,
            held,
        })
    }

    /// A run of the plugin's conformance `command`, in the repository at `root`.
    pub(super) fn conformance(&self, command: &str, root: &Path) -> Command {
        let mut conformance = Command::new(&self.plugin);
        conformance
            .args(["conformance", command, "--root"])
            .arg(root);
        conformance
    }

    /// Where the runner keeps what is built for the back end under the name `name`.
    pub(super) fn output(&self, root: &Path, name: &str) -> PathBuf {
        root.join("target/conformance").join(&self.name).join(name)
    }
}

fn pipe_reader(
    mut pipe: impl Read + Send + 'static,
    description: &'static str,
) -> thread::JoinHandle<Result<Vec<u8>, RunnerError>> {
    thread::spawn(move || {
        let mut output = Vec::new();
        pipe.read_to_end(&mut output)
            .map_err(|error| RunnerError::io(format!("failed to read {description}"), error))?;
        Ok(output)
    })
}

fn join_reader(
    reader: thread::JoinHandle<Result<Vec<u8>, RunnerError>>,
    description: &str,
) -> Result<Vec<u8>, RunnerError> {
    match reader.join() {
        Ok(result) => result,
        Err(_) => Err(RunnerError::Message(format!(
            "{description} reader thread terminated unexpectedly"
        ))),
    }
}

/// What every program the runner runs reads on its standard input, then the end of it: the
/// same on each side, so what a program reads of it is compared as any output is.
const PROGRAM_STDIN: &[u8] = b"first line\nsecond line\nlast, with no newline";

pub(super) fn run_command(
    mut command: Command,
    root: &Path,
    timeout: Duration,
    verbose: bool,
) -> Result<ProcessOutput, RunnerError> {
    command
        .current_dir(root)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if verbose {
        println!("$ {command:?}");
    }
    let description = format!("{command:?}");
    let mut child = command
        .spawn()
        .map_err(|error| RunnerError::io(format!("failed to start {description}"), error))?;
    let stdout = child.stdout.take().ok_or_else(|| {
        RunnerError::Message(format!("failed to capture stdout for {description}"))
    })?;
    let stderr = child.stderr.take().ok_or_else(|| {
        RunnerError::Message(format!("failed to capture stderr for {description}"))
    })?;
    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| RunnerError::Message(format!("failed to open stdin for {description}")))?;
    let stdin_writer = thread::spawn(move || match stdin.write_all(PROGRAM_STDIN) {
        Ok(()) => Ok(()),
        // A program that ends without reading all of it closes the pipe, which is no failure.
        Err(error) if error.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        Err(error) => Err(RunnerError::io("failed to write subprocess stdin", error)),
    });
    let stdout_reader = pipe_reader(stdout, "subprocess stdout");
    let stderr_reader = pipe_reader(stderr, "subprocess stderr");
    let started = Instant::now();
    let (status, timed_out) = loop {
        match child.try_wait().map_err(|error| {
            RunnerError::io(format!("failed while waiting for {description}"), error)
        })? {
            Some(status) => break (status, false),
            None if started.elapsed() >= timeout => {
                child.kill().map_err(|error| {
                    RunnerError::io(format!("failed to terminate {description}"), error)
                })?;
                let status = child.wait().map_err(|error| {
                    RunnerError::io(format!("failed to reap {description}"), error)
                })?;
                break (status, true);
            }
            None => thread::sleep(Duration::from_millis(10)),
        }
    };
    match stdin_writer.join() {
        Ok(written) => written?,
        Err(_) => {
            return Err(RunnerError::Message(format!(
                "the stdin writer of {description} terminated unexpectedly"
            )));
        }
    }
    Ok(ProcessOutput {
        status,
        stdout: join_reader(stdout_reader, "stdout")?,
        stderr: join_reader(stderr_reader, "stderr")?,
        timed_out,
    })
}

/// Removes `path` and everything in it; a directory that is not there is already removed.
pub(super) fn remove_directory(path: &Path) -> Result<(), RunnerError> {
    match fs::remove_dir_all(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(RunnerError::io(
            format!("failed to remove {}", path.display()),
            error,
        )),
    }
}

pub(super) fn text(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes).into_owned()
}

pub(super) fn process_failure(output: &ProcessOutput) -> String {
    format!(
        "status: {}{}\nstdout:\n{}\nstderr:\n{}",
        output.status,
        if output.timed_out { " (timed out)" } else { "" },
        text(&output.stdout),
        text(&output.stderr)
    )
}

pub(super) fn require_success(description: &str, output: ProcessOutput) -> Result<(), RunnerError> {
    if output.status.success() && !output.timed_out {
        Ok(())
    } else {
        Err(RunnerError::Message(format!(
            "{description} failed\n{}",
            process_failure(&output)
        )))
    }
}

/// A process that ran to the end with `code`, for tests of what the runner makes of one.
#[cfg(test)]
pub(super) fn finished(code: i32, stdout: &str, stderr: &str) -> ProcessOutput {
    use std::os::unix::process::ExitStatusExt;

    ProcessOutput {
        status: ExitStatus::from_raw(code << 8),
        stdout: stdout.as_bytes().to_vec(),
        stderr: stderr.as_bytes().to_vec(),
        timed_out: false,
    }
}
