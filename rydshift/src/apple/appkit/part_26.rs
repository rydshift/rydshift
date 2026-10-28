// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAccessibilitySearchKey {
    /// `AppKit.NSAccessibilitySearchKey.headingSameLevelSearchKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "headingSameLevelSearchKey",
            available = "macOS 26.0"
        )
    )]
    pub fn heading_same_level_search_key(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilitySearchKey {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibilitySearchKey.headingSearchKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "headingSearchKey", available = "macOS 26.0")
    )]
    pub fn heading_search_key(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilitySearchKey {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibilitySearchKey.italicFontSearchKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "italicFontSearchKey", available = "macOS 26.0")
    )]
    pub fn italic_font_search_key(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilitySearchKey {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibilitySearchKey.keyboardFocusableSearchKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "keyboardFocusableSearchKey",
            available = "macOS 26.0"
        )
    )]
    pub fn keyboard_focusable_search_key(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilitySearchKey {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibilitySearchKey.landmarkSearchKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "landmarkSearchKey", available = "macOS 26.0")
    )]
    pub fn landmark_search_key(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilitySearchKey {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibilitySearchKey.linkSearchKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "linkSearchKey", available = "macOS 26.0")
    )]
    pub fn link_search_key(platform: Platform, since: SinceMacos26_0) -> NsAccessibilitySearchKey {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibilitySearchKey.listSearchKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "listSearchKey", available = "macOS 26.0")
    )]
    pub fn list_search_key(platform: Platform, since: SinceMacos26_0) -> NsAccessibilitySearchKey {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibilitySearchKey.liveRegionSearchKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "liveRegionSearchKey", available = "macOS 26.0")
    )]
    pub fn live_region_search_key(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilitySearchKey {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibilitySearchKey.misspelledWordSearchKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "misspelledWordSearchKey",
            available = "macOS 26.0"
        )
    )]
    pub fn misspelled_word_search_key(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilitySearchKey {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibilitySearchKey.outlineSearchKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "outlineSearchKey", available = "macOS 26.0")
    )]
    pub fn outline_search_key(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilitySearchKey {
        let _ = since;
        platform.never()
    }
}
