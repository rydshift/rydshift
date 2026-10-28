// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiSearchController {
    /// `UIKit.UISearchController.init(searchResultsController:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(searchResultsController:)")
    )]
    pub fn with_search_results_controller(
        main: MainThread,
        search_results_controller: Option<&UiViewController>,
    ) -> UiSearchController {
        let _ = search_results_controller;
        main.never()
    }

    /// `UIKit.UISearchController.init(nibName:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nibName:bundle:)"))]
    pub fn with_nib_name_bundle(
        main: MainThread,
        nib_name_or_nil: Option<&str>,
        nib_bundle_or_nil: Option<&Bundle>,
    ) -> UiSearchController {
        let _ = (nib_name_or_nil, nib_bundle_or_nil);
        main.never()
    }

    /// `UIKit.UISearchController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiSearchController> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UISearchController.isActive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isActive"))]
    pub fn is_active(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchController.isActive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isActive", set))]
    pub fn set_is_active(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchController.obscuresBackgroundDuringPresentation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "obscuresBackgroundDuringPresentation")
    )]
    pub fn obscures_background_during_presentation(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchController.obscuresBackgroundDuringPresentation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "obscuresBackgroundDuringPresentation", set)
    )]
    pub fn set_obscures_background_during_presentation(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchController.hidesNavigationBarDuringPresentation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "hidesNavigationBarDuringPresentation")
    )]
    pub fn hides_navigation_bar_during_presentation(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchController.hidesNavigationBarDuringPresentation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "hidesNavigationBarDuringPresentation", set)
    )]
    pub fn set_hides_navigation_bar_during_presentation(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchController.searchResultsController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchResultsController"))]
    pub fn search_results_controller(&self) -> Option<UiViewController> {
        match self.absent {}
    }
}

impl UiSearchController {
    /// `UIKit.UISearchController.searchBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchBar"))]
    pub fn search_bar(&self) -> UiSearchBar {
        match self.absent {}
    }

    /// `UIKit.UISearchController.automaticallyShowsSearchResultsController`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyShowsSearchResultsController")
    )]
    pub fn automatically_shows_search_results_controller(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchController.automaticallyShowsSearchResultsController`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyShowsSearchResultsController", set)
    )]
    pub fn set_automatically_shows_search_results_controller(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchController.showsSearchResultsController`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsSearchResultsController")
    )]
    pub fn shows_search_results_controller(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchController.showsSearchResultsController`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsSearchResultsController", set)
    )]
    pub fn set_shows_search_results_controller(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchController.automaticallyShowsCancelButton`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyShowsCancelButton")
    )]
    pub fn automatically_shows_cancel_button(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchController.automaticallyShowsCancelButton`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyShowsCancelButton", set)
    )]
    pub fn set_automatically_shows_cancel_button(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchController.scopeBarActivation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scopeBarActivation"))]
    pub fn scope_bar_activation(&self) -> UiSearchControllerScopeBarActivation {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchController.scopeBarActivation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scopeBarActivation", set))]
    pub fn set_scope_bar_activation(&self, value: UiSearchControllerScopeBarActivation) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchController.ignoresSearchSuggestionsForSearchBarPlacementStacked`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "ignoresSearchSuggestionsForSearchBarPlacementStacked")
    )]
    pub fn ignores_search_suggestions_for_search_bar_placement_stacked(&self) -> bool {
        match self.absent {}
    }
}

impl UiSearchController {
    /// Sets `UIKit.UISearchController.ignoresSearchSuggestionsForSearchBarPlacementStacked`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "ignoresSearchSuggestionsForSearchBarPlacementStacked",
            set
        )
    )]
    pub fn set_ignores_search_suggestions_for_search_bar_placement_stacked(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiSearchController {
        main.never()
    }
}

/// `UIKit.UISearchController.ScopeBarActivation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UISearchController.ScopeBarActivation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiSearchControllerScopeBarActivation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "manual"))]
    Manual,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "onTextEntry"))]
    OnTextEntry,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "onSearchActivation"))]
    OnSearchActivation,
}
