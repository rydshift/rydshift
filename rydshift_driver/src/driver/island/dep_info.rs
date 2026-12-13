//! What cargo is told a crate with files served to it was compiled from. rustc names every file
//! it read, and cargo compiles a crate again where one is not on disk, as no served file is: the
//! crates it would never find done are compiled again with every build. What is served is known
//! by its text instead (`cache.rs`).

use std::path::{Path, PathBuf};

use rydshift_ir::island::shim::WIRE_MODULE;

/// Takes the files served to the session with the arguments `args` out of the dependencies it
/// wrote, where it wrote any.
pub(super) fn forget_served(args: &[String]) -> Result<(), String> {
    let Some(path) = dep_info(args) else {
        return Ok(());
    };
    let written = match std::fs::read_to_string(&path) {
        Ok(written) => written,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(error) => return Err(format!("cannot read {}: {error}", path.display())),
    };
    std::fs::write(&path, without_served(&written))
        .map_err(|error| format!("cannot write {}: {error}", path.display()))
}

/// Where rustc writes the dependencies of the crate it compiles with `args`, as cargo asks it to:
/// beside the crate, under its name.
fn dep_info(args: &[String]) -> Option<PathBuf> {
    let value = |flag: &str| {
        args.iter()
            .skip_while(|argument| *argument != flag)
            .nth(1)
            .map(String::as_str)
    };
    let extra = args
        .iter()
        .find_map(|argument| {
            argument
                .strip_prefix("extra-filename=")
                .or_else(|| argument.strip_prefix("-Cextra-filename="))
        })
        .unwrap_or_default();
    Some(Path::new(value("--out-dir")?).join(format!("{}{extra}.d", value("--crate-name")?)))
}

/// `written`, a makefile's rules, without the served files: no rule for one, and none among what
/// another is made of.
fn without_served(written: &str) -> String {
    let mut kept = String::with_capacity(written.len());
    for line in written.split_inclusive('\n') {
        if line.strip_suffix(":\n").is_some_and(is_served) {
            continue;
        }
        let mut rest = line;
        while !rest.is_empty() {
            let (name, after) = rest.split_at(name_end(rest));
            if is_served(name.trim()) {
                // The line still ends where it did.
                kept.push_str(name.strip_prefix(name.trim_end()).unwrap_or_default());
            } else {
                kept.push_str(name);
            }
            rest = after;
        }
    }
    kept
}

/// Where the first name of `line` ends, the space before it with it: at the next space that is
/// not escaped.
fn name_end(line: &str) -> usize {
    let mut escaped = false;
    for (at, character) in line.char_indices() {
        if character == ' ' && at > 0 && !escaped {
            return at;
        }
        escaped = character == '\\' && !escaped;
    }
    line.len()
}

/// Whether the file `name` is of the codec's module, which is on no disk.
fn is_served(name: &str) -> bool {
    Path::new(name)
        .components()
        .any(|part| part.as_os_str() == WIRE_MODULE)
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{dep_info, without_served};

    #[test]
    fn a_served_file_is_no_dependency() {
        let written = "out/app.rlib: src/__rydshift_wire/mod.rs src/lib.rs src/a\\ b.rs src/__rydshift_wire/shared/io.rs\n\nsrc/__rydshift_wire/mod.rs:\nsrc/lib.rs:\nsrc/a\\ b.rs:\nsrc/__rydshift_wire/shared/io.rs:\n\n# env-dep:HOME=/home/a user\n";
        assert_eq!(
            without_served(written),
            "out/app.rlib: src/lib.rs src/a\\ b.rs\n\nsrc/lib.rs:\nsrc/a\\ b.rs:\n\n# env-dep:HOME=/home/a user\n"
        );
        let plain = "out/app.d: src/lib.rs\n\nsrc/lib.rs:\n";
        assert_eq!(without_served(plain), plain);
    }

    #[test]
    fn the_dependencies_are_beside_the_crate() {
        let args = |extra: &[&str]| -> Vec<String> {
            ["--crate-name", "app", "--out-dir", "/out"]
                .iter()
                .chain(extra)
                .map(|argument| (*argument).to_owned())
                .collect()
        };
        assert_eq!(
            dep_info(&args(&["-C", "extra-filename=-12ab"])).as_deref(),
            Some(Path::new("/out/app-12ab.d"))
        );
        assert_eq!(
            dep_info(&args(&[])).as_deref(),
            Some(Path::new("/out/app.d"))
        );
        assert_eq!(dep_info(&[]), None);
    }
}
