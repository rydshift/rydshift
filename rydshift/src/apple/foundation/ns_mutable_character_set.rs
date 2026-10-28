// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.NSMutableCharacterSet`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "Foundation.NSMutableCharacterSet")
)]
pub struct NsMutableCharacterSet {
    pub(crate) absent: Absent,
}

impl Clone for NsMutableCharacterSet {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMutableCharacterSet {
    /// The value as a `Foundation.NSCharacterSet`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_character_set(&self) -> NsCharacterSet {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSMutableCharacterSet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMutableCharacterSet> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMutableCharacterSet) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsMutableCharacterSet {
    /// `Foundation.NSMutableCharacterSet.addCharacters(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addCharacters(in:)"))]
    pub fn add_characters_in_ns_range(&self, a_range: NsRange) {
        let _ = a_range;
        match self.absent {}
    }

    /// `Foundation.NSMutableCharacterSet.removeCharacters(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeCharacters(in:)"))]
    pub fn remove_characters_in_ns_range(&self, a_range: NsRange) {
        let _ = a_range;
        match self.absent {}
    }

    /// `Foundation.NSMutableCharacterSet.addCharacters(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addCharacters(in:)"))]
    pub fn add_characters_in_str(&self, a_string: &str) {
        let _ = a_string;
        match self.absent {}
    }

    /// `Foundation.NSMutableCharacterSet.removeCharacters(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeCharacters(in:)"))]
    pub fn remove_characters_in_str(&self, a_string: &str) {
        let _ = a_string;
        match self.absent {}
    }

    /// `Foundation.NSMutableCharacterSet.formUnion(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formUnion(with:)"))]
    pub fn form_union(&self, other_set: &CharacterSet) {
        let _ = other_set;
        match self.absent {}
    }

    /// `Foundation.NSMutableCharacterSet.formIntersection(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formIntersection(with:)"))]
    pub fn form_intersection(&self, other_set: &CharacterSet) {
        let _ = other_set;
        match self.absent {}
    }

    /// `Foundation.NSMutableCharacterSet.invert()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "invert()"))]
    pub fn invert(&self) {
        match self.absent {}
    }

    /// `Foundation.NSMutableCharacterSet.control()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "control()"))]
    pub fn control(platform: Platform) -> NsMutableCharacterSet {
        platform.never()
    }

    /// `Foundation.NSMutableCharacterSet.whitespace()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "whitespace()"))]
    pub fn whitespace(platform: Platform) -> NsMutableCharacterSet {
        platform.never()
    }

    /// `Foundation.NSMutableCharacterSet.whitespaceAndNewline()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "whitespaceAndNewline()")
    )]
    pub fn whitespace_and_newline(platform: Platform) -> NsMutableCharacterSet {
        platform.never()
    }
}

impl NsMutableCharacterSet {
    /// `Foundation.NSMutableCharacterSet.decimalDigit()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "decimalDigit()"))]
    pub fn decimal_digit(platform: Platform) -> NsMutableCharacterSet {
        platform.never()
    }

    /// `Foundation.NSMutableCharacterSet.letter()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "letter()"))]
    pub fn letter(platform: Platform) -> NsMutableCharacterSet {
        platform.never()
    }

    /// `Foundation.NSMutableCharacterSet.lowercaseLetter()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "lowercaseLetter()"))]
    pub fn lowercase_letter(platform: Platform) -> NsMutableCharacterSet {
        platform.never()
    }

    /// `Foundation.NSMutableCharacterSet.uppercaseLetter()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "uppercaseLetter()"))]
    pub fn uppercase_letter(platform: Platform) -> NsMutableCharacterSet {
        platform.never()
    }

    /// `Foundation.NSMutableCharacterSet.nonBase()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "nonBase()"))]
    pub fn non_base(platform: Platform) -> NsMutableCharacterSet {
        platform.never()
    }

    /// `Foundation.NSMutableCharacterSet.alphanumeric()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "alphanumeric()"))]
    pub fn alphanumeric(platform: Platform) -> NsMutableCharacterSet {
        platform.never()
    }

    /// `Foundation.NSMutableCharacterSet.decomposable()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "decomposable()"))]
    pub fn decomposable(platform: Platform) -> NsMutableCharacterSet {
        platform.never()
    }

    /// `Foundation.NSMutableCharacterSet.illegal()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "illegal()"))]
    pub fn illegal(platform: Platform) -> NsMutableCharacterSet {
        platform.never()
    }

    /// `Foundation.NSMutableCharacterSet.punctuation()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "punctuation()"))]
    pub fn punctuation(platform: Platform) -> NsMutableCharacterSet {
        platform.never()
    }

    /// `Foundation.NSMutableCharacterSet.capitalizedLetter()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "capitalizedLetter()"))]
    pub fn capitalized_letter(platform: Platform) -> NsMutableCharacterSet {
        platform.never()
    }
}
