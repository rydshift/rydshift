// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
    rydshift_tool::apple(raw = "Foundation.NSAttributedString.SpellingState")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsAttributedStringSpellingState(pub isize);

impl NsAttributedStringSpellingState {
    /// `Foundation.NSAttributedString.SpellingState.spelling`.
    pub const SPELLING: NsAttributedStringSpellingState = NsAttributedStringSpellingState(1);

    /// `Foundation.NSAttributedString.SpellingState.grammar`.
    pub const GRAMMAR: NsAttributedStringSpellingState = NsAttributedStringSpellingState(2);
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
