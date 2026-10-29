// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.SearchFieldPlacement.NavigationBarDrawerDisplayMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        structure = "SwiftUI.SearchFieldPlacement.NavigationBarDrawerDisplayMode",
        available = "iOS 18.0, macCatalyst 18.0"
    )
)]
pub struct SearchFieldPlacementNavigationBarDrawerDisplayMode {
    pub(crate) absent: Absent,
}

impl Clone for SearchFieldPlacementNavigationBarDrawerDisplayMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SearchFieldPlacementNavigationBarDrawerDisplayMode {
    /// `SwiftUI.SearchFieldPlacement.NavigationBarDrawerDisplayMode.automatic`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "automatic",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn automatic(platform: Platform) -> SearchFieldPlacementNavigationBarDrawerDisplayMode {
        platform.never()
    }

    /// `SwiftUI.SearchFieldPlacement.NavigationBarDrawerDisplayMode.always`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "always", available = "iOS 18.0, macCatalyst 18.0")
    )]
    pub fn always(platform: Platform) -> SearchFieldPlacementNavigationBarDrawerDisplayMode {
        platform.never()
    }
}

/// `SwiftUI.SearchPresentationToolbarBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SearchPresentationToolbarBehavior")
)]
pub struct SearchPresentationToolbarBehavior {
    pub(crate) absent: Absent,
}

impl Clone for SearchPresentationToolbarBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SearchPresentationToolbarBehavior {
    /// `SwiftUI.SearchPresentationToolbarBehavior.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> SearchPresentationToolbarBehavior {
        platform.never()
    }

    /// `SwiftUI.SearchPresentationToolbarBehavior.avoidHidingContent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "avoidHidingContent"))]
    pub fn avoid_hiding_content(platform: Platform) -> SearchPresentationToolbarBehavior {
        platform.never()
    }
}

/// `SwiftUI.SearchScopeActivation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SearchScopeActivation")
)]
pub struct SearchScopeActivation {
    pub(crate) absent: Absent,
}

impl Clone for SearchScopeActivation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SearchScopeActivation {
    /// `SwiftUI.SearchScopeActivation.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> SearchScopeActivation {
        platform.never()
    }

    /// `SwiftUI.SearchScopeActivation.onTextEntry`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "onTextEntry"))]
    pub fn on_text_entry(platform: Platform) -> SearchScopeActivation {
        platform.never()
    }

    /// `SwiftUI.SearchScopeActivation.onSearchPresentation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "onSearchPresentation")
    )]
    pub fn on_search_presentation(platform: Platform) -> SearchScopeActivation {
        platform.never()
    }
}

/// `SwiftUI.SearchSuggestionsPlacement`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SearchSuggestionsPlacement")
)]
pub struct SearchSuggestionsPlacement {
    pub(crate) absent: Absent,
}

impl Clone for SearchSuggestionsPlacement {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SearchSuggestionsPlacement {
    /// `SwiftUI.SearchSuggestionsPlacement.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> SearchSuggestionsPlacement {
        platform.never()
    }

    /// `SwiftUI.SearchSuggestionsPlacement.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "menu"))]
    pub fn menu(platform: Platform) -> SearchSuggestionsPlacement {
        platform.never()
    }

    /// `SwiftUI.SearchSuggestionsPlacement.content`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "content"))]
    pub fn content(platform: Platform) -> SearchSuggestionsPlacement {
        platform.never()
    }
}

/// `SwiftUI.SearchSuggestionsPlacement.Set`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SearchSuggestionsPlacement.Set")
)]
pub struct SearchSuggestionsPlacementSet {
    pub(crate) absent: Absent,
}

impl Clone for SearchSuggestionsPlacementSet {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SearchSuggestionsPlacementSet {
    /// `SwiftUI.SearchSuggestionsPlacement.Set.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue"))]
    pub fn raw_value(&self) -> isize {
        match self.absent {}
    }

    /// Sets `SwiftUI.SearchSuggestionsPlacement.Set.rawValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rawValue", set))]
    pub fn set_raw_value(&mut self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.SearchSuggestionsPlacement.Set.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "menu"))]
    pub fn menu(platform: Platform) -> SearchSuggestionsPlacementSet {
        platform.never()
    }

    /// `SwiftUI.SearchSuggestionsPlacement.Set.content`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "content"))]
    pub fn content(platform: Platform) -> SearchSuggestionsPlacementSet {
        platform.never()
    }

    /// `SwiftUI.SearchSuggestionsPlacement.Set.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: isize) -> SearchSuggestionsPlacementSet {
        let _ = raw_value;
        platform.never()
    }
}

/// `SwiftUI.SearchUnavailableContent`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SearchUnavailableContent")
)]
pub struct SearchUnavailableContent {
    pub(crate) absent: Absent,
}

impl Clone for SearchUnavailableContent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
