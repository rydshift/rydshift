//! A binary whose island is a crate type cargo cannot be asked for: cargo takes a crate type
//! only for a library, and rustc mixes `bin` with no other, so the session that compiles the
//! binary's crate makes it that type, written where the island's build reads it.

use std::path::PathBuf;

use rydshift_ir::backend::CrateType;
use serde::{Deserialize, Serialize};

/// The crate a binary's island is compiled from, what rustc makes of it, and where.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
#[serde(deny_unknown_fields)]
pub(super) struct BinaryArtifact {
    /// The binary's crate, as rustc names it: no other crate of the cargo run is changed.
    pub crate_name: String,
    pub crate_type: CrateType,
    /// The file rustc writes the island to, whose directory exists.
    pub path: PathBuf,
}

impl BinaryArtifact {
    /// Rewrites `args`, the rustc command line cargo compiles the binary's crate with, to compile
    /// it as this crate type into this file.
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
        args.push(format!("--emit=link={}", self.path.display()));
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use rydshift_ir::backend::CrateType;

    use super::BinaryArtifact;

    fn arguments(list: &[&str]) -> Vec<String> {
        list.iter().map(|argument| (*argument).to_owned()).collect()
    }

    #[test]
    fn the_binary_is_compiled_as_the_artifact_into_its_file() {
        let artifact = BinaryArtifact {
            crate_name: "tool".to_owned(),
            crate_type: CrateType::Staticlib,
            path: PathBuf::from("/target/libtool.a"),
        };
        let mut rustc_args = arguments(&[
            "--crate-name",
            "tool",
            "--edition=2024",
            "--crate-type",
            "bin",
            "--emit=dep-info,link",
        ]);
        assert_eq!(artifact.rewrite(&mut rustc_args), Ok(()));
        assert_eq!(
            rustc_args,
            arguments(&[
                "--crate-name",
                "tool",
                "--edition=2024",
                "--crate-type",
                "staticlib",
                "--emit=dep-info,link",
                "--emit=link=/target/libtool.a",
            ])
        );
        let mut library = arguments(&["--crate-name", "tool", "--crate-type", "lib"]);
        assert!(artifact.rewrite(&mut library).is_err());
    }
}
