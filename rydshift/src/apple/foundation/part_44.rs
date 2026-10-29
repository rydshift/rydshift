// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl LocaleScript {
    /// `Foundation.Locale.Script.init(stringLiteral:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(stringLiteral:)"))]
    pub fn with_string_literal(platform: Platform, value: &str) -> LocaleScript {
        let _ = value;
        platform.never()
    }

    /// `Foundation.Locale.Script.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> String {
        match self.absent {}
    }

    /// Sets `Foundation.Locale.Script.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier", set))]
    pub fn set_identifier(&mut self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `Foundation.Locale.Script.debugDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "debugDescription"))]
    pub fn debug_description(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Locale.Script.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, identifier: &str) -> LocaleScript {
        let _ = identifier;
        platform.never()
    }

    /// `Foundation.Locale.Script.unknown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "unknown"))]
    pub fn unknown(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.hashValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hashValue"))]
    pub fn hash_value(&self) -> isize {
        match self.absent {}
    }

    /// `Foundation.Locale.Script.adlam`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "adlam"))]
    pub fn adlam(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.arabic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "arabic"))]
    pub fn arabic(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.arabicNastaliq`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "arabicNastaliq"))]
    pub fn arabic_nastaliq(platform: Platform) -> LocaleScript {
        platform.never()
    }
}

impl LocaleScript {
    /// `Foundation.Locale.Script.armenian`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "armenian"))]
    pub fn armenian(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.bangla`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "bangla"))]
    pub fn bangla(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.cherokee`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cherokee"))]
    pub fn cherokee(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.cyrillic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cyrillic"))]
    pub fn cyrillic(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.devanagari`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "devanagari"))]
    pub fn devanagari(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.ethiopic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "ethiopic"))]
    pub fn ethiopic(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.georgian`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "georgian"))]
    pub fn georgian(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.greek`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "greek"))]
    pub fn greek(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.gujarati`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "gujarati"))]
    pub fn gujarati(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.gurmukhi`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "gurmukhi"))]
    pub fn gurmukhi(platform: Platform) -> LocaleScript {
        platform.never()
    }
}

impl LocaleScript {
    /// `Foundation.Locale.Script.hanifiRohingya`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hanifiRohingya"))]
    pub fn hanifi_rohingya(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.hanSimplified`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hanSimplified"))]
    pub fn han_simplified(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.hanTraditional`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hanTraditional"))]
    pub fn han_traditional(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.hebrew`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hebrew"))]
    pub fn hebrew(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.hiragana`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "hiragana"))]
    pub fn hiragana(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.japanese`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "japanese"))]
    pub fn japanese(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.kannada`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "kannada"))]
    pub fn kannada(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.katakana`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "katakana"))]
    pub fn katakana(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.khmer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "khmer"))]
    pub fn khmer(platform: Platform) -> LocaleScript {
        platform.never()
    }

    /// `Foundation.Locale.Script.korean`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "korean"))]
    pub fn korean(platform: Platform) -> LocaleScript {
        platform.never()
    }
}
