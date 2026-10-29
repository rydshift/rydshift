// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsToolbarItem {
    /// Sets `AppKit.NSToolbarItem.isBordered`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isBordered", set))]
    pub fn set_is_bordered(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSToolbarItem.backgroundTintColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backgroundTintColor", available = "macOS 26.0")
    )]
    pub fn background_tint_color(&self, since: SinceMacos26_0) -> Option<NsColor> {
        let _ = since;
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbarItem.backgroundTintColor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backgroundTintColor", set, available = "macOS 26.0")
    )]
    pub fn set_background_tint_color(&self, since: SinceMacos26_0, value: Option<&NsColor>) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `AppKit.NSToolbarItem.isNavigational`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isNavigational"))]
    pub fn is_navigational(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbarItem.isNavigational`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isNavigational", set))]
    pub fn set_is_navigational(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSToolbarItem.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbarItem.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view", set))]
    pub fn set_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSToolbarItem.isVisible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isVisible"))]
    pub fn is_visible(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSToolbarItem.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden"))]
    pub fn is_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbarItem.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden", set))]
    pub fn set_is_hidden(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

impl NsToolbarItem {
    /// `AppKit.NSToolbarItem.visibilityPriority`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "visibilityPriority"))]
    pub fn visibility_priority(&self) -> NsToolbarItemVisibilityPriority {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbarItem.visibilityPriority`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "visibilityPriority", set))]
    pub fn set_visibility_priority(&self, value: &NsToolbarItemVisibilityPriority) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSToolbarItem.validate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "validate()"))]
    pub fn validate(&self) {
        match self.absent {}
    }

    /// `AppKit.NSToolbarItem.autovalidates`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autovalidates"))]
    pub fn autovalidates(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSToolbarItem.autovalidates`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autovalidates", set))]
    pub fn set_autovalidates(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSToolbarItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsToolbarItem {
        main.never()
    }

    /// `AppKit.NSToolbarItem.validateMenuItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "validateMenuItem(_:)"))]
    pub fn validate_menu_item(&self, menu_item: &NsMenuItem) -> bool {
        let _ = menu_item;
        match self.absent {}
    }
}

/// `AppKit.NSToolbarItemGroup`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSToolbarItemGroup", main_actor)
)]
pub struct NsToolbarItemGroup {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsToolbarItemGroup {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsToolbarItemGroup {
    /// The value as a `AppKit.NSToolbarItem`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_toolbar_item(&self) -> NsToolbarItem {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSToolbarItemGroup`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsToolbarItemGroup> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsToolbarItemGroup) -> bool {
        let _ = other;
        match self.absent {}
    }
}
