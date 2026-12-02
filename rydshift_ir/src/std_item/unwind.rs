//! Catching a panic, and the hook every panic is reported through: `std::panic`.

parsed_items! {
    #[cfg_attr(not(feature = "exhaustive"), non_exhaustive)]
    pub enum UnwindFunction {
        /// Runs its closure, and gives the payload of a panic that unwinds out of it as `Err`.
        CatchUnwind = "std::panic::catch_unwind",
        /// Unwinds with the payload, reporting nothing: the hook ran when it first panicked.
        ResumeUnwind = "std::panic::resume_unwind",
        /// Panics with any value as the payload, which the hook reports as `Box<dyn Any>`
        /// unless it is text; `begin_panic` is what `panic!` of one value is in editions before
        /// 2021, and what `panic_any` calls.
        PanicAny = "std::panic::panic_any" | "std::rt::begin_panic" | "std::panicking::begin_panic",
        /// Replaces the hook, dropping the one it held.
        SetHook = "std::panicking::set_hook",
        /// Gives the hook, leaving Rust's default one in its place.
        TakeHook = "std::panicking::take_hook",
        HookInfoPayload = "std::panic::PanicHookInfo::payload",
        HookInfoPayloadAsStr = "std::panic::PanicHookInfo::payload_as_str",
        HookInfoLocation = "std::panic::PanicHookInfo::location",
        LocationCaller = "core::panic::location::Location::caller",
        LocationFile = "core::panic::location::Location::file",
        LocationLine = "core::panic::location::Location::line",
        LocationColumn = "core::panic::location::Location::column",
    }
}

impl UnwindFunction {
    /// Whether it keeps every value it is given: a new hook drops the one it replaces.
    pub(super) fn keeps_values(self) -> bool {
        match self {
            Self::SetHook => false,
            Self::CatchUnwind
            | Self::ResumeUnwind
            | Self::PanicAny
            | Self::TakeHook
            | Self::HookInfoPayload
            | Self::HookInfoPayloadAsStr
            | Self::HookInfoLocation
            | Self::LocationCaller
            | Self::LocationFile
            | Self::LocationLine
            | Self::LocationColumn => true,
        }
    }
}
