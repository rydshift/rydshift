// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `UIKit.UITabGroup.SidebarAppearance`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UITabGroup.SidebarAppearance")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTabGroupSidebarAppearance {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "inline"))]
    Inline,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "rootSection"))]
    RootSection,
}

/// `UIKit.UITab.Placement`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UITab.Placement"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTabPlacement {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "default"))]
    Default,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "optional"))]
    Optional,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "movable"))]
    Movable,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "pinned"))]
    Pinned,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fixed"))]
    Fixed,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "sidebarOnly"))]
    SidebarOnly,
}

/// `UIKit.UITabSidebarItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITabSidebarItem", main_actor)
)]
pub struct UiTabSidebarItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTabSidebarItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTabSidebarItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITabSidebarItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTabSidebarItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTabSidebarItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTabSidebarItem {
    /// `UIKit.UITabSidebarItem.configurationState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "configurationState"))]
    pub fn configuration_state(&self) -> UiCellConfigurationState {
        match self.absent {}
    }

    /// `UIKit.UITabSidebarItem.backgroundConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundConfiguration"))]
    pub fn background_configuration(&self) -> UiBackgroundConfiguration {
        match self.absent {}
    }

    /// Sets `UIKit.UITabSidebarItem.backgroundConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backgroundConfiguration", set)
    )]
    pub fn set_background_configuration(&self, value: &UiBackgroundConfiguration) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabSidebarItem.accessories`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessories"))]
    pub fn accessories(&self) -> Vec<UiCellAccessory> {
        match self.absent {}
    }

    /// Sets `UIKit.UITabSidebarItem.accessories`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessories", set))]
    pub fn set_accessories(&self, value: &[&UiCellAccessory]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITabSidebarItem.defaultContentConfiguration()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "defaultContentConfiguration()")
    )]
    pub fn default_content_configuration(&self) -> UiListContentConfiguration {
        match self.absent {}
    }

    /// `UIKit.UITabSidebarItem.defaultBackgroundConfiguration()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "defaultBackgroundConfiguration()")
    )]
    pub fn default_background_configuration(&self) -> UiBackgroundConfiguration {
        match self.absent {}
    }

    /// `UIKit.UITabSidebarItem.init(request:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(request:)"))]
    pub fn with_request(main: MainThread, request: &UiTabSidebarItemRequest) -> UiTabSidebarItem {
        let _ = request;
        main.never()
    }
}
