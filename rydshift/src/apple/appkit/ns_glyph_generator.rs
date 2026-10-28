// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSGlyphGenerator`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSGlyphGenerator"))]
pub struct NsGlyphGenerator {
    pub(crate) absent: Absent,
}

impl Clone for NsGlyphGenerator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsGlyphGenerator {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSGlyphGenerator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsGlyphGenerator> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsGlyphGenerator) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsGlyphGenerator {
    /// `AppKit.NSGlyphGenerator.shared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shared"))]
    pub fn shared(platform: Platform) -> NsGlyphGenerator {
        platform.never()
    }

    /// `AppKit.NSGlyphGenerator.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsGlyphGenerator {
        platform.never()
    }
}

/// `AppKit.NSGlyphInfo`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSGlyphInfo"))]
pub struct NsGlyphInfo {
    pub(crate) absent: Absent,
}

impl Clone for NsGlyphInfo {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsGlyphInfo {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSGlyphInfo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsGlyphInfo> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsGlyphInfo) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsGlyphInfo {
    /// `AppKit.NSGlyphInfo.init(cgGlyph:for:baseString:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(cgGlyph:for:baseString:)"))]
    pub fn with_cg_glyph_for_base_string(
        platform: Platform,
        glyph: u16,
        font: &NsFont,
        string: &str,
    ) -> Option<NsGlyphInfo> {
        let _ = (glyph, font, string);
        platform.never()
    }

    /// `AppKit.NSGlyphInfo.glyphID`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "glyphID"))]
    pub fn glyph_id(&self) -> u16 {
        match self.absent {}
    }

    /// `AppKit.NSGlyphInfo.baseString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "baseString"))]
    pub fn base_string(&self) -> String {
        match self.absent {}
    }

    /// `AppKit.NSGlyphInfo.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsGlyphInfo> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSGlyphInfo.init(glyphName:for:baseString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(glyphName:for:baseString:)")
    )]
    pub fn with_glyph_name_for_base_string(
        platform: Platform,
        glyph_name: &str,
        font: &NsFont,
        string: &str,
    ) -> Option<NsGlyphInfo> {
        let _ = (glyph_name, font, string);
        platform.never()
    }

    /// `AppKit.NSGlyphInfo.init(characterIdentifier:collection:baseString:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(characterIdentifier:collection:baseString:)")
    )]
    pub fn with_character_identifier_collection_base_string(
        platform: Platform,
        cid: isize,
        character_collection: NsCharacterCollection,
        string: &str,
    ) -> Option<NsGlyphInfo> {
        let _ = (cid, character_collection, string);
        platform.never()
    }

    /// `AppKit.NSGlyphInfo.glyphName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "glyphName"))]
    pub fn glyph_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSGlyphInfo.characterIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "characterIdentifier"))]
    pub fn character_identifier(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSGlyphInfo.characterCollection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "characterCollection"))]
    pub fn character_collection(&self) -> NsCharacterCollection {
        match self.absent {}
    }

    /// `AppKit.NSGlyphInfo.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsGlyphInfo {
        platform.never()
    }
}

impl NsGlyphInfo {
    /// `AppKit.NSGlyphInfo.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSGlyphInfo.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `AppKit.NSGradient`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSGradient"))]
pub struct NsGradient {
    pub(crate) absent: Absent,
}

impl Clone for NsGradient {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsGradient {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSGradient`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsGradient> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsGradient) -> bool {
        let _ = other;
        match self.absent {}
    }
}
