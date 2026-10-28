// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `Foundation.AttributeScopes.AppKitAttributes`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "Foundation.AttributeScopes.AppKitAttributes")
)]
pub struct AttributeScopesAppKitAttributes {
    pub(crate) absent: Absent,
}

impl Clone for AttributeScopesAppKitAttributes {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AttributeScopesAppKitAttributes {
    /// `AppKit.AttributeScopes.AppKitAttributes.foundation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "foundation", module = "AppKit")
    )]
    pub fn foundation(&self) -> AttributeScopesFoundationAttributes {
        match self.absent {}
    }
}

/// `AppKit.NSAccessibility`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "AppKit.NSAccessibility"))]
pub struct NsAccessibility {
    pub(crate) absent: Absent,
}

impl Clone for NsAccessibility {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAccessibility {
    /// `AppKit.NSAccessibility.ErrorCodeExceptionInfo`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "ErrorCodeExceptionInfo")
    )]
    pub fn error_code_exception_info(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSAccessibility.screenRect(fromView:rect:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "screenRect(fromView:rect:)")
    )]
    pub fn screen_rect(platform: Platform, parent_view: &NsView, frame: CgRect) -> CgRect {
        let _ = (parent_view, frame);
        platform.never()
    }

    /// `AppKit.NSAccessibility.screenPoint(fromView:point:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "screenPoint(fromView:point:)")
    )]
    pub fn screen_point(platform: Platform, parent_view: &NsView, point: CgPoint) -> CgPoint {
        let _ = (parent_view, point);
        platform.never()
    }

    /// `AppKit.NSAccessibility.setMayContainProtectedContent(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "setMayContainProtectedContent(_:)")
    )]
    pub fn set_may_contain_protected_content(platform: Platform, flag: bool) -> bool {
        let _ = flag;
        platform.never()
    }

    /// `AppKit.NSAccessibility.post(element:notification:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "post(element:notification:)")
    )]
    pub fn post(
        platform: Platform,
        element: &NsObject,
        notification: &NsAccessibilityNotification,
    ) {
        let _ = (element, notification);
        platform.never()
    }
}

/// `AppKit.NSAccessibility.Action`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSAccessibility.Action")
)]
pub struct NsAccessibilityAction {
    pub(crate) absent: Absent,
}

impl Clone for NsAccessibilityAction {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAccessibilityAction {
    /// `AppKit.NSAccessibility.Action.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsAccessibilityAction {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAccessibility.Action.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsAccessibilityAction {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSAccessibility.Action.press`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "press"))]
    pub fn press(platform: Platform) -> NsAccessibilityAction {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Action.increment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "increment"))]
    pub fn increment(platform: Platform) -> NsAccessibilityAction {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Action.decrement`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "decrement"))]
    pub fn decrement(platform: Platform) -> NsAccessibilityAction {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Action.confirm`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "confirm"))]
    pub fn confirm(platform: Platform) -> NsAccessibilityAction {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Action.pick`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "pick"))]
    pub fn pick(platform: Platform) -> NsAccessibilityAction {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Action.cancel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cancel"))]
    pub fn cancel(platform: Platform) -> NsAccessibilityAction {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Action.raise`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "raise"))]
    pub fn raise(platform: Platform) -> NsAccessibilityAction {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Action.showMenu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "showMenu"))]
    pub fn show_menu(platform: Platform) -> NsAccessibilityAction {
        platform.never()
    }
}

impl NsAccessibilityAction {
    /// `AppKit.NSAccessibility.Action.delete`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "delete"))]
    pub fn delete(platform: Platform) -> NsAccessibilityAction {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Action.scrollToVisibleAction`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "scrollToVisibleAction", available = "macOS 26.0")
    )]
    pub fn scroll_to_visible_action(
        platform: Platform,
        since: SinceMacos26_0,
    ) -> NsAccessibilityAction {
        let _ = since;
        platform.never()
    }

    /// `AppKit.NSAccessibility.Action.showAlternateUI`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "showAlternateUI"))]
    pub fn show_alternate_ui(platform: Platform) -> NsAccessibilityAction {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Action.showDefaultUI`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "showDefaultUI"))]
    pub fn show_default_ui(platform: Platform) -> NsAccessibilityAction {
        platform.never()
    }

    /// `AppKit.NSAccessibility.Action.description`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "description"))]
    pub fn description(&self) -> Option<String> {
        match self.absent {}
    }
}

/// `AppKit.NSAccessibility.AnnotationAttributeKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSAccessibility.AnnotationAttributeKey")
)]
pub struct NsAccessibilityAnnotationAttributeKey {
    pub(crate) absent: Absent,
}

impl Clone for NsAccessibilityAnnotationAttributeKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
