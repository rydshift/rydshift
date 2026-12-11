//! getrandom in an island of a widened WASI target. Each version takes its bytes from WASI's
//! `random_get` on the 32-bit target alone, and has no backend for the 64-bit one it is widened
//! to, so the island's copy of it is given one that does as the 32-bit target's does, through
//! the hook that version has for a backend of its own.

use std::path::{Path, PathBuf};

use rydshift_ir::island::manifest::{Injection, Position};
use serde_json::Value;

use super::session::value_of;

/// What getrandom is compiled with in an island: the flags that pick its hook, and the backend
/// written at the end of its root.
pub(super) struct Backend {
    pub flags: Vec<String>,
    pub injection: Injection,
}

/// A version of getrandom, by the hook it has for a backend.
#[derive(Clone, Copy)]
enum Version {
    /// 0.2: the `custom` feature, which calls `__getrandom_custom`.
    Two,
    /// 0.3: the `custom` backend, which calls `__getrandom_v03_custom`.
    Three,
    /// 0.4: the `extern_impl` backend, an externally implementable item. Its `custom` backend
    /// calls the symbol 0.3's does, which one island holding both could not define twice.
    Four,
}

/// WASI's `random_get`, as an island addressed by 64 bits imports it.
const IMPORT: &str = "#[link(wasm_import_module = \"wasi_snapshot_preview1\")] unsafe extern \"C\" { fn random_get(buffer: *mut u8, length: usize) -> i32; }";

/// The backend of the getrandom these rustc arguments compile, where they compile it for a
/// widened WASI target; nothing for any other crate or target, or another version.
pub(super) fn backend(args: &[String]) -> Result<Option<Backend>, String> {
    if value_of(args, "--crate-name") != Some("getrandom") || !widened_wasi(args)? {
        return Ok(None);
    }
    let version = std::env::var("CARGO_PKG_VERSION_MAJOR")
        .ok()
        .zip(std::env::var("CARGO_PKG_VERSION_MINOR").ok());
    let Some(version) = version.and_then(|(major, minor)| Version::of(&major, &minor)) else {
        return Ok(None);
    };
    let root = crate_root(args, "getrandom")?;
    Ok(Some(Backend {
        flags: vec!["--cfg".to_owned(), flag(version).to_owned()],
        injection: Injection {
            file: root,
            position: Position::End,
            source: source(version),
        },
    }))
}

impl Version {
    /// The version cargo names by `major` and `minor`, when it is one with a hook.
    fn of(major: &str, minor: &str) -> Option<Version> {
        match (major, minor) {
            ("0", "2") => Some(Version::Two),
            ("0", "3") => Some(Version::Three),
            ("0", "4") => Some(Version::Four),
            _ => None,
        }
    }
}

fn flag(version: Version) -> &'static str {
    match version {
        Version::Two => "feature=\"custom\"",
        Version::Three => "getrandom_backend=\"custom\"",
        Version::Four => "getrandom_backend=\"extern_impl\"",
    }
}

/// The backend of `version`, which reads `random_get`'s answer as that version's backend of the
/// 32-bit target does: nothing wrong, or WASI's error number.
fn source(version: Version) -> String {
    let body = match version {
        Version::Two => {
            "#[unsafe(no_mangle)] unsafe fn __getrandom_custom(dest: *mut u8, len: usize) -> u32 { match unsafe { random_get(dest, len) } { 0 => 0, code => match ::core::num::NonZeroU16::new(code as u16) { ::core::option::Option::Some(code) => u32::from(code.get()), ::core::option::Option::None => crate::Error::ERRNO_NOT_POSITIVE.code().get() } } }"
        }
        Version::Three => {
            "#[unsafe(no_mangle)] unsafe extern \"Rust\" fn __getrandom_v03_custom(dest: *mut u8, len: usize) -> ::core::result::Result<(), crate::Error> { answered(unsafe { random_get(dest, len) }) }"
        }
        Version::Four => {
            "#[crate::implementation::fill_uninit] fn fill(dest: &mut [::core::mem::MaybeUninit<u8>]) -> ::core::result::Result<(), crate::Error> { answered(unsafe { random_get(dest.as_mut_ptr().cast(), dest.len()) }) }"
        }
    };
    let answered = match version {
        Version::Two => "",
        Version::Three | Version::Four => {
            "fn answered(code: i32) -> ::core::result::Result<(), crate::Error> { match code { 0 => ::core::result::Result::Ok(()), code if code <= i32::from(u16::MAX) => ::core::result::Result::Err(crate::Error::from_neg_error_code(-code)), _ => ::core::result::Result::Err(crate::Error::UNEXPECTED) } }"
        }
    };
    format!("\n#[doc(hidden)] mod __rydshift_random {{ {IMPORT} {answered} {body} }}\n")
}

