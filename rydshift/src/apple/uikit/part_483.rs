// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiViewContentMode {
    /// `UIKit.UIView.ContentMode.scaleToFill`.
    pub const SCALE_TO_FILL: UiViewContentMode = UiViewContentMode(0);

    /// `UIKit.UIView.ContentMode.scaleAspectFit`.
    pub const SCALE_ASPECT_FIT: UiViewContentMode = UiViewContentMode(1);

    /// `UIKit.UIView.ContentMode.scaleAspectFill`.
    pub const SCALE_ASPECT_FILL: UiViewContentMode = UiViewContentMode(2);

    /// `UIKit.UIView.ContentMode.redraw`.
    pub const REDRAW: UiViewContentMode = UiViewContentMode(3);

    /// `UIKit.UIView.ContentMode.center`.
    pub const CENTER: UiViewContentMode = UiViewContentMode(4);

    /// `UIKit.UIView.ContentMode.top`.
    pub const TOP: UiViewContentMode = UiViewContentMode(5);

    /// `UIKit.UIView.ContentMode.bottom`.
    pub const BOTTOM: UiViewContentMode = UiViewContentMode(6);

    /// `UIKit.UIView.ContentMode.left`.
    pub const LEFT: UiViewContentMode = UiViewContentMode(7);

    /// `UIKit.UIView.ContentMode.right`.
    pub const RIGHT: UiViewContentMode = UiViewContentMode(8);

    /// `UIKit.UIView.ContentMode.topLeft`.
    pub const TOP_LEFT: UiViewContentMode = UiViewContentMode(9);

    /// `UIKit.UIView.ContentMode.topRight`.
    pub const TOP_RIGHT: UiViewContentMode = UiViewContentMode(10);

    /// `UIKit.UIView.ContentMode.bottomLeft`.
    pub const BOTTOM_LEFT: UiViewContentMode = UiViewContentMode(11);

    /// `UIKit.UIView.ContentMode.bottomRight`.
    pub const BOTTOM_RIGHT: UiViewContentMode = UiViewContentMode(12);
}

/// `UIKit.UIViewController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIViewController", main_actor)
)]
pub struct UiViewController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiViewController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiViewController {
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

    /// The value, where `object` is a `UIKit.UIViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiViewController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiViewController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiViewController {
    /// `UIKit.UIViewController.unregisterForTraitChanges(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "unregisterForTraitChanges(_:)")
    )]
    pub fn unregister_for_trait_changes(&self, registration: &AnyUiTraitChangeRegistration) {
        let _ = registration;
        match self.absent {}
    }

    /// `UIKit.UIViewController.traitOverrides`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "traitOverrides"))]
    pub fn trait_overrides(&self) -> UiTraitOverrides {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.traitOverrides`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "traitOverrides", set))]
    pub fn set_trait_overrides(&self, value: &UiTraitOverrides) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.setContentScrollView(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setContentScrollView(_:)"))]
    pub fn set_content_scroll_view(&self, scroll_view: Option<&UiScrollView>) {
        let _ = scroll_view;
        match self.absent {}
    }

    /// `UIKit.UIViewController.contentUnavailableConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentUnavailableConfiguration")
    )]
    pub fn content_unavailable_configuration(&self) -> Option<AnyUiContentConfiguration> {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.contentUnavailableConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentUnavailableConfiguration", set)
    )]
    pub fn set_content_unavailable_configuration(&self, value: Option<&AnyUiContentConfiguration>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.contentUnavailableConfigurationState`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentUnavailableConfigurationState")
    )]
    pub fn content_unavailable_configuration_state(
        &self,
    ) -> UiContentUnavailableConfigurationState {
        match self.absent {}
    }

    /// `UIKit.UIViewController.updateContentUnavailableConfiguration(using:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "updateContentUnavailableConfiguration(using:)")
    )]
    pub fn update_content_unavailable_configuration(
        &self,
        state: &UiContentUnavailableConfigurationState,
    ) {
        let _ = state;
        match self.absent {}
    }

    /// `UIKit.UIViewController.tabBarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabBarItem"))]
    pub fn tab_bar_item(&self) -> Option<UiTabBarItem> {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.tabBarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabBarItem", set))]
    pub fn set_tab_bar_item(&self, value: Option<&UiTabBarItem>) {
        let _ = value;
        match self.absent {}
    }
}
