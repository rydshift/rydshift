// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiSearchBar {
    /// Sets `UIKit.UISearchBar.isEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEnabled", set))]
    pub fn set_is_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.backgroundImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundImage"))]
    pub fn background_image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.backgroundImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundImage", set))]
    pub fn set_background_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.scopeBarBackgroundImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "scopeBarBackgroundImage"))]
    pub fn scope_bar_background_image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.scopeBarBackgroundImage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "scopeBarBackgroundImage", set)
    )]
    pub fn set_scope_bar_background_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.setBackgroundImage(_:for:barMetrics:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setBackgroundImage(_:for:barMetrics:)")
    )]
    pub fn set_background_image_for_bar_metrics(
        &self,
        background_image: Option<&UiImage>,
        bar_position: UiBarPosition,
        bar_metrics: UiBarMetrics,
    ) {
        let _ = (background_image, bar_position, bar_metrics);
        match self.absent {}
    }

    /// `UIKit.UISearchBar.backgroundImage(for:barMetrics:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "backgroundImage(for:barMetrics:)")
    )]
    pub fn background_image_for_bar_metrics(
        &self,
        bar_position: UiBarPosition,
        bar_metrics: UiBarMetrics,
    ) -> Option<UiImage> {
        let _ = (bar_position, bar_metrics);
        match self.absent {}
    }

    /// `UIKit.UISearchBar.setSearchFieldBackgroundImage(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setSearchFieldBackgroundImage(_:for:)")
    )]
    pub fn set_search_field_background_image(
        &self,
        background_image: Option<&UiImage>,
        state: &UiControlState,
    ) {
        let _ = (background_image, state);
        match self.absent {}
    }

    /// `UIKit.UISearchBar.searchFieldBackgroundImage(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "searchFieldBackgroundImage(for:)")
    )]
    pub fn search_field_background_image(&self, state: &UiControlState) -> Option<UiImage> {
        let _ = state;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.setImage(_:for:state:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setImage(_:for:state:)"))]
    pub fn set_image(
        &self,
        icon_image: Option<&UiImage>,
        icon: UiSearchBarIcon,
        state: &UiControlState,
    ) {
        let _ = (icon_image, icon, state);
        match self.absent {}
    }
}

impl UiSearchBar {
    /// `UIKit.UISearchBar.image(for:state:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "image(for:state:)"))]
    pub fn image(&self, icon: UiSearchBarIcon, state: &UiControlState) -> Option<UiImage> {
        let _ = (icon, state);
        match self.absent {}
    }

    /// `UIKit.UISearchBar.setScopeBarButtonBackgroundImage(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setScopeBarButtonBackgroundImage(_:for:)")
    )]
    pub fn set_scope_bar_button_background_image(
        &self,
        background_image: Option<&UiImage>,
        state: &UiControlState,
    ) {
        let _ = (background_image, state);
        match self.absent {}
    }

    /// `UIKit.UISearchBar.scopeBarButtonBackgroundImage(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scopeBarButtonBackgroundImage(for:)")
    )]
    pub fn scope_bar_button_background_image(&self, state: &UiControlState) -> Option<UiImage> {
        let _ = state;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.setScopeBarButtonDividerImage(_:forLeftSegmentState:rightSegmentState:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "setScopeBarButtonDividerImage(_:forLeftSegmentState:rightSegmentState:)"
        )
    )]
    pub fn set_scope_bar_button_divider_image(
        &self,
        divider_image: Option<&UiImage>,
        left_state: &UiControlState,
        right_state: &UiControlState,
    ) {
        let _ = (divider_image, left_state, right_state);
        match self.absent {}
    }

    /// `UIKit.UISearchBar.scopeBarButtonDividerImage(forLeftSegmentState:rightSegmentState:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "scopeBarButtonDividerImage(forLeftSegmentState:rightSegmentState:)"
        )
    )]
    pub fn scope_bar_button_divider_image(
        &self,
        left_state: &UiControlState,
        right_state: &UiControlState,
    ) -> Option<UiImage> {
        let _ = (left_state, right_state);
        match self.absent {}
    }

    /// `UIKit.UISearchBar.searchFieldBackgroundPositionAdjustment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "searchFieldBackgroundPositionAdjustment")
    )]
    pub fn search_field_background_position_adjustment(&self) -> UiOffset {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.searchFieldBackgroundPositionAdjustment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "searchFieldBackgroundPositionAdjustment", set)
    )]
    pub fn set_search_field_background_position_adjustment(&self, value: &UiOffset) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.searchTextPositionAdjustment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "searchTextPositionAdjustment")
    )]
    pub fn search_text_position_adjustment(&self) -> UiOffset {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.searchTextPositionAdjustment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "searchTextPositionAdjustment", set)
    )]
    pub fn set_search_text_position_adjustment(&self, value: &UiOffset) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.setPositionAdjustment(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setPositionAdjustment(_:for:)")
    )]
    pub fn set_position_adjustment(&self, adjustment: &UiOffset, icon: UiSearchBarIcon) {
        let _ = (adjustment, icon);
        match self.absent {}
    }
}

impl UiSearchBar {
    /// `UIKit.UISearchBar.positionAdjustment(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "positionAdjustment(for:)"))]
    pub fn position_adjustment(&self, icon: UiSearchBarIcon) -> UiOffset {
        let _ = icon;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.isLookToDictateEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isLookToDictateEnabled"))]
    pub fn is_look_to_dictate_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.isLookToDictateEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isLookToDictateEnabled", set)
    )]
    pub fn set_is_look_to_dictate_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UISearchBar.Icon`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UISearchBar.Icon"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiSearchBarIcon {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "search"))]
    Search,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "clear"))]
    Clear,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bookmark"))]
    Bookmark,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "resultsList"))]
    ResultsList,
}
