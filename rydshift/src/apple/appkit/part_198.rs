// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsFontPanelModeMask {
    /// `AppKit.NSFontPanel.ModeMask.face`.
    pub const FACE: NsFontPanelModeMask = NsFontPanelModeMask(1);

    /// `AppKit.NSFontPanel.ModeMask.size`.
    pub const SIZE: NsFontPanelModeMask = NsFontPanelModeMask(2);

    /// `AppKit.NSFontPanel.ModeMask.collection`.
    pub const COLLECTION: NsFontPanelModeMask = NsFontPanelModeMask(4);

    /// `AppKit.NSFontPanel.ModeMask.underlineEffect`.
    pub const UNDERLINE_EFFECT: NsFontPanelModeMask = NsFontPanelModeMask(256);

    /// `AppKit.NSFontPanel.ModeMask.strikethroughEffect`.
    pub const STRIKETHROUGH_EFFECT: NsFontPanelModeMask = NsFontPanelModeMask(512);

    /// `AppKit.NSFontPanel.ModeMask.textColorEffect`.
    pub const TEXT_COLOR_EFFECT: NsFontPanelModeMask = NsFontPanelModeMask(1024);

    /// `AppKit.NSFontPanel.ModeMask.documentColorEffect`.
    pub const DOCUMENT_COLOR_EFFECT: NsFontPanelModeMask = NsFontPanelModeMask(2048);

    /// `AppKit.NSFontPanel.ModeMask.shadowEffect`.
    pub const SHADOW_EFFECT: NsFontPanelModeMask = NsFontPanelModeMask(4096);

    /// `AppKit.NSFontPanel.ModeMask.allEffects`.
    pub const ALL_EFFECTS: NsFontPanelModeMask = NsFontPanelModeMask(1048320);

    /// `AppKit.NSFontPanel.ModeMask.standardModes`.
    pub const STANDARD_MODES: NsFontPanelModeMask = NsFontPanelModeMask(65535);

    /// `AppKit.NSFontPanel.ModeMask.allModes`.
    pub const ALL_MODES: NsFontPanelModeMask = NsFontPanelModeMask(4294967295);
}

/// `AppKit.NSFontRenderingMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSFontRenderingMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsFontRenderingMode(pub usize);

impl NsFontRenderingMode {
    /// `AppKit.NSFontRenderingMode.defaultRenderingMode`.
    pub const DEFAULT_RENDERING_MODE: NsFontRenderingMode = NsFontRenderingMode(0);

    /// `AppKit.NSFontRenderingMode.antialiasedRenderingMode`.
    pub const ANTIALIASED_RENDERING_MODE: NsFontRenderingMode = NsFontRenderingMode(1);

    /// `AppKit.NSFontRenderingMode.integerAdvancementsRenderingMode`.
    pub const INTEGER_ADVANCEMENTS_RENDERING_MODE: NsFontRenderingMode = NsFontRenderingMode(2);

    /// `AppKit.NSFontRenderingMode.antialiasedIntegerAdvancementsRenderingMode`.
    pub const ANTIALIASED_INTEGER_ADVANCEMENTS_RENDERING_MODE: NsFontRenderingMode =
        NsFontRenderingMode(3);
}

/// `AppKit.NSFont.TextStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "AppKit.NSFont.TextStyle"))]
pub struct NsFontTextStyle {
    pub(crate) absent: Absent,
}

impl Clone for NsFontTextStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFontTextStyle {
    /// `AppKit.NSFont.TextStyle.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsFontTextStyle {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSFont.TextStyle.largeTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "largeTitle"))]
    pub fn large_title(platform: Platform) -> NsFontTextStyle {
        platform.never()
    }

    /// `AppKit.NSFont.TextStyle.title1`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "title1"))]
    pub fn title1(platform: Platform) -> NsFontTextStyle {
        platform.never()
    }

    /// `AppKit.NSFont.TextStyle.title2`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "title2"))]
    pub fn title2(platform: Platform) -> NsFontTextStyle {
        platform.never()
    }

    /// `AppKit.NSFont.TextStyle.title3`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "title3"))]
    pub fn title3(platform: Platform) -> NsFontTextStyle {
        platform.never()
    }

    /// `AppKit.NSFont.TextStyle.headline`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "headline"))]
    pub fn headline(platform: Platform) -> NsFontTextStyle {
        platform.never()
    }

    /// `AppKit.NSFont.TextStyle.subheadline`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "subheadline"))]
    pub fn subheadline(platform: Platform) -> NsFontTextStyle {
        platform.never()
    }

    /// `AppKit.NSFont.TextStyle.body`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "body"))]
    pub fn body(platform: Platform) -> NsFontTextStyle {
        platform.never()
    }

    /// `AppKit.NSFont.TextStyle.callout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "callout"))]
    pub fn callout(platform: Platform) -> NsFontTextStyle {
        platform.never()
    }

    /// `AppKit.NSFont.TextStyle.footnote`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "footnote"))]
    pub fn footnote(platform: Platform) -> NsFontTextStyle {
        platform.never()
    }
}

impl NsFontTextStyle {
    /// `AppKit.NSFont.TextStyle.caption1`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "caption1"))]
    pub fn caption1(platform: Platform) -> NsFontTextStyle {
        platform.never()
    }

    /// `AppKit.NSFont.TextStyle.caption2`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "caption2"))]
    pub fn caption2(platform: Platform) -> NsFontTextStyle {
        platform.never()
    }
}

/// `AppKit.NSFont.TextStyleOptionKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSFont.TextStyleOptionKey")
)]
pub struct NsFontTextStyleOptionKey {
    pub(crate) absent: Absent,
}

impl Clone for NsFontTextStyleOptionKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsFontTextStyleOptionKey {
    /// `AppKit.NSFont.TextStyleOptionKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsFontTextStyleOptionKey {
        let _ = raw_value;
        platform.never()
    }
}

/// `AppKit.NSFontTraitMask`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSFontTraitMask", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsFontTraitMask(pub usize);

impl std::ops::BitOr for NsFontTraitMask {
    type Output = NsFontTraitMask;

    fn bitor(self, other: NsFontTraitMask) -> NsFontTraitMask {
        NsFontTraitMask(self.0 | other.0)
    }
}
