//! `cargo rydshift install`: a back end's plugin built from its crate with the driver's
//! toolchain, refused unless it is built against the `rydshift_ir` the driver is, and listed
//! under the launcher's home by the back end it is.

use std::path::{Path, PathBuf};
use std::process::Command;

use rydshift_ir::plugin::{
    Answer, Envelope, INSTALLED_FILE, IR_VERSION, Installed, InstalledPlugin, Islands, Options,
    Request, ask,
};

use crate::driver::home;
use crate::toolchain::CHANNEL;

/// What `install` is told: the crate, from crates.io at a version or from a directory.
struct Wanted {
    krate: String,
    version: Option<String>,
    path: Option<PathBuf>,
}

fn wanted(arguments: &[String]) -> Result<Wanted, String> {
    let mut krate = None;
    let mut version = None;
    let mut path = None;
    let mut rest = arguments.iter();
    while let Some(argument) = rest.next() {
        match argument.as_str() {
            "--version" => version = Some(rest.next().ok_or("--version needs a value")?.clone()),
            "--path" => path = Some(PathBuf::from(rest.next().ok_or("--path needs a value")?)),
            other if other.starts_with('-') => {
                return Err(format!("unknown option `{other}`"));
            }
            other if krate.is_none() => krate = Some(other.to_owned()),
            other => return Err(format!("more than one crate: `{other}`")),
        }
    }
    if version.is_some() && path.is_some() {
        return Err("--version and --path name two sources of one crate".to_owned());
    }
    Ok(Wanted {
        krate: krate.ok_or("install needs the crate of a plugin")?,
        version,
        path,
    })
}

/// Empties `directory`, which the launcher made: nothing of an earlier install is kept in it.
fn emptied(directory: &Path) -> Result<(), String> {
    match std::fs::remove_dir_all(directory) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(format!("cannot empty {}: {error}", directory.display())),
    }
}

/// The one executable cargo installed into `root`, the plugin.
fn executable(root: &Path) -> Result<PathBuf, String> {
    let bin = root.join("bin");
    let entries = std::fs::read_dir(&bin)
        .map_err(|error| format!("cannot read {}: {error}", bin.display()))?;
    let mut found = Vec::new();
    for entry in entries {
        found.push(
            entry
                .map_err(|error| format!("cannot read {}: {error}", bin.display()))?
                .path(),
        );
    }
    match found.as_slice() {
        [one] => Ok(one.clone()),
        _ => Err(format!(
            "rydshift: a plugin's crate installs one executable, and this one installed {}",
            found.len()
        )),
    }
}

/// Builds the plugin `arguments` name and lists it, in place of any of the same back end.
pub(crate) fn install(arguments: &[String]) -> Result<(), String> {
    let wanted = wanted(arguments)?;
    let plugins = home()?.join("plugins");
    let staging = plugins.join(format!(".{}", wanted.krate));
    emptied(&staging)?;
    let mut cargo = Command::new("rustup");
    cargo
        .args(["run", CHANNEL, "cargo", "install", "--locked", "--root"])
        .arg(&staging);
    // A plugin is run by the driver, never from the shell: its directory is on the path of
    // cargo alone, which would otherwise warn that it is not on the user's.
    let path = std::env::var_os("PATH").unwrap_or_default();
    let paths = std::iter::once(staging.join("bin")).chain(std::env::split_paths(&path));
    let joined = std::env::join_paths(paths).map_err(|error| {
        format!("rydshift: the plugin's directory cannot be on the path: {error}")
    })?;
    cargo.env("PATH", joined);
    match (&wanted.path, &wanted.version) {
        (Some(path), _) => cargo.arg("--path").arg(path),
        (None, Some(version)) => cargo
            .arg(&wanted.krate)
            .args(["--version", &format!("={version}")]),
        (None, None) => cargo.arg(&wanted.krate),
    };
    let status = cargo
        .status()
        .map_err(|error| format!("rydshift: cannot run cargo to build the plugin: {error}"))?;
    if !status.success() {
        return Err(format!(
            "rydshift: the plugin `{}` was not built",
            wanted.krate
        ));
    }
    let built = executable(&staging)?;
    let envelope = Envelope {
        options: Options {
            islands: Islands::Disabled,
        },
        request: Request::Capabilities,
    };
    let Answer::Capabilities(capabilities) = ask(&built, &envelope)? else {
        return Err(
            "rydshift: the plugin answered a request for its capabilities with something else"
                .to_owned(),
        );
    };
    if capabilities.ir_version != IR_VERSION {
        emptied(&staging)?;
        return Err(format!(
            "rydshift: the plugin `{}` is the back end `{}` built against rydshift_ir {}, and the driver is built against {IR_VERSION}: it is not installed",
            wanted.krate, capabilities.name, capabilities.ir_version
        ));
    }
    let destination = plugins.join(&wanted.krate).join(&capabilities.version);
    emptied(&destination)?;
    if let Some(parent) = destination.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|error| format!("cannot make {}: {error}", parent.display()))?;
    }
    std::fs::rename(&staging, &destination).map_err(|error| {
        format!(
            "cannot move the plugin from {} to {}: {error}",
            staging.display(),
            destination.display()
        )
    })?;
    let path = destination.join(
        built
            .strip_prefix(&staging)
            .map_err(|error| error.to_string())?,
    );
    record(
        &home()?,
        InstalledPlugin {
            back_end: capabilities.name.clone(),
            krate: wanted.krate,
            version: capabilities.version.clone(),
            path,
            ir_version: capabilities.ir_version.clone(),
        },
    )?;
    eprintln!(
        "note: installed the back end `{}` {}",
        capabilities.name, capabilities.version
    );
    Ok(())
}

