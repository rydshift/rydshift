// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAttributedStringDocumentAttributeKey {
    /// `AppKit.NSAttributedString.DocumentAttributeKey.manager`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "manager", module = "AppKit")
    )]
    pub fn manager(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.category`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "category", module = "AppKit")
    )]
    pub fn category(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.appearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "appearance", module = "AppKit")
    )]
    pub fn appearance(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.excludedElements`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "excludedElements", module = "AppKit")
    )]
    pub fn excluded_elements(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.textEncodingName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textEncodingName", module = "AppKit")
    )]
    pub fn text_encoding_name(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.prefixSpaces`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "prefixSpaces", module = "AppKit")
    )]
    pub fn prefix_spaces(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.leftMargin`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "leftMargin", module = "AppKit")
    )]
    pub fn left_margin(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.rightMargin`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "rightMargin", module = "AppKit")
    )]
    pub fn right_margin(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.topMargin`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "topMargin", module = "AppKit")
    )]
    pub fn top_margin(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.bottomMargin`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "bottomMargin", module = "AppKit")
    )]
    pub fn bottom_margin(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }
}

/// `Foundation.NSAttributedString.DocumentReadingOptionKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSAttributedString.DocumentReadingOptionKey")
)]
pub struct NsAttributedStringDocumentReadingOptionKey {
    pub(crate) absent: Absent,
}

impl Clone for NsAttributedStringDocumentReadingOptionKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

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
