// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsApplicationModalResponse {
    /// `AppKit.NSApplication.ModalResponse.alertFirstButtonReturn`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "alertFirstButtonReturn", main_actor)
    )]
    pub fn alert_first_button_return(main: MainThread) -> NsApplicationModalResponse {
        main.never()
    }

    /// `AppKit.NSApplication.ModalResponse.alertSecondButtonReturn`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "alertSecondButtonReturn", main_actor)
    )]
    pub fn alert_second_button_return(main: MainThread) -> NsApplicationModalResponse {
        main.never()
    }

    /// `AppKit.NSApplication.ModalResponse.alertThirdButtonReturn`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "alertThirdButtonReturn", main_actor)
    )]
    pub fn alert_third_button_return(main: MainThread) -> NsApplicationModalResponse {
        main.never()
    }

    /// `AppKit.NSApplication.ModalResponse.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", main_actor))]
    pub fn new(main: MainThread, raw_value: isize) -> NsApplicationModalResponse {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSApplication.ModalResponse.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: isize) -> NsApplicationModalResponse {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSApplication.ModalResponse.stop`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "stop", main_actor))]
    pub fn stop(main: MainThread) -> NsApplicationModalResponse {
        main.never()
    }

    /// `AppKit.NSApplication.ModalResponse.abort`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "abort", main_actor))]
    pub fn abort(main: MainThread) -> NsApplicationModalResponse {
        main.never()
    }

    /// `AppKit.NSApplication.ModalResponse.continue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "continue", main_actor)
    )]
    pub fn continue_(main: MainThread) -> NsApplicationModalResponse {
        main.never()
    }

    /// `AppKit.NSApplication.ModalResponse.OK`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "OK", main_actor))]
    pub fn ok(main: MainThread) -> NsApplicationModalResponse {
        main.never()
    }

    /// `AppKit.NSApplication.ModalResponse.cancel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cancel", main_actor))]
    pub fn cancel(main: MainThread) -> NsApplicationModalResponse {
        main.never()
    }
}

/// `AppKit.NSApplication.OcclusionState`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSApplication.OcclusionState")
)]
pub struct NsApplicationOcclusionState {
    pub(crate) absent: Absent,
}

impl Clone for NsApplicationOcclusionState {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsApplicationOcclusionState {
    /// `AppKit.NSApplication.OcclusionState.visible`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "visible", main_actor)
    )]
    pub fn visible(main: MainThread) -> NsApplicationOcclusionState {
        main.never()
    }
}

/// `AppKit.NSApplication.PresentationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSApplication.PresentationOptions")
)]
pub struct NsApplicationPresentationOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsApplicationPresentationOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsApplicationPresentationOptions {
    /// `AppKit.NSApplication.PresentationOptions.autoHideDock`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "autoHideDock", main_actor)
    )]
    pub fn auto_hide_dock(main: MainThread) -> NsApplicationPresentationOptions {
        main.never()
    }

    /// `AppKit.NSApplication.PresentationOptions.hideDock`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "hideDock", main_actor)
    )]
    pub fn hide_dock(main: MainThread) -> NsApplicationPresentationOptions {
        main.never()
    }

    /// `AppKit.NSApplication.PresentationOptions.autoHideMenuBar`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "autoHideMenuBar", main_actor)
    )]
    pub fn auto_hide_menu_bar(main: MainThread) -> NsApplicationPresentationOptions {
        main.never()
    }

    /// `AppKit.NSApplication.PresentationOptions.hideMenuBar`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "hideMenuBar", main_actor)
    )]
    pub fn hide_menu_bar(main: MainThread) -> NsApplicationPresentationOptions {
        main.never()
    }

    /// `AppKit.NSApplication.PresentationOptions.disableAppleMenu`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "disableAppleMenu", main_actor)
    )]
    pub fn disable_apple_menu(main: MainThread) -> NsApplicationPresentationOptions {
        main.never()
    }

    /// `AppKit.NSApplication.PresentationOptions.disableProcessSwitching`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "disableProcessSwitching", main_actor)
    )]
    pub fn disable_process_switching(main: MainThread) -> NsApplicationPresentationOptions {
        main.never()
    }

    /// `AppKit.NSApplication.PresentationOptions.disableForceQuit`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "disableForceQuit", main_actor)
    )]
    pub fn disable_force_quit(main: MainThread) -> NsApplicationPresentationOptions {
        main.never()
    }

    /// `AppKit.NSApplication.PresentationOptions.disableSessionTermination`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "disableSessionTermination", main_actor)
    )]
    pub fn disable_session_termination(main: MainThread) -> NsApplicationPresentationOptions {
        main.never()
    }

    /// `AppKit.NSApplication.PresentationOptions.disableHideApplication`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "disableHideApplication", main_actor)
    )]
    pub fn disable_hide_application(main: MainThread) -> NsApplicationPresentationOptions {
        main.never()
    }

    /// `AppKit.NSApplication.PresentationOptions.disableMenuBarTransparency`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "disableMenuBarTransparency", main_actor)
    )]
    pub fn disable_menu_bar_transparency(main: MainThread) -> NsApplicationPresentationOptions {
        main.never()
    }
}

impl NsApplicationPresentationOptions {
    /// `AppKit.NSApplication.PresentationOptions.fullScreen`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fullScreen", main_actor)
    )]
    pub fn full_screen(main: MainThread) -> NsApplicationPresentationOptions {
        main.never()
    }

    /// `AppKit.NSApplication.PresentationOptions.autoHideToolbar`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "autoHideToolbar", main_actor)
    )]
    pub fn auto_hide_toolbar(main: MainThread) -> NsApplicationPresentationOptions {
        main.never()
    }

    /// `AppKit.NSApplication.PresentationOptions.disableCursorLocationAssistance`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "disableCursorLocationAssistance", main_actor)
    )]
    pub fn disable_cursor_location_assistance(
        main: MainThread,
    ) -> NsApplicationPresentationOptions {
        main.never()
    }
}
