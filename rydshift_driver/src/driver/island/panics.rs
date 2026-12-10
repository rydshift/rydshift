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
pub(super) fn flags(panics: Panics) -> &'static [&'static str] {
    match panics {
        Panics::Throw => &["-C", "panic=unwind"],
        Panics::Abort => &["-C", "panic=abort"],
        Panics::ImmediateAbort => &["-Zunstable-options", "-C", "panic=immediate-abort"],
    }
}

/// What of the standard library the island's build compiles, `proc_macro` with it as a sysroot
/// holds it, with the strategy's panic runtime: what `target` asks for, and always under an
/// immediate abort, which every crate it links must be compiled for. A target's own standard
/// library links either other runtime.
pub(super) fn build_std(panics: Panics, target: &IslandTarget) -> Option<&'static str> {
    match (panics, target.build_std) {
        (Panics::Throw, true) => Some("-Zbuild-std=std,proc_macro,panic_unwind"),
        (Panics::Abort, true) | (Panics::ImmediateAbort, true | false) => {
            Some("-Zbuild-std=std,proc_macro,panic_abort")
        }
        (Panics::Throw | Panics::Abort, false) => None,
    }
}

/// The flags of `panics`, then `more`, put where cargo reads them. Cargo takes such flags from the
/// first of the encoded variable, the plain variable and its configuration that has any, so they
/// join that one: `encoded` and `plain` are the two variables as the build was given them. A
/// flag may hold a space, as a path does, so the plain variable's are encoded as cargo splits
/// them, at whitespace.
pub(super) fn panic_flags(
    panics: Panics,
    more: &[String],
    encoded: Option<OsString>,
    plain: Option<OsString>,
) -> Result<PanicFlags, String> {
    let flags = flags(panics)
        .iter()
        .copied()
        .chain(more.iter().map(String::as_str));
    let encoded = match (encoded, plain) {
        (Some(value), _) => value,
        (None, Some(value)) => {
            let text = value.into_string().map_err(|non_utf8| {
                drop(non_utf8);
                "rydshift: RUSTFLAGS is not text, which cargo reads it as".to_owned()
            })?;
            OsString::from(text.split_whitespace().collect::<Vec<_>>().join("\u{1f}"))
        }
        (None, None) => {
            let quoted = flags
                .map(serde_json::to_string)
                .collect::<Result<Vec<_>, _>>()
                .map_err(|error| format!("rydshift: a flag of the island cannot be written as cargo's configuration: {error}"))?;
            return Ok(PanicFlags::Configuration(format!(
                "target.'cfg(all())'.rustflags=[{}]",
                quoted.join(", ")
            )));
        }
    };
    let mut value = encoded;
    for flag in flags {
        if !value.is_empty() {
            value.push("\u{1f}");
        }
        value.push(flag);
    }
    Ok(PanicFlags::Environment {
        name: "CARGO_ENCODED_RUSTFLAGS",
        value,
    })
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
            widens: None,
            build_std: false,
            library: artifact.clone(),
            binary: artifact,
        }
    }

    #[test]
    fn the_flags_join_whatever_already_carries_flags() -> Result<(), String> {
        assert_eq!(
            panic_flags(Panics::Throw, &[], None, None)?,
            PanicFlags::Configuration(
                "target.'cfg(all())'.rustflags=[\"-C\", \"panic=unwind\"]".to_owned()
            )
        );
        assert_eq!(
            panic_flags(
                Panics::Throw,
                &[],
                None,
                Some(OsString::from("--cfg  tokio_unstable"))
            )?,
            PanicFlags::Environment {
                name: "CARGO_ENCODED_RUSTFLAGS",
                value: OsString::from("--cfg\u{1f}tokio_unstable\u{1f}-C\u{1f}panic=unwind"),
            }
        );
        assert_eq!(
            panic_flags(
                Panics::Throw,
                &[],
                Some(OsString::from("--cfg\u{1f}fast")),
                Some(OsString::from("ignored by cargo"))
            )?,
            PanicFlags::Environment {
                name: "CARGO_ENCODED_RUSTFLAGS",
                value: OsString::from("--cfg\u{1f}fast\u{1f}-C\u{1f}panic=unwind"),
            }
        );
        assert_eq!(
            panic_flags(Panics::Throw, &[], Some(OsString::new()), None)?,
            PanicFlags::Environment {
                name: "CARGO_ENCODED_RUSTFLAGS",
                value: OsString::from("-C\u{1f}panic=unwind"),
            }
        );
        Ok(())
    }

    #[test]
    fn a_sysroot_with_a_space_in_its_path_stays_one_flag() -> Result<(), String> {
        let sysroot = ["--sysroot".to_owned(), "/home/a user/islands".to_owned()];
        assert_eq!(
            panic_flags(Panics::Throw, &sysroot, None, Some(OsString::from("-g")))?,
            PanicFlags::Environment {
                name: "CARGO_ENCODED_RUSTFLAGS",
                value: OsString::from(
                    "-g\u{1f}-C\u{1f}panic=unwind\u{1f}--sysroot\u{1f}/home/a user/islands"
                ),
            }
        );
        assert_eq!(
            panic_flags(Panics::Throw, &sysroot, None, None)?,
            PanicFlags::Configuration(
                "target.'cfg(all())'.rustflags=[\"-C\", \"panic=unwind\", \"--sysroot\", \"/home/a user/islands\"]".to_owned()
            )
        );
        Ok(())
    }

    #[test]
    fn an_island_aborts_as_its_program_does() -> Result<(), String> {
        assert_eq!(
            panic_flags(Panics::Abort, &[], None, None)?,
            PanicFlags::Configuration(
                "target.'cfg(all())'.rustflags=[\"-C\", \"panic=abort\"]".to_owned()
            )
        );
        assert_eq!(
            panic_flags(Panics::ImmediateAbort, &[], Some(OsString::new()), None)?,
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
            Some("-Zbuild-std=std,proc_macro,panic_unwind")
        );
        assert_eq!(
            build_std(Panics::Abort, &compiled),
            Some("-Zbuild-std=std,proc_macro,panic_abort")
        );
        assert_eq!(
            build_std(Panics::ImmediateAbort, &compiled),
            Some("-Zbuild-std=std,proc_macro,panic_abort")
        );
        Ok(())
    }

    #[test]
    fn a_native_standard_library_is_compiled_only_to_abort_immediately() {
        assert_eq!(build_std(Panics::Throw, &native()), None);
        assert_eq!(build_std(Panics::Abort, &native()), None);
        assert_eq!(
            build_std(Panics::ImmediateAbort, &native()),
            Some("-Zbuild-std=std,proc_macro,panic_abort")
        );
    }
}
