// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UITabBarController.Mode`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UITabBarController.Mode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTabBarControllerMode(pub isize);

impl UiTabBarControllerMode {
    /// `UIKit.UITabBarController.Mode.automatic`.
    pub const AUTOMATIC: UiTabBarControllerMode = UiTabBarControllerMode(0);

    /// `UIKit.UITabBarController.Mode.tabBar`.
    pub const TAB_BAR: UiTabBarControllerMode = UiTabBarControllerMode(1);

    /// `UIKit.UITabBarController.Mode.tabSidebar`.
    pub const TAB_SIDEBAR: UiTabBarControllerMode = UiTabBarControllerMode(2);
}

/// `UIKit.UITabBarController.Sidebar`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITabBarController.Sidebar", main_actor)
)]
pub struct UiTabBarControllerSidebar {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTabBarControllerSidebar {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTabBarControllerSidebar {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITabBarController.Sidebar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTabBarControllerSidebar> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTabBarControllerSidebar) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTabBarControllerSidebar {
    /// `UIKit.UITabBarController.Sidebar.headerContentConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "headerContentConfiguration")
    )]
    pub fn header_content_configuration(&self) -> Option<AnyUiContentConfiguration> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarController.Sidebar.headerContentConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "headerContentConfiguration", set)
    )]
    pub fn set_header_content_configuration(&self, value: Option<&AnyUiContentConfiguration>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarController.Sidebar.footerContentConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "footerContentConfiguration")
    )]
    pub fn footer_content_configuration(&self) -> Option<AnyUiContentConfiguration> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarController.Sidebar.footerContentConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "footerContentConfiguration", set)
    )]
    pub fn set_footer_content_configuration(&self, value: Option<&AnyUiContentConfiguration>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarController.Sidebar.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiTabBarControllerSidebarDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarController.Sidebar.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiTabBarControllerSidebarDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarController.Sidebar.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden"))]
    pub fn is_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarController.Sidebar.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden", set))]
    pub fn set_is_hidden(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarController.Sidebar.preferredLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredLayout"))]
    pub fn preferred_layout(&self) -> UiTabBarControllerSidebarLayout {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarController.Sidebar.preferredLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredLayout", set))]
    pub fn set_preferred_layout(&self, value: UiTabBarControllerSidebarLayout) {
        let _ = value;
        match self.absent {}
    }
}

impl UiTabBarControllerSidebar {
    /// `UIKit.UITabBarController.Sidebar.navigationOverflowItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "navigationOverflowItems",
            available = "iOS 18.2, macCatalyst 18.2"
        )
    )]
    pub fn navigation_overflow_items(
        &self,
        since: SinceIos18_2Catalyst18_2,
    ) -> Option<UiDeferredMenuElement> {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarController.Sidebar.navigationOverflowItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "navigationOverflowItems",
            set,
            available = "iOS 18.2, macCatalyst 18.2"
        )
    )]
    pub fn set_navigation_overflow_items(
        &self,
        since: SinceIos18_2Catalyst18_2,
        value: Option<&UiDeferredMenuElement>,
    ) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.UITabBarController.Sidebar.bottomBarView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottomBarView"))]
    pub fn bottom_bar_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabBarController.Sidebar.bottomBarView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottomBarView", set))]
    pub fn set_bottom_bar_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabBarController.Sidebar.reconfigureItem(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reconfigureItem(for:)"))]
    pub fn reconfigure_item(&self, tab: &UiTab) {
        let _ = tab;
        match self.absent {}
    }
}

/// `any UIKit.UITabBarController.Sidebar.Animating`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITabBarController.Sidebar.Animating", main_actor)
)]
pub struct AnyUiTabBarControllerSidebarAnimating {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTabBarControllerSidebarAnimating {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTabBarControllerSidebarAnimating {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTabBarControllerSidebarAnimating) -> bool {
        let _ = other;
        match self.absent {}
    }
}
