// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAttributedStringDocumentAttributeKey {
    /// `UIKit.NSAttributedString.DocumentAttributeKey.readOnly`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "readOnly", module = "UIKit")
    )]
    pub fn read_only(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `UIKit.NSAttributedString.DocumentAttributeKey.backgroundColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "backgroundColor", module = "UIKit")
    )]
    pub fn background_color(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `UIKit.NSAttributedString.DocumentAttributeKey.hyphenationFactor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "hyphenationFactor", module = "UIKit")
    )]
    pub fn hyphenation_factor(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `UIKit.NSAttributedString.DocumentAttributeKey.defaultTabInterval`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultTabInterval", module = "UIKit")
    )]
    pub fn default_tab_interval(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `UIKit.NSAttributedString.DocumentAttributeKey.textLayoutSections`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textLayoutSections", module = "UIKit")
    )]
    pub fn text_layout_sections(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `UIKit.NSAttributedString.DocumentAttributeKey.textScaling`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textScaling", module = "UIKit")
    )]
    pub fn text_scaling(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `UIKit.NSAttributedString.DocumentAttributeKey.sourceTextScaling`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "sourceTextScaling", module = "UIKit")
    )]
    pub fn source_text_scaling(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `UIKit.NSAttributedString.DocumentAttributeKey.cocoaVersionDocumentAttribute`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "cocoaVersionDocumentAttribute", module = "UIKit")
    )]
    pub fn cocoa_version_document_attribute(
        platform: Platform,
    ) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `UIKit.NSAttributedString.DocumentAttributeKey.paperMargin`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "paperMargin", module = "UIKit")
    )]
    pub fn paper_margin(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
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
    /// `UIKit.NSAttributedString.DocumentReadingOptionKey.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", module = "UIKit"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsAttributedStringDocumentReadingOptionKey {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.NSAttributedString.DocumentReadingOptionKey.init(rawValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rawValue:)", module = "UIKit")
    )]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> NsAttributedStringDocumentReadingOptionKey {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.NSAttributedString.DocumentReadingOptionKey.documentType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "documentType", module = "UIKit")
    )]
    pub fn document_type(platform: Platform) -> NsAttributedStringDocumentReadingOptionKey {
        platform.never()
    }

    /// `UIKit.NSAttributedString.DocumentReadingOptionKey.defaultAttributes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultAttributes", module = "UIKit")
    )]
    pub fn default_attributes(platform: Platform) -> NsAttributedStringDocumentReadingOptionKey {
        platform.never()
    }

    /// `UIKit.NSAttributedString.DocumentReadingOptionKey.characterEncoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "characterEncoding", module = "UIKit")
    )]
    pub fn character_encoding(platform: Platform) -> NsAttributedStringDocumentReadingOptionKey {
        platform.never()
    }

    /// `UIKit.NSAttributedString.DocumentReadingOptionKey.targetTextScaling`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "targetTextScaling", module = "UIKit")
    )]
    pub fn target_text_scaling(platform: Platform) -> NsAttributedStringDocumentReadingOptionKey {
        platform.never()
    }

    /// `UIKit.NSAttributedString.DocumentReadingOptionKey.sourceTextScaling`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "sourceTextScaling", module = "UIKit")
    )]
    pub fn source_text_scaling(platform: Platform) -> NsAttributedStringDocumentReadingOptionKey {
        platform.never()
    }

    /// `UIKit.NSAttributedString.DocumentReadingOptionKey.textKit1ListMarkerFormatDocumentOption`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "textKit1ListMarkerFormatDocumentOption",
            module = "UIKit"
        )
    )]
    pub fn text_kit1_list_marker_format_document_option(
        platform: Platform,
    ) -> NsAttributedStringDocumentReadingOptionKey {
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
