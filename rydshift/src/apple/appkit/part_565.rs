// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl FileManager {
    /// `Foundation.FileManager.init(authorization:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(authorization:)", module = "AppKit")
    )]
    pub fn with_authorization(
        platform: Platform,
        authorization: &NsWorkspaceAuthorization,
    ) -> FileManager {
        let _ = authorization;
        platform.never()
    }
}

impl FileWrapper {
    /// `Foundation.FileWrapper.icon`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "icon", module = "AppKit"))]
    pub fn icon(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `Foundation.FileWrapper.icon`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "icon", set, module = "AppKit")
    )]
    pub fn set_icon(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }
}

impl NsAffineTransform {
    /// `Foundation.NSAffineTransform.transform(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "transform(_:)", module = "AppKit")
    )]
    pub fn transform_ns_bezier_path(&self, path: &NsBezierPath) -> NsBezierPath {
        let _ = path;
        match self.absent {}
    }

    /// `Foundation.NSAffineTransform.set()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "set()", module = "AppKit"))]
    pub fn set(&self) {
        match self.absent {}
    }

    /// `Foundation.NSAffineTransform.concat()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "concat()", module = "AppKit"))]
    pub fn concat(&self) {
        match self.absent {}
    }
}

impl NsAppleScript {
    /// `Foundation.NSAppleScript.richTextSource`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "richTextSource", module = "AppKit")
    )]
    pub fn rich_text_source(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }
}
