// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl StringStyle {
    /// `Foundation.StringStyle.format(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "format(_:)"))]
    pub fn format(&self, value: &str) -> String {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.StringStyle.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

/// `Foundation.StringTransform`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.StringTransform")
)]
pub struct StringTransform {
    pub(crate) absent: Absent,
}

impl Clone for StringTransform {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl StringTransform {
    /// `Foundation.StringTransform.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> StringTransform {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.StringTransform.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> StringTransform {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.StringTransform.latinToKatakana`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "latinToKatakana"))]
    pub fn latin_to_katakana(platform: Platform) -> StringTransform {
        platform.never()
    }

    /// `Foundation.StringTransform.latinToHiragana`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "latinToHiragana"))]
    pub fn latin_to_hiragana(platform: Platform) -> StringTransform {
        platform.never()
    }

    /// `Foundation.StringTransform.latinToHangul`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "latinToHangul"))]
    pub fn latin_to_hangul(platform: Platform) -> StringTransform {
        platform.never()
    }

    /// `Foundation.StringTransform.latinToArabic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "latinToArabic"))]
    pub fn latin_to_arabic(platform: Platform) -> StringTransform {
        platform.never()
    }

    /// `Foundation.StringTransform.latinToHebrew`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "latinToHebrew"))]
    pub fn latin_to_hebrew(platform: Platform) -> StringTransform {
        platform.never()
    }

    /// `Foundation.StringTransform.latinToThai`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "latinToThai"))]
    pub fn latin_to_thai(platform: Platform) -> StringTransform {
        platform.never()
    }

    /// `Foundation.StringTransform.latinToCyrillic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "latinToCyrillic"))]
    pub fn latin_to_cyrillic(platform: Platform) -> StringTransform {
        platform.never()
    }

    /// `Foundation.StringTransform.latinToGreek`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "latinToGreek"))]
    pub fn latin_to_greek(platform: Platform) -> StringTransform {
        platform.never()
    }
}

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
