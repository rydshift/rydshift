// SwiftUI, the interface of every platform: SwiftUICore's views and SwiftUI's.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl EnvironmentValues {
    /// `SwiftUI.EnvironmentValues.navigationLinkIndicatorVisibility`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "navigationLinkIndicatorVisibility")
    )]
    pub fn navigation_link_indicator_visibility(&self) -> Visibility {
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.refresh`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "refresh"))]
    pub fn refresh(&self) -> Option<RefreshAction> {
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.sidebarRowSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sidebarRowSize"))]
    pub fn sidebar_row_size(&self) -> SidebarRowSize {
        match self.absent {}
    }

    /// Sets `SwiftUI.EnvironmentValues.sidebarRowSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sidebarRowSize", set))]
    pub fn set_sidebar_row_size(&mut self, value: SidebarRowSize) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.verticalScrollIndicatorVisibility`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "verticalScrollIndicatorVisibility")
    )]
    pub fn vertical_scroll_indicator_visibility(&self) -> ScrollIndicatorVisibility {
        match self.absent {}
    }

    /// Sets `SwiftUI.EnvironmentValues.verticalScrollIndicatorVisibility`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "verticalScrollIndicatorVisibility", set)
    )]
    pub fn set_vertical_scroll_indicator_visibility(&mut self, value: &ScrollIndicatorVisibility) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.horizontalScrollIndicatorVisibility`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "horizontalScrollIndicatorVisibility")
    )]
    pub fn horizontal_scroll_indicator_visibility(&self) -> ScrollIndicatorVisibility {
        match self.absent {}
    }

    /// Sets `SwiftUI.EnvironmentValues.horizontalScrollIndicatorVisibility`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "horizontalScrollIndicatorVisibility", set)
    )]
    pub fn set_horizontal_scroll_indicator_visibility(
        &mut self,
        value: &ScrollIndicatorVisibility,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.isScrollEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isScrollEnabled"))]
    pub fn is_scroll_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `SwiftUI.EnvironmentValues.isScrollEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isScrollEnabled", set))]
    pub fn set_is_scroll_enabled(&mut self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl EnvironmentValues {
    /// `SwiftUI.EnvironmentValues.scrollDismissesKeyboardMode`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "scrollDismissesKeyboardMode")
    )]
    pub fn scroll_dismisses_keyboard_mode(&self) -> ScrollDismissesKeyboardMode {
        match self.absent {}
    }

    /// Sets `SwiftUI.EnvironmentValues.scrollDismissesKeyboardMode`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "scrollDismissesKeyboardMode", set)
    )]
    pub fn set_scroll_dismisses_keyboard_mode(&mut self, value: &ScrollDismissesKeyboardMode) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.verticalScrollBounceBehavior`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "verticalScrollBounceBehavior")
    )]
    pub fn vertical_scroll_bounce_behavior(&self) -> ScrollBounceBehavior {
        match self.absent {}
    }

    /// Sets `SwiftUI.EnvironmentValues.verticalScrollBounceBehavior`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "verticalScrollBounceBehavior", set)
    )]
    pub fn set_vertical_scroll_bounce_behavior(&mut self, value: &ScrollBounceBehavior) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.horizontalScrollBounceBehavior`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "horizontalScrollBounceBehavior")
    )]
    pub fn horizontal_scroll_bounce_behavior(&self) -> ScrollBounceBehavior {
        match self.absent {}
    }

    /// Sets `SwiftUI.EnvironmentValues.horizontalScrollBounceBehavior`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "horizontalScrollBounceBehavior", set)
    )]
    pub fn set_horizontal_scroll_bounce_behavior(&mut self, value: &ScrollBounceBehavior) {
        let _ = value;
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.isSearching`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSearching"))]
    pub fn is_searching(&self) -> bool {
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.dismissSearch`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dismissSearch"))]
    pub fn dismiss_search(&self) -> DismissSearchAction {
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.searchSuggestionsPlacement`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "searchSuggestionsPlacement")
    )]
    pub fn search_suggestions_placement(&self) -> SearchSuggestionsPlacement {
        match self.absent {}
    }

    /// `SwiftUI.EnvironmentValues.documentConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentConfiguration"))]
    pub fn document_configuration(&self) -> Option<DocumentConfiguration> {
        match self.absent {}
    }
}
