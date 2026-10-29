// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsWindow {
    /// `AppKit.NSWindow.setAccessibilityDocument(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityDocument(_:)")
    )]
    pub fn set_accessibility_document(&self, accessibility_document: Option<&str>) {
        let _ = accessibility_document;
        match self.absent {}
    }

    /// `AppKit.NSWindow.setAccessibilityDefaultButton(_:)`.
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

    /// `AppKit.NSWindow.setAccessibilityCloseButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityCloseButton(_:)")
    )]
    pub fn set_accessibility_close_button(&self, accessibility_close_button: Option<&NsObject>) {
        let _ = accessibility_close_button;
        match self.absent {}
    }

    /// `AppKit.NSWindow.setAccessibilityZoomButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityZoomButton(_:)")
    )]
    pub fn set_accessibility_zoom_button(&self, accessibility_zoom_button: Option<&NsObject>) {
        let _ = accessibility_zoom_button;
        match self.absent {}
    }

    /// `AppKit.NSWindow.setAccessibilityMinimizeButton(_:)`.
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

    /// `AppKit.NSWindow.isAccessibilityMinimized()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityMinimized()"))]
    pub fn is_accessibility_minimized(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWindow.setAccessibilityMinimized(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityMinimized(_:)")
    )]
    pub fn set_accessibility_minimized(&self, accessibility_minimized: bool) {
        let _ = accessibility_minimized;
        match self.absent {}
    }

    /// `AppKit.NSWindow.accessibilityCustomActions()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityCustomActions()")
    )]
    pub fn accessibility_custom_actions(&self) -> Option<Vec<NsAccessibilityCustomAction>> {
        match self.absent {}
    }

    /// `AppKit.NSWindow.setAccessibilityCustomActions(_:)`.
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

    /// `AppKit.NSWindow.animator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "animator()"))]
    pub fn animator(&self) -> NsWindow {
        match self.absent {}
    }
}

impl NsWindow {
    /// `AppKit.NSWindow.appearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "appearance"))]
    pub fn appearance(&self) -> Option<NsAppearance> {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.appearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "appearance", set))]
    pub fn set_appearance(&self, value: Option<&NsAppearance>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.effectiveAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "effectiveAppearance"))]
    pub fn effective_appearance(&self) -> NsAppearance {
        match self.absent {}
    }

    /// `AppKit.NSWindow.validateMenuItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "validateMenuItem(_:)"))]
    pub fn validate_menu_item(&self, menu_item: &NsMenuItem) -> bool {
        let _ = menu_item;
        match self.absent {}
    }

    /// `AppKit.NSWindow.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> Option<NsUserInterfaceItemIdentifier> {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier", set))]
    pub fn set_identifier(&self, value: Option<&NsUserInterfaceItemIdentifier>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.validateUserInterfaceItem(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "validateUserInterfaceItem(_:)")
    )]
    pub fn validate_user_interface_item(&self, item: &AnyNsValidatedUserInterfaceItem) -> bool {
        let _ = item;
        match self.absent {}
    }
}

/// `AppKit.NSWindow.AnimationBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSWindow.AnimationBehavior")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsWindowAnimationBehavior(pub isize);

impl NsWindowAnimationBehavior {
    /// `AppKit.NSWindow.AnimationBehavior.default`.
    pub const DEFAULT: NsWindowAnimationBehavior = NsWindowAnimationBehavior(0);

    /// `AppKit.NSWindow.AnimationBehavior.none`.
    pub const NONE: NsWindowAnimationBehavior = NsWindowAnimationBehavior(2);

    /// `AppKit.NSWindow.AnimationBehavior.documentWindow`.
    pub const DOCUMENT_WINDOW: NsWindowAnimationBehavior = NsWindowAnimationBehavior(3);

    /// `AppKit.NSWindow.AnimationBehavior.utilityWindow`.
    pub const UTILITY_WINDOW: NsWindowAnimationBehavior = NsWindowAnimationBehavior(4);

    /// `AppKit.NSWindow.AnimationBehavior.alertPanel`.
    pub const ALERT_PANEL: NsWindowAnimationBehavior = NsWindowAnimationBehavior(5);
}

/// `AppKit.NSWindow.BackingStoreType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSWindow.BackingStoreType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsWindowBackingStoreType(pub usize);

impl NsWindowBackingStoreType {
    /// `AppKit.NSWindow.BackingStoreType.buffered`.
    pub const BUFFERED: NsWindowBackingStoreType = NsWindowBackingStoreType(2);
}

/// `AppKit.NSWindow.ButtonType`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSWindow.ButtonType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsWindowButtonType(pub usize);

impl NsWindowButtonType {
    /// `AppKit.NSWindow.ButtonType.closeButton`.
    pub const CLOSE_BUTTON: NsWindowButtonType = NsWindowButtonType(0);

    /// `AppKit.NSWindow.ButtonType.miniaturizeButton`.
    pub const MINIATURIZE_BUTTON: NsWindowButtonType = NsWindowButtonType(1);

    /// `AppKit.NSWindow.ButtonType.zoomButton`.
    pub const ZOOM_BUTTON: NsWindowButtonType = NsWindowButtonType(2);

    /// `AppKit.NSWindow.ButtonType.toolbarButton`.
    pub const TOOLBAR_BUTTON: NsWindowButtonType = NsWindowButtonType(3);

    /// `AppKit.NSWindow.ButtonType.documentIconButton`.
    pub const DOCUMENT_ICON_BUTTON: NsWindowButtonType = NsWindowButtonType(4);

    /// `AppKit.NSWindow.ButtonType.documentVersionsButton`.
    pub const DOCUMENT_VERSIONS_BUTTON: NsWindowButtonType = NsWindowButtonType(6);
}

/// `AppKit.NSWindow.CollectionBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSWindow.CollectionBehavior", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsWindowCollectionBehavior(pub usize);

impl std::ops::BitOr for NsWindowCollectionBehavior {
    type Output = NsWindowCollectionBehavior;

    fn bitor(self, other: NsWindowCollectionBehavior) -> NsWindowCollectionBehavior {
        NsWindowCollectionBehavior(self.0 | other.0)
    }
}
