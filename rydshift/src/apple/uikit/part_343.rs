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

    /// `UIKit.UISearchController.searchResultsUpdater`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchResultsUpdater"))]
    pub fn search_results_updater(&self) -> Option<AnyUiSearchResultsUpdating> {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchController.searchResultsUpdater`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchResultsUpdater", set))]
    pub fn set_search_results_updater(&self, value: Option<&AnyUiSearchResultsUpdating>) {
        let _ = value;
        match self.absent {}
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

    /// `UIKit.UISearchController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiSearchControllerDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiSearchControllerDelegate>) {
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
}

impl UiSearchController {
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

    /// `UIKit.UISearchController.searchBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchBar"))]
    pub fn search_bar(&self) -> UiSearchBar {
        match self.absent {}
    }

    /// `UIKit.UISearchController.searchBarPlacement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchBarPlacement"))]
    pub fn search_bar_placement(&self) -> UiNavigationItemSearchBarPlacement {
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
}
