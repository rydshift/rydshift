// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsParagraphStyle {
    /// `AppKit.NSParagraphStyle.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsParagraphStyle> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSParagraphStyle.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment"))]
    pub fn alignment(&self) -> NsTextAlignment {
        match self.absent {}
    }

    /// `AppKit.NSParagraphStyle.tighteningFactorForTruncation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "tighteningFactorForTruncation")
    )]
    pub fn tightening_factor_for_truncation(&self) -> f32 {
        match self.absent {}
    }

    /// `AppKit.NSParagraphStyle.textBlocks`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textBlocks"))]
    pub fn text_blocks(&self) -> Vec<NsTextBlock> {
        match self.absent {}
    }

    /// `AppKit.NSParagraphStyle.headerLevel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "headerLevel"))]
    pub fn header_level(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSParagraphStyle.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsParagraphStyle {
        platform.never()
    }

    /// `AppKit.NSParagraphStyle.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSParagraphStyle.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `AppKit.NSParagraphStyle.LineBreakStrategy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSParagraphStyle.LineBreakStrategy", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsParagraphStyleLineBreakStrategy(pub usize);

impl std::ops::BitOr for NsParagraphStyleLineBreakStrategy {
    type Output = NsParagraphStyleLineBreakStrategy;

    fn bitor(self, other: NsParagraphStyleLineBreakStrategy) -> NsParagraphStyleLineBreakStrategy {
        NsParagraphStyleLineBreakStrategy(self.0 | other.0)
    }
}

impl NsParagraphStyleLineBreakStrategy {
    /// `AppKit.NSParagraphStyle.LineBreakStrategy.pushOut`.
    pub const PUSH_OUT: NsParagraphStyleLineBreakStrategy = NsParagraphStyleLineBreakStrategy(1);

    /// `AppKit.NSParagraphStyle.LineBreakStrategy.hangulWordPriority`.
    pub const HANGUL_WORD_PRIORITY: NsParagraphStyleLineBreakStrategy =
        NsParagraphStyleLineBreakStrategy(2);

    /// `AppKit.NSParagraphStyle.LineBreakStrategy.standard`.
    pub const STANDARD: NsParagraphStyleLineBreakStrategy =
        NsParagraphStyleLineBreakStrategy(65535);
}

/// `AppKit.NSParagraphStyle.TextTabType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSParagraphStyle.TextTabType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsParagraphStyleTextTabType(pub usize);

impl NsParagraphStyleTextTabType {
    /// `AppKit.NSParagraphStyle.TextTabType.leftTabStopType`.
    pub const LEFT_TAB_STOP_TYPE: NsParagraphStyleTextTabType = NsParagraphStyleTextTabType(0);

    /// `AppKit.NSParagraphStyle.TextTabType.rightTabStopType`.
    pub const RIGHT_TAB_STOP_TYPE: NsParagraphStyleTextTabType = NsParagraphStyleTextTabType(1);

    /// `AppKit.NSParagraphStyle.TextTabType.centerTabStopType`.
    pub const CENTER_TAB_STOP_TYPE: NsParagraphStyleTextTabType = NsParagraphStyleTextTabType(2);

    /// `AppKit.NSParagraphStyle.TextTabType.decimalTabStopType`.
    pub const DECIMAL_TAB_STOP_TYPE: NsParagraphStyleTextTabType = NsParagraphStyleTextTabType(3);
}

/// `AppKit.NSPasteboard`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSPasteboard"))]
pub struct NsPasteboard {
    pub(crate) absent: Absent,
}

impl Clone for NsPasteboard {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPasteboard {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSPasteboard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPasteboard> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPasteboard) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsPasteboard {
    /// `AppKit.NSPasteboard.general`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "general"))]
    pub fn general(platform: Platform) -> NsPasteboard {
        platform.never()
    }

    /// `AppKit.NSPasteboard.init(name:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(name:)"))]
    pub fn with_name(platform: Platform, name: &NsPasteboardName) -> NsPasteboard {
        let _ = name;
        platform.never()
    }

    /// `AppKit.NSPasteboard.withUniqueName()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "withUniqueName()"))]
    pub fn with_unique_name(platform: Platform) -> NsPasteboard {
        platform.never()
    }

    /// `AppKit.NSPasteboard.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> NsPasteboardName {
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.changeCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "changeCount"))]
    pub fn change_count(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.releaseGlobally()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "releaseGlobally()"))]
    pub fn release_globally(&self) {
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.prepareForNewContents(with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "prepareForNewContents(with:)")
    )]
    pub fn prepare_for_new_contents(&self, options: NsPasteboardContentsOptions) -> isize {
        let _ = options;
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.clearContents()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "clearContents()"))]
    pub fn clear_contents(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.writeObjects(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "writeObjects(_:)"))]
    pub fn write_objects(&self, objects: &[&AnyNsPasteboardWriting]) -> bool {
        let _ = objects;
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.pasteboardItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pasteboardItems"))]
    pub fn pasteboard_items(&self) -> Option<Vec<NsPasteboardItem>> {
        match self.absent {}
    }
}
