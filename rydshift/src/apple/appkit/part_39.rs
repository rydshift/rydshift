// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAttributedStringDocumentReadingOptionKey {
    /// `AppKit.NSAttributedString.DocumentReadingOptionKey.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", module = "AppKit"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsAttributedStringDocumentReadingOptionKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentReadingOptionKey.init(rawValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rawValue:)", module = "AppKit")
    )]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> NsAttributedStringDocumentReadingOptionKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentReadingOptionKey.documentType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "documentType", module = "AppKit")
    )]
    pub fn document_type(platform: Platform) -> NsAttributedStringDocumentReadingOptionKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentReadingOptionKey.defaultAttributes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultAttributes", module = "AppKit")
    )]
    pub fn default_attributes(platform: Platform) -> NsAttributedStringDocumentReadingOptionKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentReadingOptionKey.characterEncoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "characterEncoding", module = "AppKit")
    )]
    pub fn character_encoding(platform: Platform) -> NsAttributedStringDocumentReadingOptionKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentReadingOptionKey.targetTextScaling`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "targetTextScaling", module = "AppKit")
    )]
    pub fn target_text_scaling(platform: Platform) -> NsAttributedStringDocumentReadingOptionKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentReadingOptionKey.sourceTextScaling`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "sourceTextScaling", module = "AppKit")
    )]
    pub fn source_text_scaling(platform: Platform) -> NsAttributedStringDocumentReadingOptionKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentReadingOptionKey.textKit1ListMarkerFormatDocumentOption`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "textKit1ListMarkerFormatDocumentOption",
            module = "AppKit"
        )
    )]
    pub fn text_kit1_list_marker_format_document_option(
        platform: Platform,
    ) -> NsAttributedStringDocumentReadingOptionKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentReadingOptionKey.textEncodingName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textEncodingName", module = "AppKit")
    )]
    pub fn text_encoding_name(platform: Platform) -> NsAttributedStringDocumentReadingOptionKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentReadingOptionKey.baseURL`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "baseURL", module = "AppKit")
    )]
    pub fn base_url(platform: Platform) -> NsAttributedStringDocumentReadingOptionKey {
        platform.never()
    }
}

impl NsAttributedStringDocumentReadingOptionKey {
    /// `AppKit.NSAttributedString.DocumentReadingOptionKey.timeout`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "timeout", module = "AppKit")
    )]
    pub fn timeout(platform: Platform) -> NsAttributedStringDocumentReadingOptionKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentReadingOptionKey.webPreferences`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "webPreferences", module = "AppKit")
    )]
    pub fn web_preferences(platform: Platform) -> NsAttributedStringDocumentReadingOptionKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentReadingOptionKey.webResourceLoadDelegate`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "webResourceLoadDelegate", module = "AppKit")
    )]
    pub fn web_resource_load_delegate(
        platform: Platform,
    ) -> NsAttributedStringDocumentReadingOptionKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentReadingOptionKey.textSizeMultiplier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textSizeMultiplier", module = "AppKit")
    )]
    pub fn text_size_multiplier(platform: Platform) -> NsAttributedStringDocumentReadingOptionKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentReadingOptionKey.fileType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileType", module = "AppKit")
    )]
    pub fn file_type(platform: Platform) -> NsAttributedStringDocumentReadingOptionKey {
        platform.never()
    }
}

/// `Foundation.NSAttributedString.DocumentType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSAttributedString.DocumentType")
)]
pub struct NsAttributedStringDocumentType {
    pub(crate) absent: Absent,
}

impl Clone for NsAttributedStringDocumentType {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
