// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl CocoaErrorCode {
    /// `Foundation.CocoaError.Code.executableLoad`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "executableLoad"))]
    pub fn executable_load(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.executableLink`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "executableLink"))]
    pub fn executable_link(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.propertyListReadCorrupt`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "propertyListReadCorrupt")
    )]
    pub fn property_list_read_corrupt(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.propertyListReadUnknownVersion`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "propertyListReadUnknownVersion")
    )]
    pub fn property_list_read_unknown_version(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.propertyListReadStream`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "propertyListReadStream")
    )]
    pub fn property_list_read_stream(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.propertyListWriteStream`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "propertyListWriteStream")
    )]
    pub fn property_list_write_stream(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.propertyListWriteInvalid`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "propertyListWriteInvalid")
    )]
    pub fn property_list_write_invalid(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.xpcConnectionInterrupted`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "xpcConnectionInterrupted")
    )]
    pub fn xpc_connection_interrupted(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.xpcConnectionInvalid`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "xpcConnectionInvalid")
    )]
    pub fn xpc_connection_invalid(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.xpcConnectionReplyInvalid`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "xpcConnectionReplyInvalid")
    )]
    pub fn xpc_connection_reply_invalid(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }
}

impl CocoaErrorCode {
    /// `Foundation.CocoaError.Code.ubiquitousFileUnavailable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "ubiquitousFileUnavailable")
    )]
    pub fn ubiquitous_file_unavailable(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.ubiquitousFileNotUploadedDueToQuota`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "ubiquitousFileNotUploadedDueToQuota")
    )]
    pub fn ubiquitous_file_not_uploaded_due_to_quota(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.ubiquitousFileUbiquityServerNotAvailable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "ubiquitousFileUbiquityServerNotAvailable")
    )]
    pub fn ubiquitous_file_ubiquity_server_not_available(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.userActivityHandoffFailed`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "userActivityHandoffFailed")
    )]
    pub fn user_activity_handoff_failed(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.userActivityConnectionUnavailable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "userActivityConnectionUnavailable")
    )]
    pub fn user_activity_connection_unavailable(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.userActivityRemoteApplicationTimedOut`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "userActivityRemoteApplicationTimedOut")
    )]
    pub fn user_activity_remote_application_timed_out(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.userActivityHandoffUserInfoTooLarge`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "userActivityHandoffUserInfoTooLarge")
    )]
    pub fn user_activity_handoff_user_info_too_large(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.coderReadCorrupt`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "coderReadCorrupt"))]
    pub fn coder_read_corrupt(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.coderValueNotFound`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "coderValueNotFound"))]
    pub fn coder_value_not_found(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.coderInvalidValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "coderInvalidValue"))]
    pub fn coder_invalid_value(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }
}

/// `Foundation.ComparisonResult`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "Foundation.ComparisonResult"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ComparisonResult(pub isize);

impl ComparisonResult {
    /// `Foundation.ComparisonResult.orderedAscending`.
    pub const ORDERED_ASCENDING: ComparisonResult = ComparisonResult(-1);

    /// `Foundation.ComparisonResult.orderedSame`.
    pub const ORDERED_SAME: ComparisonResult = ComparisonResult(0);

    /// `Foundation.ComparisonResult.orderedDescending`.
    pub const ORDERED_DESCENDING: ComparisonResult = ComparisonResult(1);
}

/// `Foundation.CurrencyFormatStyleConfiguration.Presentation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.CurrencyFormatStyleConfiguration.Presentation")
)]
pub struct CurrencyFormatStyleConfigurationPresentation {
    pub(crate) absent: Absent,
}

impl Clone for CurrencyFormatStyleConfigurationPresentation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CurrencyFormatStyleConfigurationPresentation {
    /// `Foundation.CurrencyFormatStyleConfiguration.Presentation.narrow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "narrow"))]
    pub fn narrow(platform: Platform) -> CurrencyFormatStyleConfigurationPresentation {
        platform.never()
    }

    /// `Foundation.CurrencyFormatStyleConfiguration.Presentation.standard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "standard"))]
    pub fn standard(platform: Platform) -> CurrencyFormatStyleConfigurationPresentation {
        platform.never()
    }

    /// `Foundation.CurrencyFormatStyleConfiguration.Presentation.isoCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isoCode"))]
    pub fn iso_code(platform: Platform) -> CurrencyFormatStyleConfigurationPresentation {
        platform.never()
    }

    /// `Foundation.CurrencyFormatStyleConfiguration.Presentation.fullName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fullName"))]
    pub fn full_name(platform: Platform) -> CurrencyFormatStyleConfigurationPresentation {
        platform.never()
    }

    /// `Foundation.CurrencyFormatStyleConfiguration.Presentation.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.CurrencyFormatStyleConfiguration.SignDisplayStrategy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "Foundation.CurrencyFormatStyleConfiguration.SignDisplayStrategy"
    )
)]
pub struct CurrencyFormatStyleConfigurationSignDisplayStrategy {
    pub(crate) absent: Absent,
}

impl Clone for CurrencyFormatStyleConfigurationSignDisplayStrategy {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
