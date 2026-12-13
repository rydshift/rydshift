//! A binary whose island is a crate type cargo cannot be asked for: cargo takes a crate type
//! only for a library, and rustc mixes `bin` with no other, so the session that compiles the
//! binary's crate makes it that type, written where cargo expects the binary, so that cargo
//! knows whether it is there and puts it where the island's build reads it.

use std::path::Path;

use rydshift_ir::backend::CrateType;
use serde::{Deserialize, Serialize};

use super::session::value_of;

/// The crate a binary's island is compiled from, and what rustc makes of it.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub(super) struct BinaryArtifact {
    /// The binary's crate, as rustc names it: no other crate of the cargo run is changed.
    pub crate_name: String,
    pub crate_type: CrateType,
    /// What the name of an executable ends in on the island's target.
    pub executable_suffix: String,
}

/// What the name of an executable ends in on the target `triple`.
pub(super) fn executable_suffix(triple: &str) -> &'static str {
    if triple.starts_with("wasm") {
        ".wasm"
    } else if triple.contains("-windows-") {
        ".exe"
    } else {
        ""
    }
}

impl BinaryArtifact {
    /// Rewrites `args`, the rustc command line cargo compiles the binary's crate with, to compile
    /// it as this crate type into the file cargo has the binary in.
    pub(super) fn rewrite(&self, args: &mut Vec<String>) -> Result<(), String> {
        let flag = args.iter().position(|argument| argument == "--crate-type");
        let crate_type = flag
            .and_then(|flag| flag.checked_add(1))
            .and_then(|index| args.get_mut(index))
            .filter(|value| value.as_str() == "bin");
        let Some(crate_type) = crate_type else {
            return Err(format!(
                "rydshift: cargo compiles the binary `{}` of an island as no `bin`",
                self.crate_name
            ));
        };
        *crate_type = self.crate_type.as_str().to_owned();
        let Some(out_dir) = value_of(args, "--out-dir") else {
            return Err(format!(
                "rydshift: cargo compiles the binary `{}` of an island into no directory",
                self.crate_name
            ));
        };
        let hash = args
            .iter()
            .find_map(|argument| argument.strip_prefix("extra-filename="))
            .unwrap_or_default();
        let file = format!("{}{hash}{}", self.crate_name, self.executable_suffix);
        args.push(format!(
            "--emit=link={}",
            Path::new(out_dir).join(file).display()
        ));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use rydshift_ir::backend::CrateType;

    use super::{BinaryArtifact, executable_suffix};

    fn arguments(list: &[&str]) -> Vec<String> {
        list.iter().map(|argument| (*argument).to_owned()).collect()
    }

    #[test]
    fn the_binary_is_compiled_as_the_artifact_where_cargo_has_the_binary() {
        let artifact = |triple: &str| BinaryArtifact {
            crate_name: "tool".to_owned(),
            crate_type: CrateType::Staticlib,
            executable_suffix: executable_suffix(triple).to_owned(),
        };
        let given = [
            "--crate-name",
            "tool",
            "--crate-type",
            "bin",
            "--emit=dep-info,link",
            "-C",
            "extra-filename=-0123",
            "--out-dir",
            "/target/out",
        ];
        for (triple, file) in [
            ("aarch64-apple-darwin", "tool-0123"),
            ("wasm64-wasip1", "tool-0123.wasm"),
            ("x86_64-pc-windows-msvc", "tool-0123.exe"),
        ] {
            let mut rustc_args = arguments(&given);
            assert_eq!(artifact(triple).rewrite(&mut rustc_args), Ok(()));
            let written = std::path::Path::new("/target/out").join(file);
            let mut expected = arguments(&given);
            expected[3] = "staticlib".to_owned();
            expected.push(format!("--emit=link={}", written.display()));
            assert_eq!(rustc_args, expected);
        }
        let mut library = arguments(&["--crate-name", "tool", "--crate-type", "lib"]);
        assert!(artifact("wasm64-wasip1").rewrite(&mut library).is_err());
        let mut nowhere = arguments(&["--crate-name", "tool", "--crate-type", "bin"]);
        assert!(artifact("wasm64-wasip1").rewrite(&mut nowhere).is_err());
    }
}
