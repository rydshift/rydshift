// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsApplication {
    /// `AppKit.NSApplication.launchUserNotificationUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "launchUserNotificationUserInfoKey")
    )]
    pub fn launch_user_notification_user_info_key(main: MainThread) -> String {
        main.never()
    }

    /// `AppKit.NSApplication.didChangeOcclusionStateNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeOcclusionStateNotification")
    )]
    pub fn did_change_occlusion_state_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSApplication.updateWindowsRunLoopOrdering`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "updateWindowsRunLoopOrdering")
    )]
    pub fn update_windows_run_loop_ordering(main: MainThread) -> isize {
        main.never()
    }

    /// `AppKit.NSApplication.extendStateRestoration()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "extendStateRestoration()"))]
    pub fn extend_state_restoration(&self) {
        match self.absent {}
    }

    /// `AppKit.NSApplication.completeStateRestoration()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "completeStateRestoration()"))]
    pub fn complete_state_restoration(&self) {
        match self.absent {}
    }

    /// `AppKit.NSApplication.didFinishRestoringWindowsNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didFinishRestoringWindowsNotification")
    )]
    pub fn did_finish_restoring_windows_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSApplication.orderFrontColorPanel(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "orderFrontColorPanel(_:)"))]
    pub fn order_front_color_panel(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSApplication.isAutomaticCustomizeTouchBarMenuItemEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isAutomaticCustomizeTouchBarMenuItemEnabled")
    )]
    pub fn is_automatic_customize_touch_bar_menu_item_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSApplication.isAutomaticCustomizeTouchBarMenuItemEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isAutomaticCustomizeTouchBarMenuItemEnabled", set)
    )]
    pub fn set_is_automatic_customize_touch_bar_menu_item_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSApplication.toggleTouchBarCustomizationPalette(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "toggleTouchBarCustomizationPalette(_:)")
    )]
    pub fn toggle_touch_bar_customization_palette(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }
}

impl NsApplication {
    /// `AppKit.NSApplication.displayWindowRunLoopOrdering`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "displayWindowRunLoopOrdering")
    )]
    pub fn display_window_run_loop_ordering(main: MainThread) -> isize {
        main.never()
    }

    /// `AppKit.NSApplication.resetCursorRectsRunLoopOrdering`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "resetCursorRectsRunLoopOrdering")
    )]
    pub fn reset_cursor_rects_run_loop_ordering(main: MainThread) -> isize {
        main.never()
    }

    /// `AppKit.NSApplication.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsApplication {
        main.never()
    }

    /// `AppKit.NSApplication.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsApplication> {
        let _ = coder;
        main.never()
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
