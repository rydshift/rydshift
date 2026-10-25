//! Panicking entry points used by macros.

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
#[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
pub enum PanicFunction {
    Format,
    Message,
    AssertFailed,
    Unreachable,
    /// `panic!()` with no message.
    Explicit,
    /// A panic with a value that is displayed, as the 2018 edition's `panic!(value)` is.
    Display,
    /// `unreachable!(value)` of the 2018 edition.
    UnreachableDisplay,
    /// `std::process::exit`, which ends the process without unwinding.
    Exit,
    /// `std::process::abort`, which ends the process at once, by `SIGABRT`.
    Abort,
}

impl PanicFunction {
    pub fn parse(path: &str) -> Option<Self> {
        match path {
            "core::panicking::panic_fmt" | "std::rt::panic_fmt" => Some(Self::Format),
            "core::panicking::panic" | "core::panicking::panic_str_2015" => Some(Self::Message),
            "core::panicking::assert_failed" => Some(Self::AssertFailed),
            "core::intrinsics::unreachable" | "core::hint::unreachable_unchecked" => {
                Some(Self::Unreachable)
            }
            "core::panicking::panic_explicit" => Some(Self::Explicit),
            "core::panicking::panic_display" => Some(Self::Display),
            "core::panicking::unreachable_display" => Some(Self::UnreachableDisplay),
            "std::process::exit" => Some(Self::Exit),
            "std::process::abort" => Some(Self::Abort),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::PanicFunction;

    #[test]
    fn parses_panic_functions() {
        assert_eq!(
            PanicFunction::parse("core::panicking::panic_fmt"),
            Some(PanicFunction::Format)
        );
        assert_eq!(PanicFunction::parse("core::panicking::unknown"), None);
    }
}
