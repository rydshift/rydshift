// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl PortMessage {
    /// `Foundation.PortMessage.receivePort`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "receivePort", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn receive_port(&self) -> Option<Port> {
        match self.absent {}
    }

    /// `Foundation.PortMessage.sendPort`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sendPort", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn send_port(&self) -> Option<Port> {
        match self.absent {}
    }

    /// `Foundation.PortMessage.send(before:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "send(before:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn send(&self, date: &Date) -> bool {
        let _ = date;
        match self.absent {}
    }

    /// `Foundation.PortMessage.msgid`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "msgid", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn msgid(&self) -> u32 {
        match self.absent {}
    }

    /// Sets `Foundation.PortMessage.msgid`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "msgid", set, available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn set_msgid(&self, value: u32) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.PortMessage.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> PortMessage {
        platform.never()
    }
}

/// `Foundation.POSIXError`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.POSIXError"))]
pub struct PosixError {
    absent: Absent,
}

impl Clone for PosixError {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PosixError {
    /// `Foundation.POSIXError.errorCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "errorCode"))]
    pub fn error_code(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.POSIXError.errorDomain`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "errorDomain"))]
    pub fn error_domain(platform: Platform) -> String {
        platform.never()
    }

    /// `Foundation.POSIXError.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.PredicateBindings`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.PredicateBindings")
)]
pub struct PredicateBindings {
    absent: Absent,
}

impl Clone for PredicateBindings {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `Foundation.PredicateCodableConfiguration`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.PredicateCodableConfiguration")
)]
pub struct PredicateCodableConfiguration {
    absent: Absent,
}

impl Clone for PredicateCodableConfiguration {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PredicateCodableConfiguration {
    /// `Foundation.PredicateCodableConfiguration.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> PredicateCodableConfiguration {
        platform.never()
    }

    /// `Foundation.PredicateCodableConfiguration.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.PredicateCodableConfiguration.allow(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "allow(_:)"))]
    pub fn allow(&mut self, other: &PredicateCodableConfiguration) {
        let _ = other;
        match self.absent {}
    }

    /// `Foundation.PredicateCodableConfiguration.standardConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "standardConfiguration")
    )]
    pub fn standard_configuration(platform: Platform) -> PredicateCodableConfiguration {
        platform.never()
    }
}

/// `Foundation.PredicateError`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.PredicateError")
)]
pub struct PredicateError {
    absent: Absent,
}

impl Clone for PredicateError {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl PredicateError {
    /// `Foundation.PredicateError.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.PredicateError.undefinedVariable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "undefinedVariable"))]
    pub fn undefined_variable(platform: Platform) -> PredicateError {
        platform.never()
    }

    /// `Foundation.PredicateError.forceUnwrapFailure`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "forceUnwrapFailure"))]
    pub fn force_unwrap_failure(platform: Platform) -> PredicateError {
        platform.never()
    }

    /// `Foundation.PredicateError.forceCastFailure`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "forceCastFailure"))]
    pub fn force_cast_failure(platform: Platform) -> PredicateError {
        platform.never()
    }

    /// `Foundation.PredicateError.invalidInput`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "invalidInput"))]
    pub fn invalid_input(platform: Platform) -> PredicateError {
        platform.never()
    }

    /// `Foundation.PredicateError.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}
