// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiSearchBar {
    /// Sets `UIKit.UISearchBar.placeholder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "placeholder", set))]
    pub fn set_placeholder(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.showsBookmarkButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsBookmarkButton"))]
    pub fn shows_bookmark_button(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.showsBookmarkButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsBookmarkButton", set))]
    pub fn set_shows_bookmark_button(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.searchTextField`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchTextField"))]
    pub fn search_text_field(&self) -> UiSearchTextField {
        match self.absent {}
    }

    /// `UIKit.UISearchBar.showsCancelButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsCancelButton"))]
    pub fn shows_cancel_button(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.showsCancelButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsCancelButton", set))]
    pub fn set_shows_cancel_button(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.showsSearchResultsButton`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsSearchResultsButton"))]
    pub fn shows_search_results_button(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.showsSearchResultsButton`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsSearchResultsButton", set)
    )]
    pub fn set_shows_search_results_button(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.isSearchResultsButtonSelected`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isSearchResultsButtonSelected")
    )]
    pub fn is_search_results_button_selected(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.isSearchResultsButtonSelected`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isSearchResultsButtonSelected", set)
    )]
    pub fn set_is_search_results_button_selected(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl UiSearchBar {
    /// `UIKit.UISearchBar.setShowsCancelButton(_:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setShowsCancelButton(_:animated:)")
    )]
    pub fn set_shows_cancel_button_animated(&self, shows_cancel_button: bool, animated: bool) {
        let _ = (shows_cancel_button, animated);
        match self.absent {}
    }

    /// `UIKit.UISearchBar.inputAssistantItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inputAssistantItem"))]
    pub fn input_assistant_item(&self) -> UiTextInputAssistantItem {
        match self.absent {}
    }

    /// `UIKit.UISearchBar.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor"))]
    pub fn tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor", set))]
    pub fn set_tint_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.barTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "barTintColor"))]
    pub fn bar_tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.barTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "barTintColor", set))]
    pub fn set_bar_tint_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.searchBarStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchBarStyle"))]
    pub fn search_bar_style(&self) -> UiSearchBarStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.searchBarStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "searchBarStyle", set))]
    pub fn set_search_bar_style(&self, value: UiSearchBarStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.isTranslucent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTranslucent"))]
    pub fn is_translucent(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.isTranslucent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTranslucent", set))]
    pub fn set_is_translucent(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl UiSearchBar {
    /// `UIKit.UISearchBar.scopeButtonTitles`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scopeButtonTitles"))]
    pub fn scope_button_titles(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.scopeButtonTitles`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scopeButtonTitles", set))]
    pub fn set_scope_button_titles(&self, value: Option<&[&str]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.selectedScopeButtonIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedScopeButtonIndex"))]
    pub fn selected_scope_button_index(&self) -> isize {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.selectedScopeButtonIndex`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "selectedScopeButtonIndex", set)
    )]
    pub fn set_selected_scope_button_index(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.showsScopeBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsScopeBar"))]
    pub fn shows_scope_bar(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.showsScopeBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsScopeBar", set))]
    pub fn set_shows_scope_bar(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.setShowsScope(_:animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setShowsScope(_:animated:)"))]
    pub fn set_shows_scope(&self, show: bool, animate: bool) {
        let _ = (show, animate);
        match self.absent {}
    }

    /// `UIKit.UISearchBar.inputAccessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inputAccessoryView"))]
    pub fn input_accessory_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.inputAccessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inputAccessoryView", set))]
    pub fn set_input_accessory_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled"))]
    pub fn is_enabled(&self) -> bool {
        match self.absent {}
    }
}
