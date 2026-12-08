//! Each run of the wrapper kept, so that a crate whose analysis fails can be run again alone,
//! as cargo ran it, under a debugger: `rydshift-driver replay <file>`.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command as Process, ExitCode};

/// The directory the wrapper keeps each of its runs in, one file a crate, when it is set.
const KEEP_ENV: &str = "RYDSHIFT_KEEP_RUNS";

/// A run of the wrapper as cargo started it.
#[derive(serde::Serialize, serde::Deserialize)]
struct KeptRun {
    /// The wrapper's arguments: the compiler and its arguments.
    args: Vec<String>,
    env: BTreeMap<String, String>,
    directory: PathBuf,
}

/// Keeps the run of the wrapper with `args`, `<rustc> <rustc args...>`, where `KEEP_ENV` says,
/// as `<crate name>-<hash of the arguments>.json`.
pub(super) fn keep(args: &[String]) -> Result<(), String> {
    let Some(kept) = std::env::var_os(KEEP_ENV) else {
        return Ok(());
    };
    let env = std::env::vars_os()
        .map(
            |(name, value)| match (name.into_string(), value.into_string()) {
                (Ok(name), Ok(value)) => Ok((name, value)),
                (Err(name), _) | (Ok(_), Err(name)) => Err(format!(
                    "rydshift: cannot keep the run: the variable {} is not UTF-8",
                    name.to_string_lossy()
                )),
            },
        )
        .collect::<Result<BTreeMap<_, _>, _>>()?;
    let directory = std::env::current_dir()
        .map_err(|error| format!("rydshift: cannot keep the run: {error}"))?;
    let crate_name = args
        .iter()
        .skip_while(|argument| *argument != "--crate-name")
        .nth(1)
        .map_or("unnamed", String::as_str);
    let mut hasher = std::hash::DefaultHasher::new();
    std::hash::Hash::hash(args, &mut hasher);
    let path = Path::new(&kept).join(format!(
        "{crate_name}-{:016x}.json",
        std::hash::Hasher::finish(&hasher)
    ));
    let run = serde_json::to_vec_pretty(&KeptRun {
        args: args.to_vec(),
        env,
        directory,
    })
    .map_err(|error| format!("rydshift: cannot keep the run: {error}"))?;
    std::fs::create_dir_all(&kept)
        .and_then(|()| std::fs::write(&path, run))
        .map_err(|error| format!("rydshift: cannot write {}: {error}", path.display()))
}

/// Runs the wrapper again as the run kept in `file` ran, in its directory and with its
/// environment, keeping no run of its own.
pub(super) fn replay(file: &Path) -> Result<ExitCode, String> {
    let text =
        std::fs::read(file).map_err(|error| format!("cannot read {}: {error}", file.display()))?;
    let run: KeptRun = serde_json::from_slice(&text)
        .map_err(|error| format!("{} is not a kept run: {error}", file.display()))?;
    let driver = std::env::current_exe()
        .map_err(|error| format!("cannot find the driver to run: {error}"))?;
    let status = Process::new(driver)
        .args(&run.args)
        .env_clear()
        .envs(&run.env)
        .env_remove(KEEP_ENV)
        // They name the descriptors of cargo's jobserver, which a replay does not have open.
        .env_remove("CARGO_MAKEFLAGS")
        .env_remove("MAKEFLAGS")
        .env_remove("MFLAGS")
        // What the replay is asked to show of a panic, which the kept run may not have asked.
        .envs(std::env::var_os("RUST_BACKTRACE").map(|value| ("RUST_BACKTRACE", value)))
        .current_dir(&run.directory)
        .status()
        .map_err(|error| format!("cannot run the driver: {error}"))?;
    match status.code().map(u8::try_from) {
        Some(Ok(code)) => Ok(ExitCode::from(code)),
        Some(Err(_)) | None => Err(format!("the run ended with {status}")),
    }
}
