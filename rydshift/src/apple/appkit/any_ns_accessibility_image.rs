// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any AppKit.NSAccessibilityImage`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSAccessibilityImage")
)]
pub struct AnyNsAccessibilityImage {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsAccessibilityImage {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsAccessibilityImage {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsAccessibilityImage) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any AppKit.NSAccessibilityLayoutArea`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSAccessibilityLayoutArea")
)]
pub struct AnyNsAccessibilityLayoutArea {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsAccessibilityLayoutArea {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsAccessibilityLayoutArea {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsAccessibilityLayoutArea) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any AppKit.NSAccessibilityLayoutItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSAccessibilityLayoutItem")
)]
pub struct AnyNsAccessibilityLayoutItem {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsAccessibilityLayoutItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsAccessibilityLayoutItem {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsAccessibilityLayoutItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any AppKit.NSAccessibilityList`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSAccessibilityList")
)]
pub struct AnyNsAccessibilityList {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsAccessibilityList {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsAccessibilityList {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsAccessibilityList) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any AppKit.NSAccessibilityNavigableStaticText`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSAccessibilityNavigableStaticText")
)]
pub struct AnyNsAccessibilityNavigableStaticText {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsAccessibilityNavigableStaticText {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsAccessibilityNavigableStaticText {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsAccessibilityNavigableStaticText) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSAccessibility.Notification`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSAccessibility.Notification")
)]
pub struct NsAccessibilityNotification {
    pub(crate) absent: Absent,
}

impl Clone for NsAccessibilityNotification {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAccessibilityNotification {
    /// `AppKit.NSAccessibility.Notification.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsAccessibilityNotification {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.mainWindowChanged`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "mainWindowChanged"))]
    pub fn main_window_changed(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.focusedWindowChanged`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "focusedWindowChanged")
    )]
    pub fn focused_window_changed(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.focusedUIElementChanged`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "focusedUIElementChanged")
    )]
    pub fn focused_ui_element_changed(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.applicationActivated`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "applicationActivated")
    )]
    pub fn application_activated(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.applicationDeactivated`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "applicationDeactivated")
    )]
    pub fn application_deactivated(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.applicationHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "applicationHidden"))]
    pub fn application_hidden(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.applicationShown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "applicationShown"))]
    pub fn application_shown(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.windowCreated`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "windowCreated"))]
    pub fn window_created(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Notification.windowMoved`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "windowMoved"))]
    pub fn window_moved(platform: Platform) -> NsAccessibilityNotification {
        platform.never()
    }
}
