// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AccessibilityTextContentType {
    /// `SwiftUI.AccessibilityTextContentType.plain`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "plain"))]
    pub fn plain(platform: Platform) -> AccessibilityTextContentType {
        platform.never()
    }

    /// `SwiftUI.AccessibilityTextContentType.console`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "console"))]
    pub fn console(platform: Platform) -> AccessibilityTextContentType {
        platform.never()
    }

    /// `SwiftUI.AccessibilityTextContentType.fileSystem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fileSystem"))]
    pub fn file_system(platform: Platform) -> AccessibilityTextContentType {
        platform.never()
    }

    /// `SwiftUI.AccessibilityTextContentType.messaging`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "messaging"))]
    pub fn messaging(platform: Platform) -> AccessibilityTextContentType {
        platform.never()
    }

    /// `SwiftUI.AccessibilityTextContentType.narrative`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "narrative"))]
    pub fn narrative(platform: Platform) -> AccessibilityTextContentType {
        platform.never()
    }

    /// `SwiftUI.AccessibilityTextContentType.sourceCode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sourceCode"))]
    pub fn source_code(platform: Platform) -> AccessibilityTextContentType {
        platform.never()
    }

    /// `SwiftUI.AccessibilityTextContentType.spreadsheet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "spreadsheet"))]
    pub fn spreadsheet(platform: Platform) -> AccessibilityTextContentType {
        platform.never()
    }

    /// `SwiftUI.AccessibilityTextContentType.wordProcessing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "wordProcessing"))]
    pub fn word_processing(platform: Platform) -> AccessibilityTextContentType {
        platform.never()
    }
}

/// `SwiftUI.AccessibilityTraits`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.AccessibilityTraits")
)]
pub struct AccessibilityTraits {
    pub(crate) absent: Absent,
}

impl Clone for AccessibilityTraits {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AccessibilityTraits {
    /// `SwiftUI.AccessibilityTraits.isButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isButton"))]
    pub fn is_button(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUI.AccessibilityTraits.isHeader`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isHeader"))]
    pub fn is_header(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUI.AccessibilityTraits.isSelected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isSelected"))]
    pub fn is_selected(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUI.AccessibilityTraits.isLink`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isLink"))]
    pub fn is_link(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUI.AccessibilityTraits.isSearchField`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isSearchField"))]
    pub fn is_search_field(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUI.AccessibilityTraits.isImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isImage"))]
    pub fn is_image(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUI.AccessibilityTraits.playsSound`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "playsSound"))]
    pub fn plays_sound(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUI.AccessibilityTraits.isKeyboardKey`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isKeyboardKey"))]
    pub fn is_keyboard_key(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUI.AccessibilityTraits.isStaticText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isStaticText"))]
    pub fn is_static_text(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUI.AccessibilityTraits.isSummaryElement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isSummaryElement"))]
    pub fn is_summary_element(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }
}

impl AccessibilityTraits {
    /// `SwiftUI.AccessibilityTraits.updatesFrequently`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "updatesFrequently"))]
    pub fn updates_frequently(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUI.AccessibilityTraits.startsMediaSession`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "startsMediaSession"))]
    pub fn starts_media_session(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUI.AccessibilityTraits.allowsDirectInteraction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "allowsDirectInteraction")
    )]
    pub fn allows_direct_interaction(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUI.AccessibilityTraits.causesPageTurn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "causesPageTurn"))]
    pub fn causes_page_turn(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUI.AccessibilityTraits.isModal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isModal"))]
    pub fn is_modal(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUI.AccessibilityTraits.isToggle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isToggle"))]
    pub fn is_toggle(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUI.AccessibilityTraits.isTabBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isTabBar"))]
    pub fn is_tab_bar(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUI.AccessibilityTraits.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> AccessibilityTraits {
        platform.never()
    }

    /// `SwiftUI.AccessibilityTraits.union(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "union(_:)"))]
    pub fn union_(&self, other: &AccessibilityTraits) -> AccessibilityTraits {
        let _ = other;
        match self.absent {}
    }

    /// `SwiftUI.AccessibilityTraits.formUnion(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "formUnion(_:)"))]
    pub fn form_union(&mut self, other: &AccessibilityTraits) {
        let _ = other;
        match self.absent {}
    }
}
