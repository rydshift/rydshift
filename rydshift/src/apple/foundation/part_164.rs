// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsLinguisticTag {
    /// `Foundation.NSLinguisticTag.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsLinguisticTag {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.NSLinguisticTag.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsLinguisticTag {
        let _ = raw_value;
        platform.never()
    }
}

/// `Foundation.NSLinguisticTagScheme`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.NSLinguisticTagScheme")
)]
pub struct NsLinguisticTagScheme {
    pub(crate) absent: Absent,
}

impl Clone for NsLinguisticTagScheme {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsLinguisticTagScheme {
    /// `Foundation.NSLinguisticTagScheme.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsLinguisticTagScheme {
        let _ = raw_value;
        platform.never()
    }

    /// `Foundation.NSLinguisticTagScheme.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsLinguisticTagScheme {
        let _ = raw_value;
        platform.never()
    }
}

/// `Foundation.NSLinguisticTagger.Options`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSLinguisticTagger.Options", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsLinguisticTaggerOptions(pub usize);

impl std::ops::BitOr for NsLinguisticTaggerOptions {
    type Output = NsLinguisticTaggerOptions;

    fn bitor(self, other: NsLinguisticTaggerOptions) -> NsLinguisticTaggerOptions {
        NsLinguisticTaggerOptions(self.0 | other.0)
    }
}

impl NsLinguisticTaggerOptions {
    /// `Foundation.NSLinguisticTagger.Options.omitWords`.
    pub const OMIT_WORDS: NsLinguisticTaggerOptions = NsLinguisticTaggerOptions(1);

    /// `Foundation.NSLinguisticTagger.Options.omitPunctuation`.
    pub const OMIT_PUNCTUATION: NsLinguisticTaggerOptions = NsLinguisticTaggerOptions(2);

    /// `Foundation.NSLinguisticTagger.Options.omitWhitespace`.
    pub const OMIT_WHITESPACE: NsLinguisticTaggerOptions = NsLinguisticTaggerOptions(4);

    /// `Foundation.NSLinguisticTagger.Options.omitOther`.
    pub const OMIT_OTHER: NsLinguisticTaggerOptions = NsLinguisticTaggerOptions(8);

    /// `Foundation.NSLinguisticTagger.Options.joinNames`.
    pub const JOIN_NAMES: NsLinguisticTaggerOptions = NsLinguisticTaggerOptions(16);
}

/// `Foundation.NSLinguisticTaggerUnit`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "Foundation.NSLinguisticTaggerUnit")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsLinguisticTaggerUnit(pub isize);

impl NsLinguisticTaggerUnit {
    /// `Foundation.NSLinguisticTaggerUnit.word`.
    pub const WORD: NsLinguisticTaggerUnit = NsLinguisticTaggerUnit(0);

    /// `Foundation.NSLinguisticTaggerUnit.sentence`.
    pub const SENTENCE: NsLinguisticTaggerUnit = NsLinguisticTaggerUnit(1);

    /// `Foundation.NSLinguisticTaggerUnit.paragraph`.
    pub const PARAGRAPH: NsLinguisticTaggerUnit = NsLinguisticTaggerUnit(2);

    /// `Foundation.NSLinguisticTaggerUnit.document`.
    pub const DOCUMENT: NsLinguisticTaggerUnit = NsLinguisticTaggerUnit(3);
}

/// `Foundation.NSLocale`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSLocale"))]
pub struct NsLocale {
    pub(crate) absent: Absent,
}

impl Clone for NsLocale {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsLocale {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSLocale`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsLocale> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsLocale) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsLocale {
    /// `Foundation.NSLocale.displayName(forKey:value:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "displayName(forKey:value:)"))]
    pub fn display_name(&self, key: &NsLocaleKey, value: &NsObject) -> Option<String> {
        let _ = (key, value);
        match self.absent {}
    }

    /// `Foundation.NSLocale.init(localeIdentifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(localeIdentifier:)"))]
    pub fn with_locale_identifier(platform: Platform, string: &str) -> NsLocale {
        let _ = string;
        platform.never()
    }

    /// `Foundation.NSLocale.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsLocale> {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSLocale.localeIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localeIdentifier"))]
    pub fn locale_identifier(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSLocale.localizedString(forLocaleIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "localizedString(forLocaleIdentifier:)")
    )]
    pub fn localized_string_for_locale_identifier(&self, locale_identifier: &str) -> String {
        let _ = locale_identifier;
        match self.absent {}
    }

    /// `Foundation.NSLocale.languageCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "languageCode"))]
    pub fn language_code(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSLocale.localizedString(forLanguageCode:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "localizedString(forLanguageCode:)")
    )]
    pub fn localized_string_for_language_code(&self, language_code: &str) -> Option<String> {
        let _ = language_code;
        match self.absent {}
    }

    /// `Foundation.NSLocale.languageIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "languageIdentifier"))]
    pub fn language_identifier(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.NSLocale.localizedString(forCountryCode:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "localizedString(forCountryCode:)")
    )]
    pub fn localized_string_for_country_code(&self, country_code: &str) -> Option<String> {
        let _ = country_code;
        match self.absent {}
    }

    /// `Foundation.NSLocale.regionCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "regionCode"))]
    pub fn region_code(&self) -> Option<String> {
        match self.absent {}
    }
}
