// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCharacterSet {
    /// `Foundation.NSCharacterSet.letters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "letters"))]
    pub fn letters(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.NSCharacterSet.lowercaseLetters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "lowercaseLetters"))]
    pub fn lowercase_letters(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.NSCharacterSet.uppercaseLetters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "uppercaseLetters"))]
    pub fn uppercase_letters(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.NSCharacterSet.nonBaseCharacters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "nonBaseCharacters"))]
    pub fn non_base_characters(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.NSCharacterSet.alphanumerics`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "alphanumerics"))]
    pub fn alphanumerics(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.NSCharacterSet.decomposables`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "decomposables"))]
    pub fn decomposables(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.NSCharacterSet.illegalCharacters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "illegalCharacters"))]
    pub fn illegal_characters(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.NSCharacterSet.punctuationCharacters`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "punctuationCharacters")
    )]
    pub fn punctuation_characters(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.NSCharacterSet.capitalizedLetters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "capitalizedLetters"))]
    pub fn capitalized_letters(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.NSCharacterSet.symbols`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "symbols"))]
    pub fn symbols(platform: Platform) -> CharacterSet {
        platform.never()
    }
}

impl NsCharacterSet {
    /// `Foundation.NSCharacterSet.newlines`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "newlines"))]
    pub fn newlines(platform: Platform) -> CharacterSet {
        platform.never()
    }

    /// `Foundation.NSCharacterSet.init(range:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(range:)"))]
    pub fn with_range(platform: Platform, a_range: NsRange) -> NsCharacterSet {
        let _ = a_range;
        platform.never()
    }

    /// `Foundation.NSCharacterSet.init(charactersIn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(charactersIn:)"))]
    pub fn with_characters_in(platform: Platform, a_string: &str) -> NsCharacterSet {
        let _ = a_string;
        platform.never()
    }

    /// `Foundation.NSCharacterSet.init(bitmapRepresentation:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(bitmapRepresentation:)"))]
    pub fn with_bitmap_representation(platform: Platform, data: &[u8]) -> NsCharacterSet {
        let _ = data;
        platform.never()
    }

    /// `Foundation.NSCharacterSet.init(contentsOfFile:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(contentsOfFile:)"))]
    pub fn with_contents_of_file(platform: Platform, f_name: &str) -> Option<NsCharacterSet> {
        let _ = f_name;
        platform.never()
    }

    /// `Foundation.NSCharacterSet.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> NsCharacterSet {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSCharacterSet.characterIsMember(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "characterIsMember(_:)"))]
    pub fn character_is_member(&self, a_character: u16) -> bool {
        let _ = a_character;
        match self.absent {}
    }

    /// `Foundation.NSCharacterSet.bitmapRepresentation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bitmapRepresentation"))]
    pub fn bitmap_representation(&self) -> Vec<u8> {
        match self.absent {}
    }

    /// `Foundation.NSCharacterSet.inverted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inverted"))]
    pub fn inverted(&self) -> CharacterSet {
        match self.absent {}
    }

    /// `Foundation.NSCharacterSet.isSuperset(of:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isSuperset(of:)"))]
    pub fn is_superset(&self, the_other_set: &CharacterSet) -> bool {
        let _ = the_other_set;
        match self.absent {}
    }
}

impl NsCharacterSet {
    /// `Foundation.NSCharacterSet.hasMemberInPlane(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "hasMemberInPlane(_:)"))]
    pub fn has_member_in_plane(&self, the_plane: u8) -> bool {
        let _ = the_plane;
        match self.absent {}
    }

    /// `Foundation.NSCharacterSet.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsCharacterSet {
        platform.never()
    }

    /// `Foundation.NSCharacterSet.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `Foundation.NSCharacterSet.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `Foundation.NSClassDescription`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "Foundation.NSClassDescription",
        available = "macOS 15.0, macCatalyst 18.0"
    )
)]
pub struct NsClassDescription {
    pub(crate) absent: Absent,
}

impl Clone for NsClassDescription {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsClassDescription {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSClassDescription`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsClassDescription> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsClassDescription) -> bool {
        let _ = other;
        match self.absent {}
    }
}
