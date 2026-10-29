// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsApplication {
    /// `AppKit.NSApplication.setAccessibilityProxy(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityProxy(_:)"))]
    pub fn set_accessibility_proxy(&self, accessibility_proxy: Option<&NsObject>) {
        let _ = accessibility_proxy;
        match self.absent {}
    }

    /// `AppKit.NSApplication.isAccessibilityMain()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityMain()"))]
    pub fn is_accessibility_main(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityMain(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityMain(_:)"))]
    pub fn set_accessibility_main(&self, accessibility_main: bool) {
        let _ = accessibility_main;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityFullScreenButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityFullScreenButton(_:)")
    )]
    pub fn set_accessibility_full_screen_button(
        &self,
        accessibility_full_screen_button: Option<&NsObject>,
    ) {
        let _ = accessibility_full_screen_button;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityGrowArea(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityGrowArea(_:)")
    )]
    pub fn set_accessibility_grow_area(&self, accessibility_grow_area: Option<&NsObject>) {
        let _ = accessibility_grow_area;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilityDocument()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityDocument()"))]
    pub fn accessibility_document(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityDocument(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityDocument(_:)")
    )]
    pub fn set_accessibility_document(&self, accessibility_document: Option<&str>) {
        let _ = accessibility_document;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityDefaultButton(_:)`.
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

    /// `AppKit.NSApplication.setAccessibilityCloseButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityCloseButton(_:)")
    )]
    pub fn set_accessibility_close_button(&self, accessibility_close_button: Option<&NsObject>) {
        let _ = accessibility_close_button;
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityZoomButton(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityZoomButton(_:)")
    )]
    pub fn set_accessibility_zoom_button(&self, accessibility_zoom_button: Option<&NsObject>) {
        let _ = accessibility_zoom_button;
        match self.absent {}
    }
}

impl NsApplication {
    /// `AppKit.NSApplication.setAccessibilityMinimizeButton(_:)`.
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

    /// `AppKit.NSApplication.isAccessibilityMinimized()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityMinimized()"))]
    pub fn is_accessibility_minimized(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityMinimized(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityMinimized(_:)")
    )]
    pub fn set_accessibility_minimized(&self, accessibility_minimized: bool) {
        let _ = accessibility_minimized;
        match self.absent {}
    }

    /// `AppKit.NSApplication.accessibilityCustomActions()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityCustomActions()")
    )]
    pub fn accessibility_custom_actions(&self) -> Option<Vec<NsAccessibilityCustomAction>> {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setAccessibilityCustomActions(_:)`.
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

    /// `AppKit.NSApplication.validateMenuItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "validateMenuItem(_:)"))]
    pub fn validate_menu_item(&self, menu_item: &NsMenuItem) -> bool {
        let _ = menu_item;
        match self.absent {}
    }

    /// `AppKit.NSApplication.validateUserInterfaceItem(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "validateUserInterfaceItem(_:)")
    )]
    pub fn validate_user_interface_item(&self, item: &AnyNsValidatedUserInterfaceItem) -> bool {
        let _ = item;
        match self.absent {}
    }
}

/// `AppKit.NSApplication.AboutPanelOptionKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSApplication.AboutPanelOptionKey")
)]
pub struct NsApplicationAboutPanelOptionKey {
    pub(crate) absent: Absent,
}

impl Clone for NsApplicationAboutPanelOptionKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsApplicationAboutPanelOptionKey {
    /// `AppKit.NSApplication.AboutPanelOptionKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: &str) -> NsApplicationAboutPanelOptionKey {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSApplication.AboutPanelOptionKey.credits`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "credits", main_actor)
    )]
    pub fn credits(main: MainThread) -> NsApplicationAboutPanelOptionKey {
        main.never()
    }

    /// `AppKit.NSApplication.AboutPanelOptionKey.applicationName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "applicationName", main_actor)
    )]
    pub fn application_name(main: MainThread) -> NsApplicationAboutPanelOptionKey {
        main.never()
    }

    /// `AppKit.NSApplication.AboutPanelOptionKey.applicationIcon`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "applicationIcon", main_actor)
    )]
    pub fn application_icon(main: MainThread) -> NsApplicationAboutPanelOptionKey {
        main.never()
    }

    /// `AppKit.NSApplication.AboutPanelOptionKey.version`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "version", main_actor)
    )]
    pub fn version(main: MainThread) -> NsApplicationAboutPanelOptionKey {
        main.never()
    }

    /// `AppKit.NSApplication.AboutPanelOptionKey.applicationVersion`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "applicationVersion", main_actor)
    )]
    pub fn application_version(main: MainThread) -> NsApplicationAboutPanelOptionKey {
        main.never()
    }
}

/// `AppKit.NSApplication.ActivationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSApplication.ActivationOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsApplicationActivationOptions(pub usize);

impl std::ops::BitOr for NsApplicationActivationOptions {
    type Output = NsApplicationActivationOptions;

    fn bitor(self, other: NsApplicationActivationOptions) -> NsApplicationActivationOptions {
        NsApplicationActivationOptions(self.0 | other.0)
    }
}

impl NsApplicationActivationOptions {
    /// `AppKit.NSApplication.ActivationOptions.activateAllWindows`.
    pub const ACTIVATE_ALL_WINDOWS: NsApplicationActivationOptions =
        NsApplicationActivationOptions(1);
}