/// Lists `plugin` under `home`, in place of any of the same back end.
fn record(home: &Path, plugin: InstalledPlugin) -> Result<(), String> {
    let file = home.join(INSTALLED_FILE);
    let mut installed: Installed = match std::fs::read_to_string(&file) {
        Ok(text) => toml::from_str(&text).map_err(|error| {
            format!(
                "rydshift: the list of installed plugins at {} cannot be read: {error}",
                file.display()
            )
        })?,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Installed::default(),
        Err(error) => return Err(format!("cannot read {}: {error}", file.display())),
    };
    installed
        .plugins
        .retain(|listed| listed.back_end != plugin.back_end);
    installed.plugins.push(plugin);
    let text = toml::to_string(&installed)
        .map_err(|error| format!("cannot write the list of installed plugins: {error}"))?;
    std::fs::write(&file, text).map_err(|error| format!("cannot write {}: {error}", file.display()))
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use rydshift_ir::plugin::{Installed, InstalledPlugin};

    use super::{record, wanted};

    #[test]
    fn a_plugin_is_named_by_its_crate_from_one_source() {
        let arguments = |text: &[&str]| {
            text.iter()
                .map(|part| (*part).to_owned())
                .collect::<Vec<_>>()
        };
        let from_path = wanted(&arguments(&[
            "rydshift_typescript",
            "--path",
            "rydshift_typescript",
        ]));
        assert!(from_path.is_ok_and(|wanted| wanted.path.is_some() && wanted.version.is_none()));
        assert!(wanted(&arguments(&["one", "two"])).is_err());
        assert!(wanted(&arguments(&["one", "--version", "1.0.0", "--path", "one"])).is_err());
        assert!(wanted(&arguments(&["--version", "1.0.0"])).is_err());
    }

    #[test]
    fn a_plugin_takes_the_place_of_one_of_its_back_end() -> Result<(), String> {
        let home = std::env::temp_dir().join(format!("rydshift-install-{}", std::process::id()));
        std::fs::create_dir_all(&home).map_err(|error| error.to_string())?;
        let plugin = |version: &str| InstalledPlugin {
            back_end: "typescript".to_owned(),
            krate: "rydshift_typescript".to_owned(),
            version: version.to_owned(),
            path: PathBuf::from(format!("/plugins/{version}/rydshift-typescript")),
            ir_version: "0.1.0".to_owned(),
        };
        record(&home, plugin("0.1.0"))?;
        record(&home, plugin("0.2.0"))?;
        let text = std::fs::read_to_string(home.join("plugins.toml"))
            .map_err(|error| error.to_string())?;
        let installed: Installed = toml::from_str(&text).map_err(|error| error.to_string())?;
        assert_eq!(installed.plugins, vec![plugin("0.2.0")]);
        assert_eq!(installed.of("typescript"), Some(&plugin("0.2.0")));
        std::fs::remove_dir_all(&home).map_err(|error| error.to_string())
    }
}
