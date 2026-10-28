// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl CocoaErrorCode {
    /// `Foundation.CocoaError.Code.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.CocoaError.Code.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: isize) -> CocoaErrorCode {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.CocoaError.Code.fileNoSuchFile`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fileNoSuchFile"))]
    pub fn file_no_such_file(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.fileLocking`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fileLocking"))]
    pub fn file_locking(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.fileReadUnknown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fileReadUnknown"))]
    pub fn file_read_unknown(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.fileReadNoPermission`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileReadNoPermission")
    )]
    pub fn file_read_no_permission(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.fileReadInvalidFileName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileReadInvalidFileName")
    )]
    pub fn file_read_invalid_file_name(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.fileReadCorruptFile`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileReadCorruptFile")
    )]
    pub fn file_read_corrupt_file(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.fileReadNoSuchFile`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fileReadNoSuchFile"))]
    pub fn file_read_no_such_file(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.fileReadInapplicableStringEncoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileReadInapplicableStringEncoding")
    )]
    pub fn file_read_inapplicable_string_encoding(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }
}

impl CocoaErrorCode {
    /// `Foundation.CocoaError.Code.fileReadUnsupportedScheme`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileReadUnsupportedScheme")
    )]
    pub fn file_read_unsupported_scheme(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.fileReadTooLarge`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fileReadTooLarge"))]
    pub fn file_read_too_large(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.fileReadUnknownStringEncoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileReadUnknownStringEncoding")
    )]
    pub fn file_read_unknown_string_encoding(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.fileWriteUnknown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fileWriteUnknown"))]
    pub fn file_write_unknown(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.fileWriteNoPermission`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileWriteNoPermission")
    )]
    pub fn file_write_no_permission(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.fileWriteInvalidFileName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileWriteInvalidFileName")
    )]
    pub fn file_write_invalid_file_name(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.fileWriteFileExists`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileWriteFileExists")
    )]
    pub fn file_write_file_exists(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.fileWriteInapplicableStringEncoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileWriteInapplicableStringEncoding")
    )]
    pub fn file_write_inapplicable_string_encoding(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.fileWriteUnsupportedScheme`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileWriteUnsupportedScheme")
    )]
    pub fn file_write_unsupported_scheme(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.fileWriteOutOfSpace`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileWriteOutOfSpace")
    )]
    pub fn file_write_out_of_space(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }
}

impl CocoaErrorCode {
    /// `Foundation.CocoaError.Code.fileWriteVolumeReadOnly`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileWriteVolumeReadOnly")
    )]
    pub fn file_write_volume_read_only(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.fileManagerUnmountUnknown`.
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

    /// `Foundation.CocoaError.Code.fileManagerUnmountBusy`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileManagerUnmountBusy", available = "macOS 15.0")
    )]
    pub fn file_manager_unmount_busy(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.keyValueValidation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "keyValueValidation"))]
    pub fn key_value_validation(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.formatting`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "formatting"))]
    pub fn formatting(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.userCancelled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "userCancelled"))]
    pub fn user_cancelled(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.featureUnsupported`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "featureUnsupported"))]
    pub fn feature_unsupported(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.executableNotLoadable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "executableNotLoadable")
    )]
    pub fn executable_not_loadable(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.executableArchitectureMismatch`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "executableArchitectureMismatch")
    )]
    pub fn executable_architecture_mismatch(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.executableRuntimeMismatch`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "executableRuntimeMismatch")
    )]
    pub fn executable_runtime_mismatch(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }
}
