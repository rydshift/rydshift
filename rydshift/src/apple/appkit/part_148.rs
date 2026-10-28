// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsFontPanelModeMask {
    /// `AppKit.NSFontPanel.ModeMask.face`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "face", main_actor))]
    pub fn face(main: MainThread) -> NsFontPanelModeMask {
        main.never()
    }

    /// `AppKit.NSFontPanel.ModeMask.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "size", main_actor))]
    pub fn size(main: MainThread) -> NsFontPanelModeMask {
        main.never()
    }

    /// `AppKit.NSFontPanel.ModeMask.collection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "collection", main_actor)
    )]
    pub fn collection(main: MainThread) -> NsFontPanelModeMask {
        main.never()
    }

    /// `AppKit.NSFontPanel.ModeMask.underlineEffect`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "underlineEffect", main_actor)
    )]
    pub fn underline_effect(main: MainThread) -> NsFontPanelModeMask {
        main.never()
    }

    /// `AppKit.NSFontPanel.ModeMask.strikethroughEffect`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "strikethroughEffect", main_actor)
    )]
    pub fn strikethrough_effect(main: MainThread) -> NsFontPanelModeMask {
        main.never()
    }

    /// `AppKit.NSFontPanel.ModeMask.textColorEffect`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textColorEffect", main_actor)
    )]
    pub fn text_color_effect(main: MainThread) -> NsFontPanelModeMask {
        main.never()
    }

    /// `AppKit.NSFontPanel.ModeMask.documentColorEffect`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "documentColorEffect", main_actor)
    )]
    pub fn document_color_effect(main: MainThread) -> NsFontPanelModeMask {
        main.never()
    }

    /// `AppKit.NSFontPanel.ModeMask.shadowEffect`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "shadowEffect", main_actor)
    )]
    pub fn shadow_effect(main: MainThread) -> NsFontPanelModeMask {
        main.never()
    }

    /// `AppKit.NSFontPanel.ModeMask.allEffects`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "allEffects", main_actor)
    )]
    pub fn all_effects(main: MainThread) -> NsFontPanelModeMask {
        main.never()
    }

    /// `AppKit.NSFontPanel.ModeMask.standardModes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "standardModes", main_actor)
    )]
    pub fn standard_modes(main: MainThread) -> NsFontPanelModeMask {
        main.never()
    }
}

impl NsFontPanelModeMask {
    /// `AppKit.NSFontPanel.ModeMask.allModes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "allModes", main_actor)
    )]
    pub fn all_modes(main: MainThread) -> NsFontPanelModeMask {
        main.never()
    }
}

/// `AppKit.NSFontRenderingMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSFontRenderingMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsFontRenderingMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "defaultRenderingMode"))]
    DefaultRenderingMode,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "antialiasedRenderingMode"))]
    AntialiasedRenderingMode,
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(case = "integerAdvancementsRenderingMode")
    )]
    IntegerAdvancementsRenderingMode,
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(case = "antialiasedIntegerAdvancementsRenderingMode")
    )]
    AntialiasedIntegerAdvancementsRenderingMode,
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
