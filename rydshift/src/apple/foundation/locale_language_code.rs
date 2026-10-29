// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.Locale.LanguageCode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.Locale.LanguageCode")
)]
pub struct LocaleLanguageCode {
    pub(crate) absent: Absent,
}

impl Clone for LocaleLanguageCode {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl LocaleLanguageCode {
    /// `Foundation.Locale.LanguageCode.init(stringLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(stringLiteral:)"))]
    pub fn with_string_literal(platform: Platform, value: &str) -> LocaleLanguageCode {
        let _ = value;
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, identifier: &str) -> LocaleLanguageCode {
        let _ = identifier;
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Locale.LanguageCode.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> String {
        match self.absent {}
    }

    /// Sets `Foundation.Locale.LanguageCode.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier", set))]
    pub fn set_identifier(&mut self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Locale.LanguageCode.unidentified`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "unidentified"))]
    pub fn unidentified(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.uncoded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "uncoded"))]
    pub fn uncoded(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.multiple`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "multiple"))]
    pub fn multiple(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.unavailable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "unavailable"))]
    pub fn unavailable(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }
}

impl LocaleLanguageCode {
    /// `Foundation.Locale.LanguageCode.ainu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ainu"))]
    pub fn ainu(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.albanian`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "albanian"))]
    pub fn albanian(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.amharic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "amharic"))]
    pub fn amharic(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.apacheWestern`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "apacheWestern"))]
    pub fn apache_western(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.arabic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "arabic"))]
    pub fn arabic(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.armenian`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "armenian"))]
    pub fn armenian(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.assamese`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "assamese"))]
    pub fn assamese(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.assyrian`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "assyrian"))]
    pub fn assyrian(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.azerbaijani`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "azerbaijani"))]
    pub fn azerbaijani(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.bangla`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bangla"))]
    pub fn bangla(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }
}

impl LocaleLanguageCode {
    /// `Foundation.Locale.LanguageCode.belarusian`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "belarusian"))]
    pub fn belarusian(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.bodo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bodo"))]
    pub fn bodo(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.bulgarian`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bulgarian"))]
    pub fn bulgarian(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.burmese`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "burmese"))]
    pub fn burmese(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.cantonese`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cantonese"))]
    pub fn cantonese(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.catalan`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "catalan"))]
    pub fn catalan(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.cherokee`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cherokee"))]
    pub fn cherokee(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.chinese`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "chinese"))]
    pub fn chinese(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.croatian`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "croatian"))]
    pub fn croatian(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }

    /// `Foundation.Locale.LanguageCode.czech`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "czech"))]
    pub fn czech(platform: Platform) -> LocaleLanguageCode {
        platform.never()
    }
}
