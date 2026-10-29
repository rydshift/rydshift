// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiNavigationItem {
    /// `UIKit.UINavigationItem.searchController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchController"))]
    pub fn search_controller(&self) -> Option<UiSearchController> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.searchController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchController", set))]
    pub fn set_search_controller(&self, value: Option<&UiSearchController>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.hidesSearchBarWhenScrolling`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "hidesSearchBarWhenScrolling")
    )]
    pub fn hides_search_bar_when_scrolling(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.hidesSearchBarWhenScrolling`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "hidesSearchBarWhenScrolling", set)
    )]
    pub fn set_hides_search_bar_when_scrolling(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.preferredSearchBarPlacement`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredSearchBarPlacement")
    )]
    pub fn preferred_search_bar_placement(&self) -> UiNavigationItemSearchBarPlacement {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.preferredSearchBarPlacement`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredSearchBarPlacement", set)
    )]
    pub fn set_preferred_search_bar_placement(&self, value: UiNavigationItemSearchBarPlacement) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.searchBarPlacement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchBarPlacement"))]
    pub fn search_bar_placement(&self) -> UiNavigationItemSearchBarPlacement {
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.searchBarPlacementBarButtonItem`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "searchBarPlacementBarButtonItem",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn search_bar_placement_bar_button_item(
        &self,
        since: SinceIos26_0Catalyst26_0,
    ) -> UiBarButtonItem {
        let _ = since;
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.searchBarPlacementAllowsToolbarIntegration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "searchBarPlacementAllowsToolbarIntegration",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn search_bar_placement_allows_toolbar_integration(
        &self,
        since: SinceIos26_0Catalyst26_0,
    ) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.searchBarPlacementAllowsToolbarIntegration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "searchBarPlacementAllowsToolbarIntegration",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_search_bar_placement_allows_toolbar_integration(
        &self,
        since: SinceIos26_0Catalyst26_0,
        value: bool,
    ) {
        let _ = (since, value);
        match self.absent {}
    }
}

impl UiNavigationItem {
    /// `UIKit.UINavigationItem.searchBarPlacementAllowsExternalIntegration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "searchBarPlacementAllowsExternalIntegration",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn search_bar_placement_allows_external_integration(
        &self,
        since: SinceIos26_0Catalyst26_0,
    ) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.searchBarPlacementAllowsExternalIntegration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "searchBarPlacementAllowsExternalIntegration",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_search_bar_placement_allows_external_integration(
        &self,
        since: SinceIos26_0Catalyst26_0,
        value: bool,
    ) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.standardAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "standardAppearance"))]
    pub fn standard_appearance(&self) -> Option<UiNavigationBarAppearance> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.standardAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "standardAppearance", set))]
    pub fn set_standard_appearance(&self, value: Option<&UiNavigationBarAppearance>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.compactAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "compactAppearance"))]
    pub fn compact_appearance(&self) -> Option<UiNavigationBarAppearance> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.compactAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "compactAppearance", set))]
    pub fn set_compact_appearance(&self, value: Option<&UiNavigationBarAppearance>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.scrollEdgeAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollEdgeAppearance"))]
    pub fn scroll_edge_appearance(&self) -> Option<UiNavigationBarAppearance> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.scrollEdgeAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scrollEdgeAppearance", set))]
    pub fn set_scroll_edge_appearance(&self, value: Option<&UiNavigationBarAppearance>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.compactScrollEdgeAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "compactScrollEdgeAppearance")
    )]
    pub fn compact_scroll_edge_appearance(&self) -> Option<UiNavigationBarAppearance> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.compactScrollEdgeAppearance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "compactScrollEdgeAppearance", set)
    )]
    pub fn set_compact_scroll_edge_appearance(&self, value: Option<&UiNavigationBarAppearance>) {
        let _ = value;
        match self.absent {}
    }
}

impl UiNavigationItem {
    /// `UIKit.UINavigationItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiNavigationItem {
        main.never()
    }

    /// `UIKit.UINavigationItem.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `UIKit.UINavigationItem.BackButtonDisplayMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UINavigationItem.BackButtonDisplayMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiNavigationItemBackButtonDisplayMode(pub isize);

impl UiNavigationItemBackButtonDisplayMode {
    /// `UIKit.UINavigationItem.BackButtonDisplayMode.default`.
    pub const DEFAULT: UiNavigationItemBackButtonDisplayMode =
        UiNavigationItemBackButtonDisplayMode(0);

    /// `UIKit.UINavigationItem.BackButtonDisplayMode.generic`.
    pub const GENERIC: UiNavigationItemBackButtonDisplayMode =
        UiNavigationItemBackButtonDisplayMode(1);

    /// `UIKit.UINavigationItem.BackButtonDisplayMode.minimal`.
    pub const MINIMAL: UiNavigationItemBackButtonDisplayMode =
        UiNavigationItemBackButtonDisplayMode(2);
}
