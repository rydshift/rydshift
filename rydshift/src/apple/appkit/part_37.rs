// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAttributedStringDocumentAttributeKey {
    /// `AppKit.NSAttributedString.DocumentAttributeKey.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", module = "AppKit"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsAttributedStringDocumentAttributeKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.init(rawValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rawValue:)", module = "AppKit")
    )]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> NsAttributedStringDocumentAttributeKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.documentType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "documentType", module = "AppKit")
    )]
    pub fn document_type(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.characterEncoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "characterEncoding", module = "AppKit")
    )]
    pub fn character_encoding(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.defaultAttributes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultAttributes", module = "AppKit")
    )]
    pub fn default_attributes(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.paperSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "paperSize", module = "AppKit")
    )]
    pub fn paper_size(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.viewSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "viewSize", module = "AppKit")
    )]
    pub fn view_size(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.viewZoom`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "viewZoom", module = "AppKit")
    )]
    pub fn view_zoom(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.viewMode`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "viewMode", module = "AppKit")
    )]
    pub fn view_mode(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.defaultFontExcluded`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultFontExcluded", module = "AppKit")
    )]
    pub fn default_font_excluded(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }
}

impl NsAttributedStringDocumentAttributeKey {
    /// `AppKit.NSAttributedString.DocumentAttributeKey.readOnly`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "readOnly", module = "AppKit")
    )]
    pub fn read_only(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.backgroundColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "backgroundColor", module = "AppKit")
    )]
    pub fn background_color(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.hyphenationFactor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "hyphenationFactor", module = "AppKit")
    )]
    pub fn hyphenation_factor(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.defaultTabInterval`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultTabInterval", module = "AppKit")
    )]
    pub fn default_tab_interval(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.textLayoutSections`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textLayoutSections", module = "AppKit")
    )]
    pub fn text_layout_sections(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.textScaling`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textScaling", module = "AppKit")
    )]
    pub fn text_scaling(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.sourceTextScaling`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "sourceTextScaling", module = "AppKit")
    )]
    pub fn source_text_scaling(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.cocoaVersion`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "cocoaVersion", module = "AppKit")
    )]
    pub fn cocoa_version(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.converted`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "converted", module = "AppKit")
    )]
    pub fn converted(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentAttributeKey.fileType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fileType", module = "AppKit")
    )]
    pub fn file_type(platform: Platform) -> NsAttributedStringDocumentAttributeKey {
        platform.never()
    }
}
