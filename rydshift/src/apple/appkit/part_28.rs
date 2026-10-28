// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAccessibilitySearchKey {
    /// `AppKit.NSAccessibilitySearchKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsAccessibilitySearchKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAccessibilitySearchKey.anyTypeSearchKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "anyTypeSearchKey", available = "macOS 26.0")
    )]
    pub fn any_type_search_key(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilitySearchKey {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibilitySearchKey.articleSearchKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "articleSearchKey", available = "macOS 26.0")
    )]
    pub fn article_search_key(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilitySearchKey {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibilitySearchKey.blockquoteSameLevelSearchKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "blockquoteSameLevelSearchKey",
            available = "macOS 26.0"
        )
    )]
    pub fn blockquote_same_level_search_key(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilitySearchKey {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibilitySearchKey.blockquoteSearchKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "blockquoteSearchKey", available = "macOS 26.0")
    )]
    pub fn blockquote_search_key(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilitySearchKey {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibilitySearchKey.boldFontSearchKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "boldFontSearchKey", available = "macOS 26.0")
    )]
    pub fn bold_font_search_key(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilitySearchKey {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibilitySearchKey.buttonSearchKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "buttonSearchKey", available = "macOS 26.0")
    )]
    pub fn button_search_key(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilitySearchKey {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibilitySearchKey.checkBoxSearchKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "checkBoxSearchKey", available = "macOS 26.0")
    )]
    pub fn check_box_search_key(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilitySearchKey {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibilitySearchKey.controlSearchKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "controlSearchKey", available = "macOS 26.0")
    )]
    pub fn control_search_key(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilitySearchKey {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibilitySearchKey.differentTypeSearchKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "differentTypeSearchKey", available = "macOS 26.0")
    )]
    pub fn different_type_search_key(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilitySearchKey {
        let _ = since;
        platform.never()
    }
}
