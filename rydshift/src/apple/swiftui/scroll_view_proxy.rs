// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `SwiftUI.ScrollViewProxy`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ScrollViewProxy"))]
pub struct ScrollViewProxy {
    pub(crate) absent: Absent,
}

impl Clone for ScrollViewProxy {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

/// `SwiftUI.ScrollViewReader`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "SwiftUI.ScrollViewReader"))]
pub struct ScrollViewReader<Content: View> {
    pub(crate) absent: Absent,
    content: PhantomData<Content>,
}

impl<Content: View> Clone for ScrollViewReader<Content> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.content;
        match self.absent {}
    }
}

/// The platform's own conformance of `SwiftUI.ScrollViewReader` to `SwiftUI.View`.
impl<Content: View> View for ScrollViewReader<Content> {
    fn body(&self, main: MainThread) -> impl View {
        let _ = (self.absent, self.content);
        main.never::<SomeView>()
    }
}

/// `SwiftUI.SearchFieldPlacement`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "SwiftUI.SearchFieldPlacement")
)]
pub struct SearchFieldPlacement {
    pub(crate) absent: Absent,
}

impl Clone for SearchFieldPlacement {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl SearchFieldPlacement {
    /// `SwiftUI.SearchFieldPlacement.automatic`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "automatic"))]
    pub fn automatic(platform: Platform) -> SearchFieldPlacement {
        platform.never()
    }

    /// `SwiftUI.SearchFieldPlacement.toolbar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "toolbar"))]
    pub fn toolbar(platform: Platform) -> SearchFieldPlacement {
        platform.never()
    }

    /// `SwiftUI.SearchFieldPlacement.toolbarPrincipal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "toolbarPrincipal"))]
    pub fn toolbar_principal(platform: Platform) -> SearchFieldPlacement {
        platform.never()
    }

    /// `SwiftUI.SearchFieldPlacement.sidebar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sidebar"))]
    pub fn sidebar(platform: Platform) -> SearchFieldPlacement {
        platform.never()
    }

    /// `SwiftUI.SearchFieldPlacement.navigationBarDrawer`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_property = "navigationBarDrawer",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn navigation_bar_drawer(platform: Platform) -> SearchFieldPlacement {
        platform.never()
    }

    /// `SwiftUI.SearchFieldPlacement.navigationBarDrawer(displayMode:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "navigationBarDrawer(displayMode:)",
            available = "iOS 18.0, macCatalyst 18.0"
        )
    )]
    pub fn navigation_bar_drawer_display_mode(
        platform: Platform,
        display_mode: &SearchFieldPlacementNavigationBarDrawerDisplayMode,
    ) -> SearchFieldPlacement {
        let _ = display_mode;
        platform.never()
    }
}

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
