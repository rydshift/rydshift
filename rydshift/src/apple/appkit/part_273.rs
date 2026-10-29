// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMenuItem {
    /// `AppKit.NSMenuItem.setAccessibilityDefaultButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityDefaultButton(_:)")
    )]
    pub fn set_accessibility_default_button(
        &self,
        accessibility_default_button: Option<&NsObject>,
    ) {
        let _ = accessibility_default_button;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.setAccessibilityCloseButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityCloseButton(_:)")
    )]
    pub fn set_accessibility_close_button(&self, accessibility_close_button: Option<&NsObject>) {
        let _ = accessibility_close_button;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.setAccessibilityZoomButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityZoomButton(_:)")
    )]
    pub fn set_accessibility_zoom_button(&self, accessibility_zoom_button: Option<&NsObject>) {
        let _ = accessibility_zoom_button;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.setAccessibilityMinimizeButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityMinimizeButton(_:)")
    )]
    pub fn set_accessibility_minimize_button(
        &self,
        accessibility_minimize_button: Option<&NsObject>,
    ) {
        let _ = accessibility_minimize_button;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.isAccessibilityMinimized()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityMinimized()"))]
    pub fn is_accessibility_minimized(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.setAccessibilityMinimized(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityMinimized(_:)")
    )]
    pub fn set_accessibility_minimized(&self, accessibility_minimized: bool) {
        let _ = accessibility_minimized;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.accessibilityCustomActions()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityCustomActions()")
    )]
    pub fn accessibility_custom_actions(&self) -> Option<Vec<NsAccessibilityCustomAction>> {
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.setAccessibilityCustomActions(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityCustomActions(_:)")
    )]
    pub fn set_accessibility_custom_actions(
        &self,
        accessibility_custom_actions: Option<&[&NsAccessibilityCustomAction]>,
    ) {
        let _ = accessibility_custom_actions;
        match self.absent {}
    }

    /// `AppKit.NSMenuItem.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> Option<NsUserInterfaceItemIdentifier> {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenuItem.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier", set))]
    pub fn set_identifier(&self, value: Option<&NsUserInterfaceItemIdentifier>) {
        let _ = value;
        match self.absent {}
    }
}

impl NsMenuItem {
    /// `AppKit.NSMenuItem.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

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
    rydshift_tool::apple(raw = "AppKit.NSMenuItemBadge.BadgeType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsMenuItemBadgeBadgeType(pub isize);

impl NsMenuItemBadgeBadgeType {
    /// `AppKit.NSMenuItemBadge.BadgeType.none`.
    pub const NONE: NsMenuItemBadgeBadgeType = NsMenuItemBadgeBadgeType(0);

    /// `AppKit.NSMenuItemBadge.BadgeType.updates`.
    pub const UPDATES: NsMenuItemBadgeBadgeType = NsMenuItemBadgeBadgeType(1);

    /// `AppKit.NSMenuItemBadge.BadgeType.newItems`.
    pub const NEW_ITEMS: NsMenuItemBadgeBadgeType = NsMenuItemBadgeBadgeType(2);

    /// `AppKit.NSMenuItemBadge.BadgeType.alerts`.
    pub const ALERTS: NsMenuItemBadgeBadgeType = NsMenuItemBadgeBadgeType(3);
}
