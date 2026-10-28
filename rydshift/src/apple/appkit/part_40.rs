// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAttributedStringDocumentType {
    /// `AppKit.NSAttributedString.DocumentType.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", module = "AppKit"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsAttributedStringDocumentType {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentType.init(rawValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rawValue:)", module = "AppKit")
    )]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsAttributedStringDocumentType {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentType.plain`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "plain", module = "AppKit")
    )]
    pub fn plain(platform: Platform) -> NsAttributedStringDocumentType {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentType.rtf`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "rtf", module = "AppKit")
    )]
    pub fn rtf(platform: Platform) -> NsAttributedStringDocumentType {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentType.rtfd`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "rtfd", module = "AppKit")
    )]
    pub fn rtfd(platform: Platform) -> NsAttributedStringDocumentType {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentType.html`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "html", module = "AppKit")
    )]
    pub fn html(platform: Platform) -> NsAttributedStringDocumentType {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentType.macSimpleText`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "macSimpleText", module = "AppKit")
    )]
    pub fn mac_simple_text(platform: Platform) -> NsAttributedStringDocumentType {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentType.docFormat`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "docFormat", module = "AppKit")
    )]
    pub fn doc_format(platform: Platform) -> NsAttributedStringDocumentType {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentType.wordML`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "wordML", module = "AppKit")
    )]
    pub fn word_ml(platform: Platform) -> NsAttributedStringDocumentType {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentType.webArchive`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "webArchive", module = "AppKit")
    )]
    pub fn web_archive(platform: Platform) -> NsAttributedStringDocumentType {
        platform.never()
    }
}

impl NsAttributedStringDocumentType {
    /// `AppKit.NSAttributedString.DocumentType.officeOpenXML`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "officeOpenXML", module = "AppKit")
    )]
    pub fn office_open_xml(platform: Platform) -> NsAttributedStringDocumentType {
        platform.never()
    }

    /// `AppKit.NSAttributedString.DocumentType.openDocument`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "openDocument", module = "AppKit")
    )]
    pub fn open_document(platform: Platform) -> NsAttributedStringDocumentType {
        platform.never()
    }
}

/// `Foundation.NSAttributedString.SpellingState`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "Foundation.NSAttributedString.SpellingState")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsAttributedStringSpellingState {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "spelling"))]
    Spelling,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "grammar"))]
    Grammar,
}

/// `Foundation.NSAttributedString.TextEffectStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSAttributedString.TextEffectStyle")
)]
pub struct NsAttributedStringTextEffectStyle {
    pub(crate) absent: Absent,
}

impl Clone for NsAttributedStringTextEffectStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAttributedStringTextEffectStyle {
    /// `AppKit.NSAttributedString.TextEffectStyle.init(rawValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rawValue:)", module = "AppKit")
    )]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> NsAttributedStringTextEffectStyle {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAttributedString.TextEffectStyle.letterpressStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "letterpressStyle", module = "AppKit")
    )]
    pub fn letterpress_style(platform: Platform) -> NsAttributedStringTextEffectStyle {
        platform.never()
    }
}

/// `Foundation.NSAttributedString.TextHighlightColorScheme`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSAttributedString.TextHighlightColorScheme")
)]
pub struct NsAttributedStringTextHighlightColorScheme {
    pub(crate) absent: Absent,
}

impl Clone for NsAttributedStringTextHighlightColorScheme {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAttributedStringTextHighlightColorScheme {
    /// `AppKit.NSAttributedString.TextHighlightColorScheme.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", module = "AppKit"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsAttributedStringTextHighlightColorScheme {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAttributedString.TextHighlightColorScheme.init(rawValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(rawValue:)", module = "AppKit")
    )]
    pub fn with_raw_value(
        platform: Platform,
        raw_value: &str,
    ) -> NsAttributedStringTextHighlightColorScheme {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAttributedString.TextHighlightColorScheme.default`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "default", module = "AppKit")
    )]
    pub fn default(platform: Platform) -> NsAttributedStringTextHighlightColorScheme {
        platform.never()
    }

    /// `AppKit.NSAttributedString.TextHighlightColorScheme.purple`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "purple", module = "AppKit")
    )]
    pub fn purple(platform: Platform) -> NsAttributedStringTextHighlightColorScheme {
        platform.never()
    }

    /// `AppKit.NSAttributedString.TextHighlightColorScheme.pink`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "pink", module = "AppKit")
    )]
    pub fn pink(platform: Platform) -> NsAttributedStringTextHighlightColorScheme {
        platform.never()
    }

    /// `AppKit.NSAttributedString.TextHighlightColorScheme.orange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "orange", module = "AppKit")
    )]
    pub fn orange(platform: Platform) -> NsAttributedStringTextHighlightColorScheme {
        platform.never()
    }

    /// `AppKit.NSAttributedString.TextHighlightColorScheme.mint`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "mint", module = "AppKit")
    )]
    pub fn mint(platform: Platform) -> NsAttributedStringTextHighlightColorScheme {
        platform.never()
    }

    /// `AppKit.NSAttributedString.TextHighlightColorScheme.blue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "blue", module = "AppKit")
    )]
    pub fn blue(platform: Platform) -> NsAttributedStringTextHighlightColorScheme {
        platform.never()
    }
}
