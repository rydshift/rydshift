// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NspictImageRep {
    /// `AppKit.NSPICTImageRep.init(data:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(data:)"))]
    pub fn with_data(platform: Platform, pict_data: &[u8]) -> Option<NspictImageRep> {
        let _ = pict_data;
        platform.never()
    }

    /// `AppKit.NSPICTImageRep.pictRepresentation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pictRepresentation"))]
    pub fn pict_representation(&self) -> Vec<u8> {
        match self.absent {}
    }

    /// `AppKit.NSPICTImageRep.boundingBox`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "boundingBox"))]
    pub fn bounding_box(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSPICTImageRep.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NspictImageRep {
        platform.never()
    }

    /// `AppKit.NSPICTImageRep.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NspictImageRep> {
        let _ = coder;
        platform.never()
    }
}

impl CgRect {
    /// `CoreFoundation.CGRect.fill(using:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "fill(using:)", module = "AppKit")
    )]
    pub fn fill(&self, platform: Platform, operation: NsCompositingOperation) {
        let _ = operation;
        platform.never()
    }

    /// `CoreFoundation.CGRect.frame(withWidth:using:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "frame(withWidth:using:)", module = "AppKit")
    )]
    pub fn frame(&self, platform: Platform, width: f64, operation: NsCompositingOperation) {
        let _ = (width, operation);
        platform.never()
    }

    /// `CoreFoundation.CGRect.clip()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "clip()", module = "AppKit"))]
    pub fn clip(&self, platform: Platform) {
        platform.never()
    }
}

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
