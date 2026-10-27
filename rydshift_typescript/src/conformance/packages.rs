//! What a specifier the output imports is, where it is not a file of the output: each export of
//! a published package, and the runtime under another name.

use std::collections::BTreeMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::path::{Path, PathBuf};

use rydshift_ir::plugin::conformance::Arguments;
use serde::Deserialize;

/// An option that names the runtime otherwise than `@rydshift/mirror`: `runtime-as=<specifier>`.
pub(super) const RUNTIME_AS: &str = "runtime-as=";

/// The runtime's build, as the type-check and a run each read it.
const RUNTIME_TYPES: &str = "mirror/typescript/dist/index.d.ts";
const RUNTIME_CODE: &str = "mirror/typescript/dist/index.js";

/// `jsr.json`, of which what the package exports is read.
#[derive(Deserialize)]
struct JsrManifest {
    exports: BTreeMap<String, String>,
}

/// What a specifier resolves to, for the type-check (`types`) or for a run (`code`).
pub(super) enum Read {
    Types,
    Code,
}

/// Each specifier the output imports by a name, and the file it is.
pub(super) fn resolutions(
    arguments: &Arguments,
    read: &Read,
) -> Result<BTreeMap<String, PathBuf>, String> {
    let root = arguments.root()?;
    let mut resolved = BTreeMap::new();
    for (name, directory) in &arguments.packages {
        let path = directory.join("jsr.json");
        let text = std::fs::read_to_string(&path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        let manifest: JsrManifest =
            serde_json::from_str(&text).map_err(|error| format!("{}: {error}", path.display()))?;
        for (export, file) in manifest.exports {
            let specifier = match export.strip_prefix("./") {
                Some(path) => format!("{name}/{path}"),
                None => name.clone(),
            };
            resolved.insert(specifier, directory.join(file.trim_start_matches("./")));
        }
    }
    for option in &arguments.options {
        if let Some(specifier) = option.strip_prefix(RUNTIME_AS) {
            let runtime = match read {
                Read::Types => RUNTIME_TYPES,
                Read::Code => RUNTIME_CODE,
            };
            resolved.insert(specifier.to_owned(), root.join(runtime));
        }
    }
    Ok(resolved)
}

/// The import map a run of the output reads, written under `support`, when anything resolves
/// otherwise than to a file of the output.
pub(super) fn import_map(arguments: &Arguments, support: &Path) -> Result<Option<PathBuf>, String> {
    let resolved = resolutions(arguments, &Read::Code)?;
    if resolved.is_empty() {
        return Ok(None);
    }
    let imports: BTreeMap<&str, String> = resolved
        .iter()
        .map(|(specifier, file)| (specifier.as_str(), file.display().to_string()))
        .collect();
    let text = serde_json::json!({ "imports": imports }).to_string();
    // One file for each map, so runs at once read each their own.
    let name = format!("import-map-{:016x}.json", fingerprint(&text));
    let path = support.join(&name);
    // Runs at once with the same map write the same file: each writes its own and renames it
    // over, so none reads a map another is still writing.
    let written = support.join(format!("{name}.{}", std::process::id()));
    std::fs::create_dir_all(support)
        .and_then(|()| std::fs::write(&written, &text))
        .and_then(|()| std::fs::rename(&written, &path))
        .map_err(|error| format!("cannot write {}: {error}", path.display()))?;
    Ok(Some(path))
}

/// A name for `text`, the same for the same text.
fn fingerprint(text: &str) -> u64 {
    let mut hasher = DefaultHasher::new();
    text.hash(&mut hasher);
    hasher.finish()
}
