// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl CocoaError {
    /// `Foundation.CocoaError.xpcConnectionInterrupted`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "xpcConnectionInterrupted")
    )]
    pub fn xpc_connection_interrupted(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.xpcConnectionInvalid`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "xpcConnectionInvalid")
    )]
    pub fn xpc_connection_invalid(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.xpcConnectionReplyInvalid`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "xpcConnectionReplyInvalid")
    )]
    pub fn xpc_connection_reply_invalid(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.ubiquitousFileUnavailable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "ubiquitousFileUnavailable")
    )]
    pub fn ubiquitous_file_unavailable(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.ubiquitousFileNotUploadedDueToQuota`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "ubiquitousFileNotUploadedDueToQuota")
    )]
    pub fn ubiquitous_file_not_uploaded_due_to_quota(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.ubiquitousFileUbiquityServerNotAvailable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "ubiquitousFileUbiquityServerNotAvailable")
    )]
    pub fn ubiquitous_file_ubiquity_server_not_available(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.userActivityHandoffFailed`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "userActivityHandoffFailed")
    )]
    pub fn user_activity_handoff_failed(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.userActivityConnectionUnavailable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "userActivityConnectionUnavailable")
    )]
    pub fn user_activity_connection_unavailable(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.userActivityRemoteApplicationTimedOut`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "userActivityRemoteApplicationTimedOut")
    )]
    pub fn user_activity_remote_application_timed_out(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.userActivityHandoffUserInfoTooLarge`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "userActivityHandoffUserInfoTooLarge")
    )]
    pub fn user_activity_handoff_user_info_too_large(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }
}

impl CocoaError {
    /// `Foundation.CocoaError.coderReadCorrupt`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "coderReadCorrupt"))]
    pub fn coder_read_corrupt(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.coderValueNotFound`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "coderValueNotFound"))]
    pub fn coder_value_not_found(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.coderInvalidValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "coderInvalidValue"))]
    pub fn coder_invalid_value(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.isCoderError`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isCoderError"))]
    pub fn is_coder_error(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.CocoaError.isExecutableError`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isExecutableError"))]
    pub fn is_executable_error(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.CocoaError.isFileError`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFileError"))]
    pub fn is_file_error(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.CocoaError.isFormattingError`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFormattingError"))]
    pub fn is_formatting_error(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.CocoaError.isPropertyListError`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPropertyListError"))]
    pub fn is_property_list_error(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.CocoaError.isValidationError`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isValidationError"))]
    pub fn is_validation_error(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.CocoaError.isUbiquitousFileError`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isUbiquitousFileError"))]
    pub fn is_ubiquitous_file_error(&self) -> bool {
        match self.absent {}
    }
}

impl CocoaError {
    /// `Foundation.CocoaError.isUserActivityError`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isUserActivityError"))]
    pub fn is_user_activity_error(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.CocoaError.isXPCConnectionError`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isXPCConnectionError"))]
    pub fn is_xpc_connection_error(&self) -> bool {
        match self.absent {}
    }
}

/// `Foundation.CocoaError.Code`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.CocoaError.Code")
)]
pub struct CocoaErrorCode {
    pub(crate) absent: Absent,
}

impl Clone for CocoaErrorCode {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
