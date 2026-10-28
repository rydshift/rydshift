// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `AppKit.NSApplication.PrintReply`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSApplication.PrintReply")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsApplicationPrintReply {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "printingCancelled"))]
    PrintingCancelled,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "printingSuccess"))]
    PrintingSuccess,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "printingReplyLater"))]
    PrintingReplyLater,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "printingFailure"))]
    PrintingFailure,
}

/// `AppKit.NSApplication.RemoteNotificationType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSApplication.RemoteNotificationType")
)]
pub struct NsApplicationRemoteNotificationType {
    pub(crate) absent: Absent,
}

impl Clone for NsApplicationRemoteNotificationType {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsApplicationRemoteNotificationType {
    /// `AppKit.NSApplication.RemoteNotificationType.badge`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "badge", main_actor))]
    pub fn badge(main: MainThread) -> NsApplicationRemoteNotificationType {
        main.never()
    }

    /// `AppKit.NSApplication.RemoteNotificationType.sound`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "sound", main_actor))]
    pub fn sound(main: MainThread) -> NsApplicationRemoteNotificationType {
        main.never()
    }

    /// `AppKit.NSApplication.RemoteNotificationType.alert`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "alert", main_actor))]
    pub fn alert(main: MainThread) -> NsApplicationRemoteNotificationType {
        main.never()
    }
}

/// `AppKit.NSApplication.RequestUserAttentionType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSApplication.RequestUserAttentionType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsApplicationRequestUserAttentionType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "criticalRequest"))]
    CriticalRequest,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "informationalRequest"))]
    InformationalRequest,
}

/// `AppKit.NSApplication.TerminateReply`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSApplication.TerminateReply")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsApplicationTerminateReply {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "terminateCancel"))]
    TerminateCancel,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "terminateNow"))]
    TerminateNow,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "terminateLater"))]
    TerminateLater,
}

/// `AppKit.NSApplication.WindowListOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSApplication.WindowListOptions")
)]
pub struct NsApplicationWindowListOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsApplicationWindowListOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
