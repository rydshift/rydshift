// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsAccessibilityElement {
    /// `AppKit.NSAccessibilityElement.accessibilityAddChildElement(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityAddChildElement(_:)")
    )]
    pub fn accessibility_add_child_element(&self, child_element: &NsAccessibilityElement) {
        let _ = child_element;
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.accessibilityFrameInParentSpace()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityFrameInParentSpace()")
    )]
    pub fn accessibility_frame_in_parent_space(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.setAccessibilityFrameInParentSpace(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityFrameInParentSpace(_:)")
    )]
    pub fn set_accessibility_frame_in_parent_space(
        &self,
        accessibility_frame_in_parent_space: CgRect,
    ) {
        let _ = accessibility_frame_in_parent_space;
        match self.absent {}
    }

    /// `AppKit.NSAccessibilityElement.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsAccessibilityElement {
        platform.never()
    }
}

/// `AppKit.NSAccessibility.FontAttributeKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSAccessibility.FontAttributeKey")
)]
pub struct NsAccessibilityFontAttributeKey {
    pub(crate) absent: Absent,
}

impl Clone for NsAccessibilityFontAttributeKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAccessibilityFontAttributeKey {
    /// `AppKit.NSAccessibility.FontAttributeKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsAccessibilityFontAttributeKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAccessibility.FontAttributeKey.fontName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fontName"))]
    pub fn font_name(platform: Platform) -> NsAccessibilityFontAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAccessibility.FontAttributeKey.fontFamily`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fontFamily"))]
    pub fn font_family(platform: Platform) -> NsAccessibilityFontAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAccessibility.FontAttributeKey.visibleName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "visibleName"))]
    pub fn visible_name(platform: Platform) -> NsAccessibilityFontAttributeKey {
        platform.never()
    }

    /// `AppKit.NSAccessibility.FontAttributeKey.fontSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "fontSize"))]
    pub fn font_size(platform: Platform) -> NsAccessibilityFontAttributeKey {
        platform.never()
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
