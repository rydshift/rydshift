// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTypesetter {
    /// `AppKit.NSTypesetter.setNotShownAttribute(_:forGlyphRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setNotShownAttribute(_:forGlyphRange:)")
    )]
    pub fn set_not_shown_attribute(&self, flag: bool, glyph_range: NsRange) {
        let _ = (flag, glyph_range);
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.setDrawsOutsideLineFragment(_:forGlyphRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setDrawsOutsideLineFragment(_:forGlyphRange:)")
    )]
    pub fn set_draws_outside_line_fragment(&self, flag: bool, glyph_range: NsRange) {
        let _ = (flag, glyph_range);
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.setAttachmentSize(_:forGlyphRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAttachmentSize(_:forGlyphRange:)")
    )]
    pub fn set_attachment_size(&self, attachment_size: CgSize, glyph_range: NsRange) {
        let _ = (attachment_size, glyph_range);
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.actionForControlCharacter(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "actionForControlCharacter(at:)")
    )]
    pub fn action_for_control_character(
        &self,
        char_index: isize,
    ) -> NsTypesetterControlCharacterAction {
        let _ = char_index;
        match self.absent {}
    }

    /// `AppKit.NSTypesetter.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTypesetter {
        platform.never()
    }
}

/// `AppKit.NSTypesetterControlCharacterAction`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSTypesetterControlCharacterAction")
)]
pub struct NsTypesetterControlCharacterAction {
    pub(crate) absent: Absent,
}

impl Clone for NsTypesetterControlCharacterAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTypesetterControlCharacterAction {
    /// `AppKit.NSTypesetterControlCharacterAction.zeroAdvancementAction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "zeroAdvancementAction")
    )]
    pub fn zero_advancement_action(platform: Platform) -> NsTypesetterControlCharacterAction {
        platform.never()
    }

    /// `AppKit.NSTypesetterControlCharacterAction.whitespaceAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "whitespaceAction"))]
    pub fn whitespace_action(platform: Platform) -> NsTypesetterControlCharacterAction {
        platform.never()
    }

    /// `AppKit.NSTypesetterControlCharacterAction.horizontalTabAction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "horizontalTabAction")
    )]
    pub fn horizontal_tab_action(platform: Platform) -> NsTypesetterControlCharacterAction {
        platform.never()
    }

    /// `AppKit.NSTypesetterControlCharacterAction.lineBreakAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "lineBreakAction"))]
    pub fn line_break_action(platform: Platform) -> NsTypesetterControlCharacterAction {
        platform.never()
    }

    /// `AppKit.NSTypesetterControlCharacterAction.paragraphBreakAction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "paragraphBreakAction")
    )]
    pub fn paragraph_break_action(platform: Platform) -> NsTypesetterControlCharacterAction {
        platform.never()
    }

    /// `AppKit.NSTypesetterControlCharacterAction.containerBreakAction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "containerBreakAction")
    )]
    pub fn container_break_action(platform: Platform) -> NsTypesetterControlCharacterAction {
        platform.never()
    }
}

/// `AppKit.NSUnderlineStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "AppKit.NSUnderlineStyle"))]
pub struct NsUnderlineStyle {
    pub(crate) absent: Absent,
}

impl Clone for NsUnderlineStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsUnderlineStyle {
    /// `AppKit.NSUnderlineStyle.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: isize) -> NsUnderlineStyle {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSUnderlineStyle.single`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "single"))]
    pub fn single(platform: Platform) -> NsUnderlineStyle {
        platform.never()
    }

    /// `AppKit.NSUnderlineStyle.thick`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "thick"))]
    pub fn thick(platform: Platform) -> NsUnderlineStyle {
        platform.never()
    }

    /// `AppKit.NSUnderlineStyle.double`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "double"))]
    pub fn double(platform: Platform) -> NsUnderlineStyle {
        platform.never()
    }

    /// `AppKit.NSUnderlineStyle.patternDot`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "patternDot"))]
    pub fn pattern_dot(platform: Platform) -> NsUnderlineStyle {
        platform.never()
    }

    /// `AppKit.NSUnderlineStyle.patternDash`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "patternDash"))]
    pub fn pattern_dash(platform: Platform) -> NsUnderlineStyle {
        platform.never()
    }

    /// `AppKit.NSUnderlineStyle.patternDashDot`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "patternDashDot"))]
    pub fn pattern_dash_dot(platform: Platform) -> NsUnderlineStyle {
        platform.never()
    }

    /// `AppKit.NSUnderlineStyle.patternDashDotDot`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "patternDashDotDot"))]
    pub fn pattern_dash_dot_dot(platform: Platform) -> NsUnderlineStyle {
        platform.never()
    }

    /// `AppKit.NSUnderlineStyle.byWord`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "byWord"))]
    pub fn by_word(platform: Platform) -> NsUnderlineStyle {
        platform.never()
    }
}

/// `AppKit.NSUserDefaultsController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSUserDefaultsController")
)]
pub struct NsUserDefaultsController {
    pub(crate) absent: Absent,
}

impl Clone for NsUserDefaultsController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsUserDefaultsController {
    /// The value as a `AppKit.NSController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_controller(&self) -> NsController {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSUserDefaultsController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsUserDefaultsController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsUserDefaultsController) -> bool {
        let _ = other;
        match self.absent {}
    }
}
