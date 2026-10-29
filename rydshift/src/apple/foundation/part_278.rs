// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl StringTransform {
    /// `Foundation.StringTransform.toLatin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "toLatin"))]
    pub fn to_latin(platform: Platform) -> StringTransform {
        platform.never()
    }

    /// `Foundation.StringTransform.mandarinToLatin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "mandarinToLatin"))]
    pub fn mandarin_to_latin(platform: Platform) -> StringTransform {
        platform.never()
    }

    /// `Foundation.StringTransform.hiraganaToKatakana`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hiraganaToKatakana"))]
    pub fn hiragana_to_katakana(platform: Platform) -> StringTransform {
        platform.never()
    }

    /// `Foundation.StringTransform.fullwidthToHalfwidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fullwidthToHalfwidth")
    )]
    pub fn fullwidth_to_halfwidth(platform: Platform) -> StringTransform {
        platform.never()
    }

    /// `Foundation.StringTransform.toXMLHex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "toXMLHex"))]
    pub fn to_xml_hex(platform: Platform) -> StringTransform {
        platform.never()
    }

    /// `Foundation.StringTransform.toUnicodeName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "toUnicodeName"))]
    pub fn to_unicode_name(platform: Platform) -> StringTransform {
        platform.never()
    }

    /// `Foundation.StringTransform.stripCombiningMarks`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "stripCombiningMarks")
    )]
    pub fn strip_combining_marks(platform: Platform) -> StringTransform {
        platform.never()
    }

    /// `Foundation.StringTransform.stripDiacritics`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "stripDiacritics"))]
    pub fn strip_diacritics(platform: Platform) -> StringTransform {
        platform.never()
    }
}

/// `Swift.String`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Swift.String"))]
#[derive(Clone, Copy)]
pub struct SwiftString {
    absent: Absent,
}

impl SwiftString {
    /// `Swift.String(_:)`: `text` as Swift's.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, text: &str) -> SwiftString {
        let _ = text;
        platform.never()
    }

    /// `Swift.String.description`: the text as Rust's.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn text(&self) -> String {
        match self.absent {}
    }
}

/// `Foundation.TermOfAddress`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.TermOfAddress"))]
pub struct TermOfAddress {
    pub(crate) absent: Absent,
}

impl Clone for TermOfAddress {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl TermOfAddress {
    /// `Foundation.TermOfAddress.language`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "language"))]
    pub fn language(&self) -> Option<LocaleLanguage> {
        match self.absent {}
    }

    /// `Foundation.TermOfAddress.pronouns`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pronouns"))]
    pub fn pronouns(&self) -> Vec<MorphologyPronoun> {
        match self.absent {}
    }

    /// `Foundation.TermOfAddress.neutral`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "neutral"))]
    pub fn neutral(platform: Platform) -> TermOfAddress {
        platform.never()
    }

    /// `Foundation.TermOfAddress.feminine`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "feminine"))]
    pub fn feminine(platform: Platform) -> TermOfAddress {
        platform.never()
    }

    /// `Foundation.TermOfAddress.masculine`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "masculine"))]
    pub fn masculine(platform: Platform) -> TermOfAddress {
        platform.never()
    }

    /// `Foundation.TermOfAddress.currentUser`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "currentUser"))]
    pub fn current_user(platform: Platform) -> TermOfAddress {
        platform.never()
    }

    /// `Foundation.TermOfAddress.localized(language:pronouns:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "localized(language:pronouns:)")
    )]
    pub fn localized(
        platform: Platform,
        language: &LocaleLanguage,
        pronouns: &[&MorphologyPronoun],
    ) -> TermOfAddress {
        let _ = (language, pronouns);
        platform.never()
    }

    /// `Foundation.TermOfAddress.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.Thread`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.Thread"))]
pub struct Thread {
    pub(crate) absent: Absent,
}

impl Clone for Thread {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl Thread {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.Thread`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<Thread> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &Thread) -> bool {
        let _ = other;
        match self.absent {}
    }
}
