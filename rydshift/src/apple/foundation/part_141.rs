// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsExceptionName {
    /// `Foundation.NSExceptionName.genericException`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "genericException"))]
    pub fn generic_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.rangeException`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "rangeException"))]
    pub fn range_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.invalidArgumentException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "invalidArgumentException")
    )]
    pub fn invalid_argument_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.internalInconsistencyException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "internalInconsistencyException")
    )]
    pub fn internal_inconsistency_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.mallocException`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "mallocException"))]
    pub fn malloc_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.objectInaccessibleException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "objectInaccessibleException")
    )]
    pub fn object_inaccessible_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.objectNotAvailableException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "objectNotAvailableException")
    )]
    pub fn object_not_available_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.destinationInvalidException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "destinationInvalidException")
    )]
    pub fn destination_invalid_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.portTimeoutException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "portTimeoutException")
    )]
    pub fn port_timeout_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.invalidSendPortException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "invalidSendPortException")
    )]
    pub fn invalid_send_port_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }
}

impl NsExceptionName {
    /// `Foundation.NSExceptionName.invalidReceivePortException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "invalidReceivePortException")
    )]
    pub fn invalid_receive_port_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.portSendException`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "portSendException"))]
    pub fn port_send_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.portReceiveException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "portReceiveException")
    )]
    pub fn port_receive_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.oldStyleException`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "oldStyleException"))]
    pub fn old_style_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.inconsistentArchiveException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "inconsistentArchiveException")
    )]
    pub fn inconsistent_archive_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.invocationOperationVoidResultException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "invocationOperationVoidResultException")
    )]
    pub fn invocation_operation_void_result_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.invocationOperationCancelledException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "invocationOperationCancelledException")
    )]
    pub fn invocation_operation_cancelled_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.undefinedKeyException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "undefinedKeyException")
    )]
    pub fn undefined_key_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }

    /// `Foundation.NSExceptionName.fileHandleOperationException`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileHandleOperationException")
    )]
    pub fn file_handle_operation_exception(platform: Platform) -> NsExceptionName {
        platform.never()
    }
}
