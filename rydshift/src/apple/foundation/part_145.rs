// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsExceptionName {
    /// `Foundation.NSExceptionName.invalidArchiveOperationException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "invalidArchiveOperationException")
    )]
    pub fn invalid_archive_operation_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.invalidUnarchiveOperationException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "invalidUnarchiveOperationException")
    )]
    pub fn invalid_unarchive_operation_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.characterConversionException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "characterConversionException")
    )]
    pub fn character_conversion_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.parseErrorException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "parseErrorException")
    )]
    pub fn parse_error_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsExceptionName {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.NSExceptionName.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsExceptionName {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.NSExceptionName.decimalNumberExactnessException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "decimalNumberExactnessException")
    )]
    pub fn decimal_number_exactness_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.decimalNumberOverflowException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "decimalNumberOverflowException")
    )]
    pub fn decimal_number_overflow_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.decimalNumberUnderflowException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "decimalNumberUnderflowException")
    )]
    pub fn decimal_number_underflow_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.decimalNumberDivideByZeroException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "decimalNumberDivideByZeroException")
    )]
    pub fn decimal_number_divide_by_zero_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }
}
