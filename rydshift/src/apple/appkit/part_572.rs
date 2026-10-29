// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsWritingDirection {
    /// `AppKit.NSWritingDirection.natural`.
    pub const NATURAL: NsWritingDirection = NsWritingDirection(-1);

    /// `AppKit.NSWritingDirection.leftToRight`.
    pub const LEFT_TO_RIGHT: NsWritingDirection = NsWritingDirection(0);

    /// `AppKit.NSWritingDirection.rightToLeft`.
    pub const RIGHT_TO_LEFT: NsWritingDirection = NsWritingDirection(1);
}

/// `AppKit.NSWritingDirectionFormatType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSWritingDirectionFormatType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsWritingDirectionFormatType(pub isize);

impl NsWritingDirectionFormatType {
    /// `AppKit.NSWritingDirectionFormatType.embedding`.
    pub const EMBEDDING: NsWritingDirectionFormatType = NsWritingDirectionFormatType(0);

    /// `AppKit.NSWritingDirectionFormatType.override`.
    pub const OVERRIDE: NsWritingDirectionFormatType = NsWritingDirectionFormatType(2);
}

/// `AppKit.NSWritingToolsBehavior`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSWritingToolsBehavior"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsWritingToolsBehavior(pub isize);

impl NsWritingToolsBehavior {
    /// `AppKit.NSWritingToolsBehavior.none`.
    pub const NONE: NsWritingToolsBehavior = NsWritingToolsBehavior(-1);

    /// `AppKit.NSWritingToolsBehavior.default`.
    pub const DEFAULT: NsWritingToolsBehavior = NsWritingToolsBehavior(0);

    /// `AppKit.NSWritingToolsBehavior.complete`.
    pub const COMPLETE: NsWritingToolsBehavior = NsWritingToolsBehavior(1);

    /// `AppKit.NSWritingToolsBehavior.limited`.
    pub const LIMITED: NsWritingToolsBehavior = NsWritingToolsBehavior(2);
}

/// `AppKit.NSWritingToolsResultOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSWritingToolsResultOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsWritingToolsResultOptions(pub usize);

impl std::ops::BitOr for NsWritingToolsResultOptions {
    type Output = NsWritingToolsResultOptions;

    fn bitor(self, other: NsWritingToolsResultOptions) -> NsWritingToolsResultOptions {
        NsWritingToolsResultOptions(self.0 | other.0)
    }
}

impl NsWritingToolsResultOptions {
    /// `AppKit.NSWritingToolsResultOptions.plainText`.
    pub const PLAIN_TEXT: NsWritingToolsResultOptions = NsWritingToolsResultOptions(1);

    /// `AppKit.NSWritingToolsResultOptions.richText`.
    pub const RICH_TEXT: NsWritingToolsResultOptions = NsWritingToolsResultOptions(2);

    /// `AppKit.NSWritingToolsResultOptions.list`.
    pub const LIST: NsWritingToolsResultOptions = NsWritingToolsResultOptions(4);

    /// `AppKit.NSWritingToolsResultOptions.table`.
    pub const TABLE: NsWritingToolsResultOptions = NsWritingToolsResultOptions(8);

    /// `AppKit.NSWritingToolsResultOptions.presentationIntent`.
    pub const PRESENTATION_INTENT: NsWritingToolsResultOptions = NsWritingToolsResultOptions(16);
}

/// `AppKit.NSATSTypesetter`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSATSTypesetter"))]
pub struct NsatsTypesetter {
    pub(crate) absent: Absent,
}

impl Clone for NsatsTypesetter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsatsTypesetter {
    /// The value as a `AppKit.NSTypesetter`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_typesetter(&self) -> NsTypesetter {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSATSTypesetter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsatsTypesetter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsatsTypesetter) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsatsTypesetter {
    /// `AppKit.NSATSTypesetter.shared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shared"))]
    pub fn shared(platform: Platform) -> NsatsTypesetter {
        platform.never()
    }

    /// `AppKit.NSATSTypesetter.usesFontLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesFontLeading"))]
    pub fn uses_font_leading(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSATSTypesetter.usesFontLeading`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesFontLeading", set))]
    pub fn set_uses_font_leading(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSATSTypesetter.typesetterBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "typesetterBehavior"))]
    pub fn typesetter_behavior(&self) -> NsLayoutManagerTypesetterBehavior {
        match self.absent {}
    }

    /// Sets `AppKit.NSATSTypesetter.typesetterBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "typesetterBehavior", set))]
    pub fn set_typesetter_behavior(&self, value: NsLayoutManagerTypesetterBehavior) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSATSTypesetter.hyphenationFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hyphenationFactor"))]
    pub fn hyphenation_factor(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `AppKit.NSATSTypesetter.hyphenationFactor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hyphenationFactor", set))]
    pub fn set_hyphenation_factor(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSATSTypesetter.lineFragmentPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineFragmentPadding"))]
    pub fn line_fragment_padding(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSATSTypesetter.lineFragmentPadding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineFragmentPadding", set))]
    pub fn set_line_fragment_padding(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSATSTypesetter.substituteFont(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "substituteFont(for:)"))]
    pub fn substitute_font(&self, original_font: &NsFont) -> NsFont {
        let _ = original_font;
        match self.absent {}
    }
}
