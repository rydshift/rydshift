// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl CocoaError {
    /// `Foundation.CocoaError.textReadInapplicableDocumentType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "textReadInapplicableDocumentType",
            module = "AppKit"
        )
    )]
    pub fn text_read_inapplicable_document_type(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.textWriteInapplicableDocumentType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "textWriteInapplicableDocumentType",
            module = "AppKit"
        )
    )]
    pub fn text_write_inapplicable_document_type(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.serviceApplicationNotFound`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "serviceApplicationNotFound", module = "AppKit")
    )]
    pub fn service_application_not_found(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.serviceApplicationLaunchFailed`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "serviceApplicationLaunchFailed",
            module = "AppKit"
        )
    )]
    pub fn service_application_launch_failed(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.serviceRequestTimedOut`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "serviceRequestTimedOut", module = "AppKit")
    )]
    pub fn service_request_timed_out(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.serviceInvalidPasteboardData`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "serviceInvalidPasteboardData", module = "AppKit")
    )]
    pub fn service_invalid_pasteboard_data(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.serviceMalformedServiceDictionary`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "serviceMalformedServiceDictionary",
            module = "AppKit"
        )
    )]
    pub fn service_malformed_service_dictionary(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.serviceMiscellaneous`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "serviceMiscellaneous", module = "AppKit")
    )]
    pub fn service_miscellaneous(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.sharingServiceNotConfigured`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "sharingServiceNotConfigured", module = "AppKit")
    )]
    pub fn sharing_service_not_configured(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.fontAssetDownloadError`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fontAssetDownloadError", module = "AppKit")
    )]
    pub fn font_asset_download_error(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }
}

impl CocoaError {
    /// `Foundation.CocoaError.isServiceError`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isServiceError", module = "AppKit")
    )]
    pub fn is_service_error(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.CocoaError.isSharingServiceError`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isSharingServiceError", module = "AppKit")
    )]
    pub fn is_sharing_service_error(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.CocoaError.isTextReadWriteError`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isTextReadWriteError", module = "AppKit")
    )]
    pub fn is_text_read_write_error(&self) -> bool {
        match self.absent {}
    }

    /// `Foundation.CocoaError.isFontError`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isFontError", module = "AppKit")
    )]
    pub fn is_font_error(&self) -> bool {
        match self.absent {}
    }
}

impl CocoaErrorCode {
    /// `Foundation.CocoaError.Code.textReadInapplicableDocumentType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "textReadInapplicableDocumentType",
            module = "AppKit"
        )
    )]
    pub fn text_read_inapplicable_document_type(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.textWriteInapplicableDocumentType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "textWriteInapplicableDocumentType",
            module = "AppKit"
        )
    )]
    pub fn text_write_inapplicable_document_type(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.serviceApplicationNotFound`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "serviceApplicationNotFound", module = "AppKit")
    )]
    pub fn service_application_not_found(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.serviceApplicationLaunchFailed`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "serviceApplicationLaunchFailed",
            module = "AppKit"
        )
    )]
    pub fn service_application_launch_failed(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.serviceRequestTimedOut`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "serviceRequestTimedOut", module = "AppKit")
    )]
    pub fn service_request_timed_out(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.serviceInvalidPasteboardData`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "serviceInvalidPasteboardData", module = "AppKit")
    )]
    pub fn service_invalid_pasteboard_data(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.serviceMalformedServiceDictionary`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "serviceMalformedServiceDictionary",
            module = "AppKit"
        )
    )]
    pub fn service_malformed_service_dictionary(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.serviceMiscellaneousError`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "serviceMiscellaneousError", module = "AppKit")
    )]
    pub fn service_miscellaneous_error(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.sharingServiceNotConfigured`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "sharingServiceNotConfigured", module = "AppKit")
    )]
    pub fn sharing_service_not_configured(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }

    /// `Foundation.CocoaError.Code.fontAssetDownloadError`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fontAssetDownloadError", module = "AppKit")
    )]
    pub fn font_asset_download_error(platform: Platform) -> CocoaErrorCode {
        platform.never()
    }
}
