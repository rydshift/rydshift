// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl Calendar {
    /// `Foundation.Calendar.standaloneQuarterSymbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "standaloneQuarterSymbols"))]
    pub fn standalone_quarter_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.Calendar.shortStandaloneQuarterSymbols`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "shortStandaloneQuarterSymbols")
    )]
    pub fn short_standalone_quarter_symbols(&self) -> Vec<String> {
        match self.absent {}
    }

    /// `Foundation.Calendar.amSymbol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "amSymbol"))]
    pub fn am_symbol(&self) -> String {
        match self.absent {}
    }

    /// `Foundation.Calendar.pmSymbol`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pmSymbol"))]
    pub fn pm_symbol(&self) -> String {
        match self.absent {}
    }
}

/// `Foundation.CharacterSet`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "Foundation.CharacterSet"))]
pub struct CharacterSet {
    pub(crate) absent: Absent,
}

impl Clone for CharacterSet {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl CharacterSet {
    /// `Foundation.CharacterSet.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.CharacterSet.init(charactersIn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(charactersIn:)"))]
    pub fn with_characters_in(platform: Platform, string: &str) -> CharacterSet {
        let _ = string;
        platform.never()
    }

    /// `Foundation.CharacterSet.init(bitmapRepresentation:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(bitmapRepresentation:)"))]
    pub fn with_bitmap_representation(platform: Platform, data: &[u8]) -> CharacterSet {
        let _ = data;
        platform.never()
    }

    /// `Foundation.CharacterSet.init(contentsOfFile:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(contentsOfFile:)"))]
    pub fn with_contents_of_file(platform: Platform, file: &str) -> Option<CharacterSet> {
        let _ = file;
        platform.never()
    }

    /// `Foundation.CharacterSet.controlCharacters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "controlCharacters"))]
    pub fn control_characters(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.CharacterSet.whitespaces`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "whitespaces"))]
    pub fn whitespaces(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.CharacterSet.whitespacesAndNewlines`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "whitespacesAndNewlines")
    )]
    pub fn whitespaces_and_newlines(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.CharacterSet.decimalDigits`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "decimalDigits"))]
    pub fn decimal_digits(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.CharacterSet.letters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "letters"))]
    pub fn letters(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.CharacterSet.lowercaseLetters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "lowercaseLetters"))]
    pub fn lowercase_letters(platform: Platform) -> CharacterSet {
        platform.never()
    }
}

impl CharacterSet {
    /// `Foundation.CharacterSet.uppercaseLetters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "uppercaseLetters"))]
    pub fn uppercase_letters(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.CharacterSet.nonBaseCharacters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "nonBaseCharacters"))]
    pub fn non_base_characters(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.CharacterSet.alphanumerics`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "alphanumerics"))]
    pub fn alphanumerics(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.CharacterSet.decomposables`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "decomposables"))]
    pub fn decomposables(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.CharacterSet.illegalCharacters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "illegalCharacters"))]
    pub fn illegal_characters(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.CharacterSet.punctuationCharacters`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "punctuationCharacters")
    )]
    pub fn punctuation_characters(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.CharacterSet.capitalizedLetters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "capitalizedLetters"))]
    pub fn capitalized_letters(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.CharacterSet.symbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "symbols"))]
    pub fn symbols(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.CharacterSet.newlines`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "newlines"))]
    pub fn newlines(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.CharacterSet.urlUserAllowed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "urlUserAllowed"))]
    pub fn url_user_allowed(platform: Platform) -> CharacterSet {
        platform.never()
    }
}
