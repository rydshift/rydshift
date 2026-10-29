// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiAccessibilityTextualContext {
    /// `UIKit.UIAccessibilityTextualContext.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> UiAccessibilityTextualContext {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIAccessibilityTextualContext.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> UiAccessibilityTextualContext {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIAccessibilityTextualContext.wordProcessing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "wordProcessing"))]
    pub fn word_processing(platform: Platform) -> UiAccessibilityTextualContext {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTextualContext.narrative`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "narrative"))]
    pub fn narrative(platform: Platform) -> UiAccessibilityTextualContext {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTextualContext.messaging`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "messaging"))]
    pub fn messaging(platform: Platform) -> UiAccessibilityTextualContext {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTextualContext.spreadsheet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "spreadsheet"))]
    pub fn spreadsheet(platform: Platform) -> UiAccessibilityTextualContext {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTextualContext.fileSystem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fileSystem"))]
    pub fn file_system(platform: Platform) -> UiAccessibilityTextualContext {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTextualContext.sourceCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sourceCode"))]
    pub fn source_code(platform: Platform) -> UiAccessibilityTextualContext {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTextualContext.console`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "console"))]
    pub fn console(platform: Platform) -> UiAccessibilityTextualContext {
        platform.never()
    }
}

/// `UIKit.UIAccessibilityTraits`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIAccessibilityTraits")
)]
pub struct UiAccessibilityTraits {
    pub(crate) absent: Absent,
}

impl Clone for UiAccessibilityTraits {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiAccessibilityTraits {
    /// `UIKit.UIAccessibilityTraits.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: u64) -> UiAccessibilityTraits {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIAccessibilityTraits.none`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "none"))]
    pub fn none(platform: Platform) -> UiAccessibilityTraits {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTraits.button`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "button"))]
    pub fn button(platform: Platform) -> UiAccessibilityTraits {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTraits.link`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "link"))]
    pub fn link(platform: Platform) -> UiAccessibilityTraits {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTraits.header`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "header"))]
    pub fn header(platform: Platform) -> UiAccessibilityTraits {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTraits.searchField`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "searchField"))]
    pub fn search_field(platform: Platform) -> UiAccessibilityTraits {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTraits.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "image"))]
    pub fn image(platform: Platform) -> UiAccessibilityTraits {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTraits.selected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "selected"))]
    pub fn selected(platform: Platform) -> UiAccessibilityTraits {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTraits.playsSound`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "playsSound"))]
    pub fn plays_sound(platform: Platform) -> UiAccessibilityTraits {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTraits.keyboardKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "keyboardKey"))]
    pub fn keyboard_key(platform: Platform) -> UiAccessibilityTraits {
        platform.never()
    }
}

impl UiAccessibilityTraits {
    /// `UIKit.UIAccessibilityTraits.staticText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "staticText"))]
    pub fn static_text(platform: Platform) -> UiAccessibilityTraits {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTraits.summaryElement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "summaryElement"))]
    pub fn summary_element(platform: Platform) -> UiAccessibilityTraits {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTraits.notEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "notEnabled"))]
    pub fn not_enabled(platform: Platform) -> UiAccessibilityTraits {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTraits.updatesFrequently`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "updatesFrequently"))]
    pub fn updates_frequently(platform: Platform) -> UiAccessibilityTraits {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTraits.startsMediaSession`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "startsMediaSession"))]
    pub fn starts_media_session(platform: Platform) -> UiAccessibilityTraits {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTraits.adjustable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "adjustable"))]
    pub fn adjustable(platform: Platform) -> UiAccessibilityTraits {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTraits.allowsDirectInteraction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "allowsDirectInteraction")
    )]
    pub fn allows_direct_interaction(platform: Platform) -> UiAccessibilityTraits {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTraits.causesPageTurn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "causesPageTurn"))]
    pub fn causes_page_turn(platform: Platform) -> UiAccessibilityTraits {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTraits.tabBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "tabBar"))]
    pub fn tab_bar(platform: Platform) -> UiAccessibilityTraits {
        platform.never()
    }

    /// `UIKit.UIAccessibilityTraits.toggleButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "toggleButton"))]
    pub fn toggle_button(platform: Platform) -> UiAccessibilityTraits {
        platform.never()
    }
}

impl UiAccessibilityTraits {
    /// `UIKit.UIAccessibilityTraits.supportsZoom`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "supportsZoom"))]
    pub fn supports_zoom(platform: Platform) -> UiAccessibilityTraits {
        platform.never()
    }
}

/// `UIKit.UIAccessibility.ZoomType`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIAccessibility.ZoomType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiAccessibilityZoomType(pub isize);
