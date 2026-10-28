// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAccessibilitySearchKey {
    /// `AppKit.NSAccessibilitySearchKey.plainTextSearchKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "plainTextSearchKey", available = "macOS 26.0")
    )]
    pub fn plain_text_search_key(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilitySearchKey {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibilitySearchKey.radioGroupSearchKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "radioGroupSearchKey", available = "macOS 26.0")
    )]
    pub fn radio_group_search_key(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilitySearchKey {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibilitySearchKey.sameTypeSearchKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "sameTypeSearchKey", available = "macOS 26.0")
    )]
    pub fn same_type_search_key(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilitySearchKey {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibilitySearchKey.staticTextSearchKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "staticTextSearchKey", available = "macOS 26.0")
    )]
    pub fn static_text_search_key(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilitySearchKey {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibilitySearchKey.styleChangeSearchKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "styleChangeSearchKey", available = "macOS 26.0")
    )]
    pub fn style_change_search_key(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilitySearchKey {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibilitySearchKey.tableSameLevelSearchKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "tableSameLevelSearchKey",
            available = "macOS 26.0"
        )
    )]
    pub fn table_same_level_search_key(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilitySearchKey {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibilitySearchKey.tableSearchKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "tableSearchKey", available = "macOS 26.0")
    )]
    pub fn table_search_key(platform: Platform, since: SinceMacos26_0) -> NsAccessibilitySearchKey {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibilitySearchKey.textFieldSearchKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textFieldSearchKey", available = "macOS 26.0")
    )]
    pub fn text_field_search_key(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilitySearchKey {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibilitySearchKey.textStateChangeTypeKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textStateChangeTypeKey", available = "macOS 26.0")
    )]
    pub fn text_state_change_type_key(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilitySearchKey {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibilitySearchKey.textStateSyncKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textStateSyncKey", available = "macOS 26.0")
    )]
    pub fn text_state_sync_key(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilitySearchKey {
        let _ = since;
        platform.never()
    }
}

impl NsAccessibilitySearchKey {
    /// `AppKit.NSAccessibilitySearchKey.underlineSearchKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "underlineSearchKey", available = "macOS 26.0")
    )]
    pub fn underline_search_key(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilitySearchKey {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibilitySearchKey.unvisitedLinkSearchKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "unvisitedLinkSearchKey", available = "macOS 26.0")
    )]
    pub fn unvisited_link_search_key(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilitySearchKey {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibilitySearchKey.visitedLinkSearchKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "visitedLinkSearchKey", available = "macOS 26.0")
    )]
    pub fn visited_link_search_key(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilitySearchKey {
        let _ = since;
        platform.never()
    }
}

/// `any AppKit.NSAccessibilitySlider`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSAccessibilitySlider")
)]
pub struct AnyNsAccessibilitySlider {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsAccessibilitySlider {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsAccessibilitySlider {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsAccessibilitySlider) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSAccessibilitySortDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSAccessibilitySortDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsAccessibilitySortDirection(pub isize);

impl NsAccessibilitySortDirection {
    /// `AppKit.NSAccessibilitySortDirection.unknown`.
    pub const UNKNOWN: NsAccessibilitySortDirection = NsAccessibilitySortDirection(0);

    /// `AppKit.NSAccessibilitySortDirection.ascending`.
    pub const ASCENDING: NsAccessibilitySortDirection = NsAccessibilitySortDirection(1);

    /// `AppKit.NSAccessibilitySortDirection.descending`.
    pub const DESCENDING: NsAccessibilitySortDirection = NsAccessibilitySortDirection(2);
}

/// `AppKit.NSAccessibility.SortDirectionValue`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSAccessibility.SortDirectionValue")
)]
pub struct NsAccessibilitySortDirectionValue {
    pub(crate) absent: Absent,
}

impl Clone for NsAccessibilitySortDirectionValue {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
