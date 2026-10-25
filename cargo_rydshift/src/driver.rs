//! The driver: where it is, how it is installed where it is not, and how it is run, with the
//! library path that finds its toolchain's compiler.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use crate::toolchain::CHANNEL;

/// Names a driver to run in place of the one installed for this launcher.
const DRIVER_ENV: &str = "RYDSHIFT_DRIVER";
/// Where the launcher keeps what it installs, by default `rydshift` in cargo's home.
const HOME_ENV: &str = "RYDSHIFT_HOME";

/// The version of the launcher, which installs the driver of the same.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// The variable the dynamic linker finds libraries by, where the compiler's own is.
#[cfg(target_os = "macos")]
const LIBRARY_PATH: &str = "DYLD_FALLBACK_LIBRARY_PATH";
#[cfg(target_os = "windows")]
const LIBRARY_PATH: &str = "PATH";
#[cfg(not(any(target_os = "macos", target_os = "windows")))]
const LIBRARY_PATH: &str = "LD_LIBRARY_PATH";

/// Where the launcher keeps what it installs.
fn home() -> Result<PathBuf, String> {
    if let Some(home) = std::env::var_os(HOME_ENV) {
        return Ok(PathBuf::from(home));
    }
    let cargo = match std::env::var_os("CARGO_HOME") {
        Some(cargo) => PathBuf::from(cargo),
        None => std::env::home_dir()
            .ok_or("rydshift: there is no home directory to keep the driver in: set RYDSHIFT_HOME")?
            .join(".cargo"),
    };
    Ok(cargo.join("rydshift"))
}

/// The driver to run: the one `RYDSHIFT_DRIVER` names, or the one installed for this launcher,
/// which is installed first where it is not.
fn located() -> Result<PathBuf, String> {
    if let Some(driver) = std::env::var_os(DRIVER_ENV) {
        return Ok(PathBuf::from(driver));
    }
    let root = home()?.join("driver").join(VERSION);
    let driver = root
        .join("bin")
        .join(format!("rydshift-driver{}", std::env::consts::EXE_SUFFIX));
    if driver.is_file() {
        return Ok(driver);
    }
    eprintln!("note: installing the rydshift driver {VERSION}");
    let status = Command::new("rustup")
        .args([
            "run",
            CHANNEL,
            "cargo",
            "install",
            "rydshift_driver",
            "--locked",
        ])
        .args(["--version", &format!("={VERSION}")])
        .arg("--root")
        .arg(&root)
        .status()
        .map_err(|error| format!("rydshift: cannot run cargo to install the driver: {error}"))?;
    if !status.success() {
        return Err(format!(
            "rydshift: the driver {VERSION} could not be installed into {}",
            root.display()
        ));
    }
    Ok(driver)
}

/// The library path with `directory` first, where the driver finds its compiler. An empty
/// entry of the one inherited is the working directory to some dynamic linkers, which would load
/// whatever library is there, and is dropped.
fn library_path(directory: &Path) -> Result<OsString, String> {
    let existing = std::env::var_os(LIBRARY_PATH);
    let paths = std::iter::once(directory.to_path_buf()).chain(
        existing
            .iter()
            .flat_map(std::env::split_paths)
            .filter(|path| !path.as_os_str().is_empty()),
    );
    std::env::join_paths(paths).map_err(|error| {
        format!(
            "rydshift: {} cannot be on the library path: {error}",
            directory.display()
        )
    })
}

/// Runs the driver with `arguments`, its toolchain's libraries at `sysroot`.
pub(crate) fn run(sysroot: &Path, arguments: &[String]) -> Result<ExitCode, String> {
    let driver = located()?;
    let status = Command::new(&driver)
        .args(arguments)
        .env(LIBRARY_PATH, library_path(&sysroot.join("lib"))?)
        .status()
        .map_err(|error| {
            format!(
                "rydshift: cannot run the driver at {}: {error}",
                driver.display()
            )
        })?;
    Ok(status
        .code()
        .and_then(|code| u8::try_from(code).ok())
        .map_or(ExitCode::FAILURE, ExitCode::from))
}
