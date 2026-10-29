// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiNavigationItem {
    /// Sets `UIKit.UINavigationItem.leftBarButtonItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leftBarButtonItems", set))]
    pub fn set_left_bar_button_items(&self, value: Option<&[&UiBarButtonItem]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.rightBarButtonItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rightBarButtonItems"))]
    pub fn right_bar_button_items(&self) -> Option<Vec<UiBarButtonItem>> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.rightBarButtonItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rightBarButtonItems", set))]
    pub fn set_right_bar_button_items(&self, value: Option<&[&UiBarButtonItem]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.setLeftBarButtonItems(_:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setLeftBarButtonItems(_:animated:)")
    )]
    pub fn set_left_bar_button_items_animated(
        &self,
        items: Option<&[&UiBarButtonItem]>,
        animated: bool,
    ) {
        let _ = (items, animated);
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.setRightBarButtonItems(_:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setRightBarButtonItems(_:animated:)")
    )]
    pub fn set_right_bar_button_items_animated(
        &self,
        items: Option<&[&UiBarButtonItem]>,
        animated: bool,
    ) {
        let _ = (items, animated);
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.leftItemsSupplementBackButton`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "leftItemsSupplementBackButton")
    )]
    pub fn left_items_supplement_back_button(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.leftItemsSupplementBackButton`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "leftItemsSupplementBackButton", set)
    )]
    pub fn set_left_items_supplement_back_button(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.leftBarButtonItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leftBarButtonItem"))]
    pub fn left_bar_button_item(&self) -> Option<UiBarButtonItem> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.leftBarButtonItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leftBarButtonItem", set))]
    pub fn set_left_bar_button_item(&self, value: Option<&UiBarButtonItem>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.rightBarButtonItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rightBarButtonItem"))]
    pub fn right_bar_button_item(&self) -> Option<UiBarButtonItem> {
        match self.absent {}
    }
}

impl UiNavigationItem {
    /// Sets `UIKit.UINavigationItem.rightBarButtonItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rightBarButtonItem", set))]
    pub fn set_right_bar_button_item(&self, value: Option<&UiBarButtonItem>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.setLeftBarButton(_:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setLeftBarButton(_:animated:)")
    )]
    pub fn set_left_bar_button(&self, item: Option<&UiBarButtonItem>, animated: bool) {
        let _ = (item, animated);
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.setRightBarButton(_:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setRightBarButton(_:animated:)")
    )]
    pub fn set_right_bar_button(&self, item: Option<&UiBarButtonItem>, animated: bool) {
        let _ = (item, animated);
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.customizationIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customizationIdentifier"))]
    pub fn customization_identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.customizationIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "customizationIdentifier", set)
    )]
    pub fn set_customization_identifier(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.leadingItemGroups`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leadingItemGroups"))]
    pub fn leading_item_groups(&self) -> Vec<UiBarButtonItemGroup> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.leadingItemGroups`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leadingItemGroups", set))]
    pub fn set_leading_item_groups(&self, value: &[&UiBarButtonItemGroup]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.centerItemGroups`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "centerItemGroups"))]
    pub fn center_item_groups(&self) -> Vec<UiBarButtonItemGroup> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.centerItemGroups`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "centerItemGroups", set))]
    pub fn set_center_item_groups(&self, value: &[&UiBarButtonItemGroup]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.trailingItemGroups`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trailingItemGroups"))]
    pub fn trailing_item_groups(&self) -> Vec<UiBarButtonItemGroup> {
        match self.absent {}
    }
}

impl UiNavigationItem {
    /// Sets `UIKit.UINavigationItem.trailingItemGroups`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trailingItemGroups", set))]
    pub fn set_trailing_item_groups(&self, value: &[&UiBarButtonItemGroup]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.pinnedTrailingGroup`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pinnedTrailingGroup"))]
    pub fn pinned_trailing_group(&self) -> Option<UiBarButtonItemGroup> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.pinnedTrailingGroup`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pinnedTrailingGroup", set))]
    pub fn set_pinned_trailing_group(&self, value: Option<&UiBarButtonItemGroup>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.additionalOverflowItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "additionalOverflowItems"))]
    pub fn additional_overflow_items(&self) -> Option<UiDeferredMenuElement> {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.additionalOverflowItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "additionalOverflowItems", set)
    )]
    pub fn set_additional_overflow_items(&self, value: Option<&UiDeferredMenuElement>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.overflowPresentationSource`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "overflowPresentationSource")
    )]
    pub fn overflow_presentation_source(
        &self,
    ) -> Option<AnyUiPopoverPresentationControllerSourceItem> {
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.largeTitleDisplayMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "largeTitleDisplayMode"))]
    pub fn large_title_display_mode(&self) -> UiNavigationItemLargeTitleDisplayMode {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.largeTitleDisplayMode`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "largeTitleDisplayMode", set)
    )]
    pub fn set_large_title_display_mode(&self, value: UiNavigationItemLargeTitleDisplayMode) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UINavigationItem.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style"))]
    pub fn style(&self) -> UiNavigationItemItemStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UINavigationItem.style`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "style", set))]
    pub fn set_style(&self, value: UiNavigationItemItemStyle) {
        let _ = value;
        match self.absent {}
    }
}
