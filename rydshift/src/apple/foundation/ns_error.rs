// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSError`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSError"))]
pub struct NsError {
    pub(crate) absent: Absent,
}

impl Clone for NsError {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsError {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSError`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsError> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsError) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsError {
    /// `Foundation.NSError.domain`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "domain"))]
    pub fn domain(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSError.code`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "code"))]
    pub fn code(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.NSError.localizedDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedDescription"))]
    pub fn localized_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSError.localizedFailureReason`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedFailureReason"))]
    pub fn localized_failure_reason(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSError.localizedRecoverySuggestion`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "localizedRecoverySuggestion")
    )]
    pub fn localized_recovery_suggestion(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSError.localizedRecoveryOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedRecoveryOptions"))]
    pub fn localized_recovery_options(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// `Foundation.NSError.helpAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "helpAnchor"))]
    pub fn help_anchor(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSError.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsError> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSError.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsError {
        platform.never()
    }

    /// `Foundation.NSError.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

impl NsError {
    /// `Foundation.NSError.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.NSException`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSException"))]
pub struct NsException {
    pub(crate) absent: Absent,
}

impl Clone for NsException {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsException {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSException`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsException> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsException) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsException {
    /// `Foundation.NSException.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> NsExceptionName {
        match self.absent {}
    }

    /// `Foundation.NSException.reason`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "reason"))]
    pub fn reason(&self) -> Option<String> {
        match self.absent {}
    }

    /// `Foundation.NSException.callStackReturnAddresses`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "callStackReturnAddresses"))]
    pub fn call_stack_return_addresses(&self) -> Vec<NsNumber> {
        match self.absent {}
    }

    /// `Foundation.NSException.callStackSymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "callStackSymbols"))]
    pub fn call_stack_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.NSException.raise()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "raise()"))]
    pub fn raise(&self) {
        match self.absent {}
    }

    /// `Foundation.NSException.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsException> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSException.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsException {
        platform.never()
    }

    /// `Foundation.NSException.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSException.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.NSExceptionName`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSExceptionName")
)]
pub struct NsExceptionName {
    pub(crate) absent: Absent,
}

impl Clone for NsExceptionName {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
