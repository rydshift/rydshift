//! Which file each crate of an island's build was compiled against. Cargo hands a unit only its
//! own dependencies, so a crate that code written into it names through a dependency, one whose
//! types a dependency re-exports, is found through the dependency's record: by its name alone
//! it is ambiguous where the build holds two versions of it.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::path::{Path, PathBuf};

/// The extension of the record beside a unit's library, one `--extern` value a line.
const RECORD: &str = "rydshift-externs";

/// Records beside the library these rustc arguments make the `--extern` values they hand it.
pub(super) fn record(rustc_args: &[String]) -> Result<(), String> {
    let (Some(out_dir), Some(crate_name)) = (
        value_of(rustc_args, "--out-dir"),
        value_of(rustc_args, "--crate-name"),
    ) else {
        return Ok(());
    };
    let extra = extra_filename(rustc_args).unwrap_or_default();
    let record = Path::new(out_dir).join(format!("lib{crate_name}{extra}.{RECORD}"));
    let text: String = values(rustc_args, "--extern")
        .map(|value| format!("{value}\n"))
        .collect();
    let partial = record.with_extension(format!("{RECORD}.partial"));
    std::fs::write(&partial, text)
        .and_then(|()| std::fs::rename(&partial, &record))
        .map_err(|error| {
            format!(
                "cannot record the crates of `{crate_name}` at {}: {error}",
                record.display()
            )
        })
}

/// The library of the crate named `krate` that the dependencies `rustc_args` hands its unit were
/// compiled against, followed through their records: none where no record names it, and an
/// error where they name two.
pub(super) fn reached_library(
    rustc_args: &[String],
    krate: &str,
) -> Result<Option<PathBuf>, String> {
    let prefix = format!("lib{krate}-");
    let is_of_krate = |stem: &Path| {
        stem.file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with(&prefix))
    };
    let mut queue: VecDeque<PathBuf> = values(rustc_args, "--extern")
        .filter_map(library_of)
        .collect();
    let mut seen: BTreeSet<PathBuf> = queue
        .iter()
        .map(|library| library.with_extension(""))
        .collect();
    // Each library of the crate found, by its file without its extension: an rlib and its
    // metadata are one library. One the unit is handed under another name is among them.
    let mut found: BTreeMap<PathBuf, PathBuf> = queue
        .iter()
        .filter(|library| is_of_krate(&library.with_extension("")))
        .map(|library| (library.with_extension(""), library.clone()))
        .collect();
    while let Some(library) = queue.pop_front() {
        let record = library.with_extension(RECORD);
        let text = match std::fs::read_to_string(&record) {
            Ok(text) => text,
            // A dependency compiled before records were kept has none, and is not followed.
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => {
                return Err(format!(
                    "cannot read the record {}: {error}",
                    record.display()
                ));
            }
        };
        for dependency in text.lines().filter_map(library_of) {
            let stem = dependency.with_extension("");
            if is_of_krate(&stem) {
                found
                    .entry(stem.clone())
                    .or_insert_with(|| dependency.clone());
            }
            if seen.insert(stem) {
                queue.push_back(dependency);
            }
        }
    }
    let mut libraries = found.into_values();
    match (libraries.next(), libraries.next()) {
        (None, _) => Ok(None),
        (Some(library), None) => Ok(Some(library)),
        (Some(one), Some(other)) => Err(format!(
            "the island's code names the crate `{krate}`, which this build holds two versions of, {} and {}",
            one.display(),
            other.display()
        )),
    }
}

/// The library an `--extern` value names, where it names one: `name=path`, the name with its
/// options, as `noprelude:name=path`.
fn library_of(value: &str) -> Option<PathBuf> {
    let (_, path) = value.split_once('=')?;
    Some(PathBuf::from(path))
}

/// What rustc is given for `-C extra-filename`, in either of the forms cargo writes.
fn extra_filename(rustc_args: &[String]) -> Option<&str> {
    let codegen = rustc_args
        .iter()
        .zip(rustc_args.iter().skip(1))
        .filter(|(flag, _)| *flag == "-C")
        .map(|(_, value)| value.as_str());
    let joined = rustc_args
        .iter()
        .filter_map(|argument| argument.strip_prefix("-C"))
        .filter(|value| !value.is_empty());
    codegen
        .chain(joined)
        .find_map(|value| value.strip_prefix("extra-filename="))
}

fn value_of<'args>(rustc_args: &'args [String], flag: &'args str) -> Option<&'args str> {
    values(rustc_args, flag).next()
}

/// Every value rustc is given for `flag` among `args`.
fn values<'args>(args: &'args [String], flag: &'args str) -> impl Iterator<Item = &'args str> {
    args.iter()
        .zip(args.iter().skip(1))
        .filter(move |(name, _)| *name == flag)
        .map(|(_, value)| value.as_str())
}

#[cfg(test)]
mod tests {
    use super::{reached_library, record};

    #[test]
    fn a_crate_reached_through_a_dependency_is_the_file_the_dependency_was_compiled_against() {
        let deps = std::env::temp_dir().join(format!("rydshift-externs-{}", std::process::id()));
        std::fs::create_dir_all(&deps).expect("the scratch directory is made");
        let path = |name: &str| deps.join(name).display().to_string();
        let compile = |crate_name: &str, extra: &str, externs: &[String]| {
            let mut args = vec![
                "--crate-name".to_owned(),
                crate_name.to_owned(),
                "--out-dir".to_owned(),
                deps.display().to_string(),
                "-C".to_owned(),
                format!("extra-filename={extra}"),
            ];
            for value in externs {
                args.extend(["--extern".to_owned(), value.clone()]);
            }
            record(&args).expect("the record is written");
        };
        // Two versions of `base`, one under a facade, the other a direct dependency.
        compile("base", "-one", &[]);
        compile("base", "-two", &[]);
        compile(
            "facade",
            "-f",
            &[format!("base={}", path("libbase-two.rmeta"))],
        );
        let consumer = [
            "--extern".to_owned(),
            format!("facade={}", path("libfacade-f.rmeta")),
            "--extern".to_owned(),
            format!("one={}", path("libbase-one.rmeta")),
        ];
        let found = reached_library(&consumer, "base");
        // The direct dependency is `base` as well: the two are named by both.
        assert!(found.is_err_and(|message| message.contains("two versions")));
        let through_facade = [
            "--extern".to_owned(),
            format!("facade={}", path("libfacade-f.rmeta")),
        ];
        assert_eq!(
            reached_library(&through_facade, "base").ok().flatten(),
            Some(deps.join("libbase-two.rmeta"))
        );
        assert_eq!(
            reached_library(&through_facade, "absent").ok().flatten(),
            None
        );
        std::fs::remove_dir_all(&deps).expect("the scratch directory is removed");
    }
}
