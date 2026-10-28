// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMenu {
    /// `AppKit.NSMenu.setAccessibilityZoomButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityZoomButton(_:)")
    )]
    pub fn set_accessibility_zoom_button(&self, accessibility_zoom_button: Option<&NsObject>) {
        let _ = accessibility_zoom_button;
        match self.absent {}
    }

    /// `AppKit.NSMenu.setAccessibilityMinimizeButton(_:)`.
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

    /// `AppKit.NSMenu.isAccessibilityMinimized()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityMinimized()"))]
    pub fn is_accessibility_minimized(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMenu.setAccessibilityMinimized(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityMinimized(_:)")
    )]
    pub fn set_accessibility_minimized(&self, accessibility_minimized: bool) {
        let _ = accessibility_minimized;
        match self.absent {}
    }

    /// `AppKit.NSMenu.accessibilityCustomActions()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityCustomActions()")
    )]
    pub fn accessibility_custom_actions(&self) -> Option<Vec<NsAccessibilityCustomAction>> {
        match self.absent {}
    }

    /// `AppKit.NSMenu.setAccessibilityCustomActions(_:)`.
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

    /// `AppKit.NSMenu.appearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "appearance"))]
    pub fn appearance(&self) -> Option<NsAppearance> {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenu.appearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "appearance", set))]
    pub fn set_appearance(&self, value: Option<&NsAppearance>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenu.effectiveAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "effectiveAppearance"))]
    pub fn effective_appearance(&self) -> NsAppearance {
        match self.absent {}
    }

    /// `AppKit.NSMenu.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> Option<NsUserInterfaceItemIdentifier> {
        match self.absent {}
    }
}

impl NsMenu {
    /// Sets `AppKit.NSMenu.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier", set))]
    pub fn set_identifier(&self, value: Option<&NsUserInterfaceItemIdentifier>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenu.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `any AppKit.NSMenuDelegate`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSMenuDelegate"))]
pub struct AnyNsMenuDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsMenuDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsMenuDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsMenuDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsMenuDelegate {
    /// An object that conforms to `AppKit.NSMenuDelegate` by `value`'s impl of `NsMenuDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsMenuDelegate>(main: MainThread, value: T) -> AnyNsMenuDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSMenuDelegate`, which a type conforms to through an adapter: `AnyNsMenuDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSMenuDelegate"))]
pub trait NsMenuDelegate: Sized + 'static {
    optional_requirement!("confinementRect(for:on:)" fn confinement_rect(&self, main: MainThread, menu: NsMenu, screen: Option<NsScreen>) -> CgRect);
    optional_requirement!("menuDidClose(_:)" fn menu_did_close(&self, main: MainThread, menu: NsMenu));
    optional_requirement!("menuNeedsUpdate(_:)" fn menu_needs_update(&self, main: MainThread, menu: NsMenu));
    optional_requirement!("menu(_:update:at:shouldCancel:)" fn menu_update_at_should_cancel(&self, main: MainThread, menu: NsMenu, item: NsMenuItem, index: isize, should_cancel: bool) -> bool);
    optional_requirement!("menu(_:willHighlight:)" fn menu_will_highlight(&self, main: MainThread, menu: NsMenu, item: Option<NsMenuItem>));
    optional_requirement!("menuWillOpen(_:)" fn menu_will_open(&self, main: MainThread, menu: NsMenu));
    optional_requirement!("numberOfItems(in:)" fn number_of_items(&self, main: MainThread, menu: NsMenu) -> isize);
}

/// `AppKit.NSMenuItem`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSMenuItem"))]
pub struct NsMenuItem {
    pub(crate) absent: Absent,
}

impl Clone for NsMenuItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMenuItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSMenuItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMenuItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMenuItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}
