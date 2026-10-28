// Foundation, and `NSObject`, the class its classes descend from.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsMutableCharacterSet {
    /// `Foundation.NSMutableCharacterSet.symbol()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "symbol()"))]
    pub fn symbol(platform: Platform) -> NsMutableCharacterSet {
        platform.never()
    }

    /// `Foundation.NSMutableCharacterSet.newline()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "newline()"))]
    pub fn newline(platform: Platform) -> NsMutableCharacterSet {
        platform.never()
    }

    /// `Foundation.NSMutableCharacterSet.init(range:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(range:)"))]
    pub fn with_range(platform: Platform, a_range: NsRange) -> NsMutableCharacterSet {
        let _ = a_range;
        platform.never()
    }

    /// `Foundation.NSMutableCharacterSet.init(charactersIn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(charactersIn:)"))]
    pub fn with_characters_in(platform: Platform, a_string: &str) -> NsMutableCharacterSet {
        let _ = a_string;
        platform.never()
    }

    /// `Foundation.NSMutableCharacterSet.init(bitmapRepresentation:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(bitmapRepresentation:)"))]
    pub fn with_bitmap_representation(platform: Platform, data: &[u8]) -> NsMutableCharacterSet {
        let _ = data;
        platform.never()
    }

    /// `Foundation.NSMutableCharacterSet.init(contentsOfFile:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(contentsOfFile:)"))]
    pub fn with_contents_of_file(
        platform: Platform,
        f_name: &str,
    ) -> Option<NsMutableCharacterSet> {
        let _ = f_name;
        platform.never()
    }

    /// `Foundation.NSMutableCharacterSet.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> NsMutableCharacterSet {
        let _ = coder;
        platform.never()
    }

    /// `Foundation.NSMutableCharacterSet.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsMutableCharacterSet {
        platform.never()
    }
}

/// `Foundation.NSMutableData`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "Foundation.NSMutableData"))]
pub struct NsMutableData {
    pub(crate) absent: Absent,
}

impl Clone for NsMutableData {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMutableData {
    /// The value as a `Foundation.NSData`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_data(&self) -> NsData {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `Foundation.NSMutableData`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMutableData> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMutableData) -> bool {
        let _ = other;
        match self.absent {}
    }
}
