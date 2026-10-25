//! How an island is made to panic as the rest of its program does. That is a flag every crate
//! of the island is compiled with, the standard library included, which a profile cannot ask
//! for on a target whose default is to abort.

use std::ffi::OsString;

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

/// What of the standard library the island's build compiles: the panic runtime the strategy
/// links with.
pub(super) fn build_std(panics: Panics) -> &'static str {
    match panics {
        Panics::Throw => "-Zbuild-std=std,panic_unwind",
        Panics::Abort | Panics::ImmediateAbort => "-Zbuild-std=std,panic_abort",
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

    use rydshift_ir::translation::Panics;

    use super::{PanicFlags, build_std, panic_flags};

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
        assert_eq!(build_std(Panics::Throw), "-Zbuild-std=std,panic_unwind");
        assert_eq!(build_std(Panics::Abort), "-Zbuild-std=std,panic_abort");
        assert_eq!(
            build_std(Panics::ImmediateAbort),
            "-Zbuild-std=std,panic_abort"
        );
    }
}
