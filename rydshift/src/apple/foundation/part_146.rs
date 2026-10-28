// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `Foundation.NSExistsCommand`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSExistsCommand",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsExistsCommand {
    pub(crate) absent: Absent,
}

impl Clone for NsExistsCommand {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsExistsCommand {
    /// The value as a `Foundation.NSScriptCommand`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_script_command(&self) -> NsScriptCommand {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSExistsCommand`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsExistsCommand> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsExistsCommand) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsExistsCommand {
    /// `Foundation.NSExistsCommand.init(commandDescription:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            init = "init(commandDescription:)",
            available = "macOS 15.0, macCatalyst 18.0"
        )
    )]
    pub fn with_command_description(
        platform: Platform,
        command_def: &NsScriptCommandDescription,
    ) -> NsExistsCommand {
        let _ = command_def;
        platform.never()
    }

    /// `Foundation.NSExistsCommand.init(coder:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(coder:)", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn with_coder(platform: Platform, in_coder: &NsCoder) -> Option<NsExistsCommand> {
        let _ = in_coder;
        platform.never()
    }

    /// `Foundation.NSExistsCommand.init()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init()", available = "macOS 15.0, macCatalyst 18.0")
    )]
    pub fn new(platform: Platform) -> NsExistsCommand {
        platform.never()
    }
}
