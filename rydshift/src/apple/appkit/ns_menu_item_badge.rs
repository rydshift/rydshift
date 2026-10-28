// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSMenuItemBadge`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSMenuItemBadge"))]
pub struct NsMenuItemBadge {
    pub(crate) absent: Absent,
}

impl Clone for NsMenuItemBadge {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMenuItemBadge {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSMenuItemBadge`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMenuItemBadge> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMenuItemBadge) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsMenuItemBadge {
    /// `AppKit.NSMenuItemBadge.updates(count:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "updates(count:)"))]
    pub fn updates(platform: Platform, item_count: isize) -> NsMenuItemBadge {
        let _ = item_count;
        platform.never()
    }

    /// `AppKit.NSMenuItemBadge.newItems(count:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "newItems(count:)"))]
    pub fn new_items(platform: Platform, item_count: isize) -> NsMenuItemBadge {
        let _ = item_count;
        platform.never()
    }

    /// `AppKit.NSMenuItemBadge.alerts(count:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "alerts(count:)"))]
    pub fn alerts(platform: Platform, item_count: isize) -> NsMenuItemBadge {
        let _ = item_count;
        platform.never()
    }

    /// `AppKit.NSMenuItemBadge.init(count:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(count:)"))]
    pub fn with_count(platform: Platform, item_count: isize) -> NsMenuItemBadge {
        let _ = item_count;
        platform.never()
    }

    /// `AppKit.NSMenuItemBadge.init(string:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(string:)"))]
    pub fn with_string(platform: Platform, string: &str) -> NsMenuItemBadge {
        let _ = string;
        platform.never()
    }

    /// `AppKit.NSMenuItemBadge.itemCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "itemCount"))]
    pub fn item_count(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSMenuItemBadge.type`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "type"))]
    pub fn type_(&self) -> NsMenuItemBadgeBadgeType {
        match self.absent {}
    }
}

/// `AppKit.NSMenuItemBadge.BadgeType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSMenuItemBadge.BadgeType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsMenuItemBadgeBadgeType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "updates"))]
    Updates,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "newItems"))]
    NewItems,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "alerts"))]
    Alerts,
}

/// `AppKit.NSMenuItemCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSMenuItemCell", main_actor)
)]
pub struct NsMenuItemCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsMenuItemCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsMenuItemCell {
    /// The value as a `AppKit.NSButtonCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_button_cell(&self) -> NsButtonCell {
        match self.absent {}
    }

    /// The value as a `AppKit.NSActionCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_action_cell(&self) -> NsActionCell {
        match self.absent {}
    }

    /// The value as a `AppKit.NSCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_cell(&self) -> NsCell {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSMenuItemCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMenuItemCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMenuItemCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}
