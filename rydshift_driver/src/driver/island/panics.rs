//! How an island is made to panic as the rest of its program does. That is a flag every crate
//! of the island is compiled with, the standard library included, which a profile cannot ask
//! for on a target whose default is to abort.

use std::ffi::OsString;

use rydshift_ir::backend::IslandTarget;
use rydshift_ir::translation::Panics;

/// Where the flags are put for cargo to pass on.
#[derive(PartialEq, Eq, Debug)]
pub(super) enum PanicFlags {
    Environment { name: &'static str, value: OsString },
    Configuration(String),
}

/// The flags that make a crate panic as `panics` says.
fn flags(panics: Panics) -> &'static [&'static str] {
    match panics {
        Panics::Throw => &["-C", "panic=unwind"],
        Panics::Abort => &["-C", "panic=abort"],
        Panics::ImmediateAbort => &["-Zunstable-options", "-C", "panic=immediate-abort"],
    }
}

/// What of the standard library the island's build compiles, with the strategy's panic runtime:
/// what `target` asks for, and always under an immediate abort, which every crate it links must
/// be compiled for. A target's own standard library links either other runtime.
pub(super) fn build_std(panics: Panics, target: &IslandTarget) -> Option<&'static str> {
    match (panics, target.build_std) {
        (Panics::Throw, true) => Some("-Zbuild-std=std,panic_unwind"),
        (Panics::Abort, true) | (Panics::ImmediateAbort, true | false) => {
            Some("-Zbuild-std=std,panic_abort")
        }
        (Panics::Throw | Panics::Abort, false) => None,
    }
}

/// The flags of `panics`, put where cargo reads them. Cargo takes such flags from the first of
/// the encoded variable, the plain variable and its configuration that has any, so they join
/// that one: `encoded` and `plain` are the two variables as the build was given them.
pub(super) fn panic_flags(
    panics: Panics,
    encoded: Option<OsString>,
    plain: Option<OsString>,
) -> PanicFlags {
    let flags = flags(panics);
    match (encoded, plain) {
        (Some(mut value), _) => {
            for flag in flags {
                if !value.is_empty() {
                    value.push("\u{1f}");
                }
                value.push(flag);
            }
            PanicFlags::Environment {
                name: "CARGO_ENCODED_RUSTFLAGS",
                value,
            }
        }
        (None, Some(mut value)) => {
            for flag in flags {
                value.push(" ");
                value.push(flag);
            }
            PanicFlags::Environment {
                name: "RUSTFLAGS",
                value,
            }
        }
        (None, None) => {
            let quoted: Vec<String> = flags.iter().map(|flag| format!("\"{flag}\"")).collect();
            PanicFlags::Configuration(format!("build.rustflags=[{}]", quoted.join(", ")))
        }
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsString;

    use rydshift_ir::backend::{CrateType, IslandArtifact, IslandTarget};
    use rydshift_ir::translation::Panics;

    use super::{PanicFlags, build_std, panic_flags};

    /// A native target, whose own standard library the island links.
    fn native() -> IslandTarget {
        let artifact = IslandArtifact {
            crate_type: Some(CrateType::Staticlib),
            flags: Vec::new(),
            prefix: "lib".to_owned(),
            suffix: ".a".to_owned(),
        };
        IslandTarget {
            triple: "aarch64-apple-darwin".to_owned(),
            pointer_width: 64,
            build_std: false,
            library: artifact.clone(),
            binary: artifact,
        }
    }

    #[test]
    fn the_flags_join_whatever_already_carries_flags() {
        assert_eq!(
            panic_flags(Panics::Throw, None, None),
            PanicFlags::Configuration("build.rustflags=[\"-C\", \"panic=unwind\"]".to_owned())
        );
        assert_eq!(
            panic_flags(
                Panics::Throw,
                None,
                Some(OsString::from("--cfg tokio_unstable"))
            ),
            PanicFlags::Environment {
                name: "RUSTFLAGS",
                value: OsString::from("--cfg tokio_unstable -C panic=unwind"),
            }
        );
        assert_eq!(
            panic_flags(
                Panics::Throw,
                Some(OsString::from("--cfg\u{1f}fast")),
                Some(OsString::from("ignored by cargo"))
            ),
            PanicFlags::Environment {
                name: "CARGO_ENCODED_RUSTFLAGS",
                value: OsString::from("--cfg\u{1f}fast\u{1f}-C\u{1f}panic=unwind"),
            }
        );
        assert_eq!(
            panic_flags(Panics::Throw, Some(OsString::new()), None),
            PanicFlags::Environment {
                name: "CARGO_ENCODED_RUSTFLAGS",
                value: OsString::from("-C\u{1f}panic=unwind"),
            }
        );
    }

    #[test]
    fn an_island_aborts_as_its_program_does() {
        assert_eq!(
            panic_flags(Panics::Abort, None, None),
            PanicFlags::Configuration("build.rustflags=[\"-C\", \"panic=abort\"]".to_owned())
        );
        assert_eq!(
            panic_flags(Panics::ImmediateAbort, Some(OsString::new()), None),
            PanicFlags::Environment {
                name: "CARGO_ENCODED_RUSTFLAGS",
                value: OsString::from("-Zunstable-options\u{1f}-C\u{1f}panic=immediate-abort"),
            }
        );
        let compiled = IslandTarget {
            build_std: true,
            ..native()
        };
        assert_eq!(
            build_std(Panics::Throw, &compiled),
            Some("-Zbuild-std=std,panic_unwind")
        );
        assert_eq!(
            build_std(Panics::Abort, &compiled),
            Some("-Zbuild-std=std,panic_abort")
        );
        assert_eq!(
            build_std(Panics::ImmediateAbort, &compiled),
            Some("-Zbuild-std=std,panic_abort")
        );
    }

    #[test]
    fn a_native_standard_library_is_compiled_only_to_abort_immediately() {
        assert_eq!(build_std(Panics::Throw, &native()), None);
        assert_eq!(build_std(Panics::Abort, &native()), None);
        assert_eq!(
            build_std(Panics::ImmediateAbort, &native()),
            Some("-Zbuild-std=std,panic_abort")
        );
    }
}
