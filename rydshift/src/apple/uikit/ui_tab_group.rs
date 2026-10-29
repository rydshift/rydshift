// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UITabGroup`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UITabGroup", main_actor))]
pub struct UiTabGroup {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTabGroup {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTabGroup {
    /// The value as a `UIKit.UITab`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_tab(&self) -> UiTab {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITabGroup`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTabGroup> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTabGroup) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTabGroup {
    /// `UIKit.UITabGroup.selectedChild`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedChild"))]
    pub fn selected_child(&self) -> Option<UiTab> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabGroup.selectedChild`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedChild", set))]
    pub fn set_selected_child(&self, value: Option<&UiTab>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabGroup.defaultChildIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "defaultChildIdentifier"))]
    pub fn default_child_identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabGroup.defaultChildIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "defaultChildIdentifier", set)
    )]
    pub fn set_default_child_identifier(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabGroup.children`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "children"))]
    pub fn children(&self) -> Vec<UiTab> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabGroup.children`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "children", set))]
    pub fn set_children(&self, value: &[&UiTab]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabGroup.displayOrderIdentifiers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayOrderIdentifiers"))]
    pub fn display_order_identifiers(&self) -> Vec<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabGroup.displayOrderIdentifiers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "displayOrderIdentifiers", set)
    )]
    pub fn set_display_order_identifiers(&self, value: &[&str]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabGroup.allowsReordering`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsReordering"))]
    pub fn allows_reordering(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITabGroup.allowsReordering`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsReordering", set))]
    pub fn set_allows_reordering(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl UiTabGroup {
    /// `UIKit.UITabGroup.displayOrder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayOrder"))]
    pub fn display_order(&self) -> Vec<UiTab> {
        match self.absent {}
    }

    /// `UIKit.UITabGroup.tab(forIdentifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tab(forIdentifier:)"))]
    pub fn tab(&self, identifier: &str) -> Option<UiTab> {
        let _ = identifier;
        match self.absent {}
    }

    /// `UIKit.UITabGroup.managingNavigationController`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "managingNavigationController")
    )]
    pub fn managing_navigation_controller(&self) -> Option<UiNavigationController> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabGroup.managingNavigationController`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "managingNavigationController", set)
    )]
    pub fn set_managing_navigation_controller(&self, value: Option<&UiNavigationController>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabGroup.sidebarActions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sidebarActions"))]
    pub fn sidebar_actions(&self) -> Vec<UiAction> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabGroup.sidebarActions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sidebarActions", set))]
    pub fn set_sidebar_actions(&self, value: &[&UiAction]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabGroup.sidebarAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sidebarAppearance"))]
    pub fn sidebar_appearance(&self) -> UiTabGroupSidebarAppearance {
        match self.absent {}
    }

    /// Sets `UIKit.UITabGroup.sidebarAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sidebarAppearance", set))]
    pub fn set_sidebar_appearance(&self, value: UiTabGroupSidebarAppearance) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabGroup.isSidebarDestination`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "isSidebarDestination",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn is_sidebar_destination(&self, since: SinceIos26_0Catalyst26_0) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UITabGroup.isSidebarDestination`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "isSidebarDestination",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_is_sidebar_destination(&self, since: SinceIos26_0Catalyst26_0, value: bool) {
        let _ = (since, value);
        match self.absent {}
    }
}

impl UiTabGroup {
    /// `UIKit.UITabGroup.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTabGroup {
        main.never()
    }
}

/// `UIKit.UITabGroup.SidebarAppearance`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UITabGroup.SidebarAppearance")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTabGroupSidebarAppearance(pub usize);

impl UiTabGroupSidebarAppearance {
    /// `UIKit.UITabGroup.SidebarAppearance.automatic`.
    pub const AUTOMATIC: UiTabGroupSidebarAppearance = UiTabGroupSidebarAppearance(0);

    /// `UIKit.UITabGroup.SidebarAppearance.inline`.
    pub const INLINE: UiTabGroupSidebarAppearance = UiTabGroupSidebarAppearance(1);

    /// `UIKit.UITabGroup.SidebarAppearance.rootSection`.
    pub const ROOT_SECTION: UiTabGroupSidebarAppearance = UiTabGroupSidebarAppearance(2);
}
