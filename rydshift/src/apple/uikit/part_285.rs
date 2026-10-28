// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTab {
    /// Sets `UIKit.UITab.isHiddenByDefault`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHiddenByDefault", set))]
    pub fn set_is_hidden_by_default(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITab.allowsHiding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsHiding"))]
    pub fn allows_hiding(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITab.allowsHiding`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsHiding", set))]
    pub fn set_allows_hiding(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITab.hasVisiblePlacement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasVisiblePlacement"))]
    pub fn has_visible_placement(&self) -> bool {
        match self.absent {}
    }
}

/// `UIKit.UITabBar`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UITabBar", main_actor))]
pub struct UiTabBar {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTabBar {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTabBar {
    /// The value as a `UIKit.UIView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view(&self) -> UiView {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITabBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTabBar> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTabBar) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTabBar {
    /// `UIKit.UITabBar.items`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "items"))]
    pub fn items(&self) -> Option<Vec<UiTabBarItem>> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBar.items`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "items", set))]
    pub fn set_items(&self, value: Option<&[&UiTabBarItem]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBar.selectedItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedItem"))]
    pub fn selected_item(&self) -> Option<UiTabBarItem> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBar.selectedItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedItem", set))]
    pub fn set_selected_item(&self, value: Option<&UiTabBarItem>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBar.setItems(_:animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setItems(_:animated:)"))]
    pub fn set_items_animated(&self, items: Option<&[&UiTabBarItem]>, animated: bool) {
        let _ = (items, animated);
        match self.absent {}
    }

    /// `UIKit.UITabBar.beginCustomizingItems(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "beginCustomizingItems(_:)"))]
    pub fn begin_customizing_items(&self, items: &[&UiTabBarItem]) {
        let _ = items;
        match self.absent {}
    }

    /// `UIKit.UITabBar.endCustomizing(animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endCustomizing(animated:)"))]
    pub fn end_customizing(&self, animated: bool) -> bool {
        let _ = animated;
        match self.absent {}
    }

    /// `UIKit.UITabBar.isCustomizing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isCustomizing"))]
    pub fn is_customizing(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UITabBar.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor"))]
    pub fn tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBar.tintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tintColor", set))]
    pub fn set_tint_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }
}

impl UiTabBar {
    /// `UIKit.UITabBar.barTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "barTintColor"))]
    pub fn bar_tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBar.barTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "barTintColor", set))]
    pub fn set_bar_tint_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBar.unselectedItemTintColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "unselectedItemTintColor"))]
    pub fn unselected_item_tint_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBar.unselectedItemTintColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "unselectedItemTintColor", set)
    )]
    pub fn set_unselected_item_tint_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBar.backgroundImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundImage"))]
    pub fn background_image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBar.backgroundImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundImage", set))]
    pub fn set_background_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBar.selectionIndicatorImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionIndicatorImage"))]
    pub fn selection_indicator_image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBar.selectionIndicatorImage`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "selectionIndicatorImage", set)
    )]
    pub fn set_selection_indicator_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBar.shadowImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowImage"))]
    pub fn shadow_image(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBar.shadowImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowImage", set))]
    pub fn set_shadow_image(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }
}
