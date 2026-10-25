//! A library packaged to publish to JSR: its `jsr.json`, and the specifier code imports it by.

use std::collections::BTreeMap;
use std::path::PathBuf;

use rydshift_ir::backend::{Described, OutputFile, Package};
use serde::Serialize;

/// `jsr.json`.
#[derive(Serialize)]
struct JsrManifest<'package> {
    name: &'package str,
    version: &'package str,
    exports: BTreeMap<String, String>,
}

/// What describes `package` to JSR, which code imports as `jsr:<name>@<version>`.
pub(crate) fn package(package: &Package<'_>) -> Result<Described, String> {
    let manifest = JsrManifest {
        name: package.name,
        version: package.version,
        exports: exports(package.files),
    };
    let code = serde_json::to_string_pretty(&manifest)
        .map_err(|error| format!("cannot write jsr.json: {error}"))?;
    Ok(Described {
        files: vec![OutputFile {
            path: PathBuf::from("jsr.json"),
            code,
        }],
        specifier: format!("jsr:{}@{}", package.name, package.version),
    })
}

/// What the package exports: each module file, by its path without the extension, and the
/// root module as the package itself.
fn exports(files: &[PathBuf]) -> BTreeMap<String, String> {
    files
        .iter()
        .filter(|file| file.extension().is_some_and(|extension| extension == "ts"))
        .map(|file| {
            let written = file.to_string_lossy().replace('\\', "/");
            let key = match written.strip_suffix(".ts") {
                Some("index") => ".".to_owned(),
                Some(path) => format!("./{path}"),
                None => format!("./{written}"),
            };
            (key, format!("./{written}"))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::path::PathBuf;

    use super::exports;

    #[test]
    fn the_root_module_is_the_package_and_every_other_its_path() {
        let files = [
            PathBuf::from("index.ts"),
            PathBuf::from("shapes.ts"),
            PathBuf::from("a/b.ts"),
            PathBuf::from("codec.wasm"),
        ];
        assert_eq!(
            exports(&files),
            BTreeMap::from([
                (".".to_owned(), "./index.ts".to_owned()),
                ("./a/b".to_owned(), "./a/b.ts".to_owned()),
                ("./shapes".to_owned(), "./shapes.ts".to_owned()),
            ])
        );
    }
}
