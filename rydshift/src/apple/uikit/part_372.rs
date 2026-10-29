// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `UIKit.UITab.Placement`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UITab.Placement"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTabPlacement(pub isize);

impl UiTabPlacement {
    /// `UIKit.UITab.Placement.automatic`.
    pub const AUTOMATIC: UiTabPlacement = UiTabPlacement(0);

    /// `UIKit.UITab.Placement.default`.
    pub const DEFAULT: UiTabPlacement = UiTabPlacement(1);

    /// `UIKit.UITab.Placement.optional`.
    pub const OPTIONAL: UiTabPlacement = UiTabPlacement(2);

    /// `UIKit.UITab.Placement.movable`.
    pub const MOVABLE: UiTabPlacement = UiTabPlacement(3);

    /// `UIKit.UITab.Placement.pinned`.
    pub const PINNED: UiTabPlacement = UiTabPlacement(4);

    /// `UIKit.UITab.Placement.fixed`.
    pub const FIXED: UiTabPlacement = UiTabPlacement(5);

    /// `UIKit.UITab.Placement.sidebarOnly`.
    pub const SIDEBAR_ONLY: UiTabPlacement = UiTabPlacement(6);
}
