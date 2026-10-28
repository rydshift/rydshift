// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl CharacterSet {
    /// `Foundation.CharacterSet.urlPasswordAllowed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "urlPasswordAllowed"))]
    pub fn url_password_allowed(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.CharacterSet.urlHostAllowed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "urlHostAllowed"))]
    pub fn url_host_allowed(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.CharacterSet.urlPathAllowed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "urlPathAllowed"))]
    pub fn url_path_allowed(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.CharacterSet.urlQueryAllowed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "urlQueryAllowed"))]
    pub fn url_query_allowed(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.CharacterSet.urlFragmentAllowed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "urlFragmentAllowed"))]
    pub fn url_fragment_allowed(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.CharacterSet.bitmapRepresentation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bitmapRepresentation"))]
    pub fn bitmap_representation(&self) -> Vec<u8> {
        match self.absent {}
    }

    /// `Foundation.CharacterSet.inverted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inverted"))]
    pub fn inverted(&self) -> CharacterSet {
        match self.absent {}
    }

    /// `Foundation.CharacterSet.hasMember(inPlane:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "hasMember(inPlane:)"))]
    pub fn has_member(&self, plane: u8) -> bool {
        let _ = plane;
        match self.absent {}
    }

    /// `Foundation.CharacterSet.insert(charactersIn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insert(charactersIn:)"))]
    pub fn insert(&mut self, string: &str) {
        let _ = string;
        match self.absent {}
    }

    /// `Foundation.CharacterSet.remove(charactersIn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "remove(charactersIn:)"))]
    pub fn remove(&mut self, string: &str) {
        let _ = string;
        match self.absent {}
    }
}
