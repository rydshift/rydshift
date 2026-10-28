// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsApplication {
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
    rydshift_tool::apple(structure = "AppKit.NSApplication.ActivationOptions")
)]
pub struct NsApplicationActivationOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsApplicationActivationOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsApplicationActivationOptions {
    /// `AppKit.NSApplication.ActivationOptions.activateAllWindows`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "activateAllWindows", main_actor)
    )]
    pub fn activate_all_windows(main: MainThread) -> NsApplicationActivationOptions {
        main.never()
    }
}

/// `AppKit.NSApplication.ActivationPolicy`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSApplication.ActivationPolicy")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsApplicationActivationPolicy {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "regular"))]
    Regular,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "accessory"))]
    Accessory,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "prohibited"))]
    Prohibited,
}

/// `AppKit.NSApplication.DelegateReply`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSApplication.DelegateReply")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsApplicationDelegateReply {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "success"))]
    Success,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cancel"))]
    Cancel,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "failure"))]
    Failure,
}

/// `AppKit.NSApplication.ModalResponse`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSApplication.ModalResponse")
)]
pub struct NsApplicationModalResponse {
    pub(crate) absent: Absent,
}

impl Clone for NsApplicationModalResponse {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