/// Whether the arguments compile for a target the driver widened from a 32-bit WASI one: its
/// specification is a file, which says so.
pub(super) fn widened_wasi(args: &[String]) -> Result<bool, String> {
    let Some(target) = value_of(args, "--target").filter(|target| target.ends_with(".json")) else {
        return Ok(false);
    };
    let text = std::fs::read_to_string(target)
        .map_err(|error| format!("cannot read the island's target {target}: {error}"))?;
    let specification: Value = serde_json::from_str(&text)
        .map_err(|error| format!("the island's target {target} is not JSON: {error}"))?;
    Ok(is_widened_wasi(&specification))
}

fn is_widened_wasi(specification: &Value) -> bool {
    let field = |name: &str| specification.get(name).and_then(Value::as_str);
    field("arch") == Some("wasm64") && field("os") == Some("wasi")
}

/// The root module of the crate `name`, as rustc is given it, resolved.
pub(super) fn crate_root(args: &[String], name: &str) -> Result<PathBuf, String> {
    let given = args
        .iter()
        .map(Path::new)
        .find(|path| path.extension().is_some_and(|extension| extension == "rs"))
        .ok_or_else(|| {
            format!("rydshift: {name} is compiled for an island without its root module")
        })?;
    std::fs::canonicalize(given)
        .map_err(|error| format!("cannot find {name}'s root {}: {error}", given.display()))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{Version, backend, crate_root, flag, is_widened_wasi, source};

    #[test]
    fn each_version_with_a_hook_is_given_its_own() {
        let hooks = [
            ("2", "feature=\"custom\"", "fn __getrandom_custom("),
            (
                "3",
                "getrandom_backend=\"custom\"",
                "fn __getrandom_v03_custom(",
            ),
            (
                "4",
                "getrandom_backend=\"extern_impl\"",
                "#[crate::implementation::fill_uninit]",
            ),
        ];
        for (minor, expected_flag, hook) in hooks {
            let version = Version::of("0", minor).unwrap();
            assert_eq!(flag(version), expected_flag);
            let written = source(version);
            assert!(written.contains(hook), "{written}");
            assert!(written.contains("wasm_import_module = \"wasi_snapshot_preview1\""));
        }
    }

    #[test]
    fn a_version_without_a_hook_is_compiled_as_it_is() {
        assert!(Version::of("0", "1").is_none());
        assert!(Version::of("1", "0").is_none());
    }

    #[test]
    fn only_a_widened_wasi_target_takes_a_backend() {
        assert!(is_widened_wasi(&json!({"arch": "wasm64", "os": "wasi"})));
        assert!(!is_widened_wasi(&json!({"arch": "wasm32", "os": "wasi"})));
        assert!(!is_widened_wasi(
            &json!({"arch": "wasm64", "os": "unknown"})
        ));
        assert!(!is_widened_wasi(&json!({"arch": "wasm64"})));
    }

    #[test]
    fn another_crate_or_a_target_rustc_knows_takes_none() {
        let args = |name: &str, target: &str| {
            ["--crate-name", name, "--target", target]
                .map(str::to_owned)
                .to_vec()
        };
        assert!(
            backend(&args("rand_core", "wasm64.json"))
                .unwrap()
                .is_none()
        );
        assert!(
            backend(&args("getrandom", "wasm32-wasip1"))
                .unwrap()
                .is_none()
        );
        let unreadable = backend(&args("getrandom", "/nonexistent/wasm64.json"));
        assert!(unreadable.is_err_and(|error| error.contains("cannot read the island's target")));
    }

    #[test]
    fn a_compilation_without_its_root_is_refused() {
        let refused = crate_root(
            &["--crate-name".to_owned(), "getrandom".to_owned()],
            "getrandom",
        );
        assert!(refused.unwrap_err().contains("without its root module"));
    }
}
