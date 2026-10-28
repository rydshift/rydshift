// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiSearchBar {
    /// `UIKit.UISearchBar.searchFieldBackgroundImage(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "searchFieldBackgroundImage(for:)")
    )]
    pub fn search_field_background_image(&self, state: UiControlState) -> Option<UiImage> {
        let _ = state;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.setImage(_:for:state:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setImage(_:for:state:)"))]
    pub fn set_image(
        &self,
        icon_image: Option<&UiImage>,
        icon: UiSearchBarIcon,
        state: UiControlState,
    ) {
        let _ = (icon_image, icon, state);
        match self.absent {}
    }

    /// `UIKit.UISearchBar.image(for:state:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "image(for:state:)"))]
    pub fn image(&self, icon: UiSearchBarIcon, state: UiControlState) -> Option<UiImage> {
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
        state: UiControlState,
    ) {
        let _ = (background_image, state);
        match self.absent {}
    }

    /// `UIKit.UISearchBar.scopeBarButtonBackgroundImage(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scopeBarButtonBackgroundImage(for:)")
    )]
    pub fn scope_bar_button_background_image(&self, state: UiControlState) -> Option<UiImage> {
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
        left_state: UiControlState,
        right_state: UiControlState,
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
        left_state: UiControlState,
        right_state: UiControlState,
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
    pub fn set_search_field_background_position_adjustment(&self, value: UiOffset) {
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
}

impl UiSearchBar {
    /// Sets `UIKit.UISearchBar.searchTextPositionAdjustment`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "searchTextPositionAdjustment", set)
    )]
    pub fn set_search_text_position_adjustment(&self, value: UiOffset) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.setPositionAdjustment(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setPositionAdjustment(_:for:)")
    )]
    pub fn set_position_adjustment(&self, adjustment: UiOffset, icon: UiSearchBarIcon) {
        let _ = (adjustment, icon);
        match self.absent {}
    }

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

    /// `UIKit.UISearchBar.barPosition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "barPosition"))]
    pub fn bar_position(&self) -> UiBarPosition {
        match self.absent {}
    }

    /// `UIKit.UISearchBar.autocapitalizationType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autocapitalizationType"))]
    pub fn autocapitalization_type(&self) -> UiTextAutocapitalizationType {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.autocapitalizationType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "autocapitalizationType", set)
    )]
    pub fn set_autocapitalization_type(&self, value: UiTextAutocapitalizationType) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UISearchBar.autocorrectionType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autocorrectionType"))]
    pub fn autocorrection_type(&self) -> UiTextAutocorrectionType {
        match self.absent {}
    }

    /// Sets `UIKit.UISearchBar.autocorrectionType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autocorrectionType", set))]
    pub fn set_autocorrection_type(&self, value: UiTextAutocorrectionType) {
        let _ = value;
        match self.absent {}
    }
}
