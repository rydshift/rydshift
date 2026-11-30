//! A library packaged to publish to JSR: its `jsr.json`, and the specifier code imports it by.

use std::collections::BTreeMap;
use std::path::PathBuf;

use rydshift_ir::backend::{Described, OutputFile, Package};
use serde::Serialize;

use crate::runtime::RUNTIME_MODULE;

/// The versions of the runtime a package of this back end's output runs on.
const RUNTIME_VERSIONS: &str = "^0.2.0";

/// `jsr.json`.
#[derive(Serialize)]
struct JsrManifest<'package> {
    name: &'package str,
    version: &'package str,
    #[serde(skip_serializing_if = "Option::is_none")]
    license: Option<&'package str>,
    exports: BTreeMap<String, String>,
    /// What the code imports by a name that is no specifier of its own: the runtime.
    imports: BTreeMap<&'static str, String>,
}

/// What describes `package` to JSR, which code imports as `jsr:<name>@<version>`.
pub(crate) fn package(package: &Package<'_>) -> Result<Described, String> {
    let manifest = JsrManifest {
        name: package.name,
        version: package.version,
        license: package.license,
        exports: exports(package.files),
        imports: BTreeMap::from([(
            RUNTIME_MODULE,
            format!("npm:{RUNTIME_MODULE}@{RUNTIME_VERSIONS}"),
        )]),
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

    use rydshift_ir::backend::Package;

    use super::{RUNTIME_VERSIONS, exports, package};

    #[test]
    fn a_package_names_its_license_and_the_runtime_it_imports() -> Result<(), String> {
        let described = package(&Package {
            name: "@scope/library",
            version: "0.3.0",
            license: Some("MIT"),
            files: &[PathBuf::from("index.ts")],
        })?;
        let code: String = described.files.into_iter().map(|file| file.code).collect();
        let manifest: serde_json::Value =
            serde_json::from_str(&code).map_err(|error| error.to_string())?;
        assert_eq!(manifest["license"], "MIT");
        assert_eq!(
            manifest["imports"]["@rydshift/mirror"],
            format!("npm:@rydshift/mirror@{RUNTIME_VERSIONS}")
        );
        Ok(())
    }

    /// The versions are those of the runtime in the repository.
    #[test]
    fn the_runtime_a_package_runs_on_is_the_repository_s() -> Result<(), String> {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../mirror/typescript/package.json");
        let text = std::fs::read_to_string(&path)
            .map_err(|error| format!("cannot read {}: {error}", path.display()))?;
        let manifest: serde_json::Value =
            serde_json::from_str(&text).map_err(|error| error.to_string())?;
        let version = manifest["version"].as_str().ok_or("no version")?;
        let minor = |text: &str| text.rsplit_once('.').map(|(minor, _)| minor.to_owned());
        assert_eq!(
            minor(RUNTIME_VERSIONS.trim_start_matches('^')),
            minor(version)
        );
        Ok(())
    }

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
