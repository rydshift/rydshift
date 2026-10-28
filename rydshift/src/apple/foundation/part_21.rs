// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl CocoaError {
    /// `Foundation.CocoaError.fileReadCorruptFile`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileReadCorruptFile")
    )]
    pub fn file_read_corrupt_file(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.fileReadNoSuchFile`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fileReadNoSuchFile"))]
    pub fn file_read_no_such_file(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.fileReadInapplicableStringEncoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileReadInapplicableStringEncoding")
    )]
    pub fn file_read_inapplicable_string_encoding(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.fileReadUnsupportedScheme`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileReadUnsupportedScheme")
    )]
    pub fn file_read_unsupported_scheme(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.fileReadTooLarge`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fileReadTooLarge"))]
    pub fn file_read_too_large(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.fileReadUnknownStringEncoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileReadUnknownStringEncoding")
    )]
    pub fn file_read_unknown_string_encoding(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.fileWriteUnknown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fileWriteUnknown"))]
    pub fn file_write_unknown(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.fileWriteNoPermission`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileWriteNoPermission")
    )]
    pub fn file_write_no_permission(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.fileWriteInvalidFileName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileWriteInvalidFileName")
    )]
    pub fn file_write_invalid_file_name(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.fileWriteFileExists`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileWriteFileExists")
    )]
    pub fn file_write_file_exists(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }
}

impl CocoaError {
    /// `Foundation.CocoaError.fileWriteInapplicableStringEncoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileWriteInapplicableStringEncoding")
    )]
    pub fn file_write_inapplicable_string_encoding(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.fileWriteUnsupportedScheme`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileWriteUnsupportedScheme")
    )]
    pub fn file_write_unsupported_scheme(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.fileWriteOutOfSpace`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileWriteOutOfSpace")
    )]
    pub fn file_write_out_of_space(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.fileWriteVolumeReadOnly`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileWriteVolumeReadOnly")
    )]
    pub fn file_write_volume_read_only(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.fileManagerUnmountUnknown`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "fileManagerUnmountUnknown",
            available = "macOS 15.0"
        )
    )]
    pub fn file_manager_unmount_unknown(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.fileManagerUnmountBusy`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileManagerUnmountBusy", available = "macOS 15.0")
    )]
    pub fn file_manager_unmount_busy(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.keyValueValidation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "keyValueValidation"))]
    pub fn key_value_validation(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.formatting`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "formatting"))]
    pub fn formatting(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.userCancelled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "userCancelled"))]
    pub fn user_cancelled(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.featureUnsupported`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "featureUnsupported"))]
    pub fn feature_unsupported(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }
}

impl CocoaError {
    /// `Foundation.CocoaError.executableNotLoadable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "executableNotLoadable")
    )]
    pub fn executable_not_loadable(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.executableArchitectureMismatch`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "executableArchitectureMismatch")
    )]
    pub fn executable_architecture_mismatch(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.executableRuntimeMismatch`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "executableRuntimeMismatch")
    )]
    pub fn executable_runtime_mismatch(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.executableLoad`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "executableLoad"))]
    pub fn executable_load(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.executableLink`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "executableLink"))]
    pub fn executable_link(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.propertyListReadCorrupt`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "propertyListReadCorrupt")
    )]
    pub fn property_list_read_corrupt(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.propertyListReadUnknownVersion`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "propertyListReadUnknownVersion")
    )]
    pub fn property_list_read_unknown_version(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.propertyListReadStream`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "propertyListReadStream")
    )]
    pub fn property_list_read_stream(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.propertyListWriteStream`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "propertyListWriteStream")
    )]
    pub fn property_list_write_stream(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.propertyListWriteInvalid`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "propertyListWriteInvalid")
    )]
    pub fn property_list_write_invalid(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }
}
