// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `UIKit.UITabSidebarItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTabSidebarItem {
        main.never()
    }
}

/// `UIKit.UITabSidebarItem.Request`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITabSidebarItem.Request", main_actor)
)]
pub struct UiTabSidebarItemRequest {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTabSidebarItemRequest {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTabSidebarItemRequest {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITabSidebarItem.Request`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTabSidebarItemRequest> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTabSidebarItemRequest) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTabSidebarItemRequest {
    /// `UIKit.UITabSidebarItem.Request.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTabSidebarItemRequest {
        main.never()
    }
}
