//! Where the compiler writes a fixture module, as the output layout documented in AGENTS.md
//! says: a library's top-level module `a` is `a.ts`, unless, without its trailing
//! underscores, its name is one the root module (`index`), the binaries (`bin`) or the
//! dependencies (`deps`) take, when it has one more underscore.

use std::path::{Path, PathBuf};

const TAKEN_AT_TOP: [&str; 3] = ["index", "bin", "deps"];

/// The file the top-level library module `module` is written to under `output_directory`.
pub(super) fn module_file(output_directory: &Path, module: &str) -> PathBuf {
    let name = if TAKEN_AT_TOP.contains(&module.trim_end_matches('_')) {
        format!("{module}_")
    } else {
        module.to_owned()
    };
    output_directory.join(format!("{name}.ts"))
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::module_file;

    #[test]
    fn a_module_named_as_the_root_or_the_binaries_has_one_more_underscore() {
        let out = Path::new("out");
        assert_eq!(module_file(out, "numbers"), PathBuf::from("out/numbers.ts"));
        assert_eq!(module_file(out, "index"), PathBuf::from("out/index_.ts"));
        assert_eq!(module_file(out, "bin_"), PathBuf::from("out/bin__.ts"));
        assert_eq!(module_file(out, "deps"), PathBuf::from("out/deps_.ts"));
    }
}
