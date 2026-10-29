// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSApplication.DelegateReply`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSApplication.DelegateReply")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsApplicationDelegateReply(pub usize);

impl NsApplicationDelegateReply {
    /// `AppKit.NSApplication.DelegateReply.success`.
    pub const SUCCESS: NsApplicationDelegateReply = NsApplicationDelegateReply(0);

    /// `AppKit.NSApplication.DelegateReply.cancel`.
    pub const CANCEL: NsApplicationDelegateReply = NsApplicationDelegateReply(1);

    /// `AppKit.NSApplication.DelegateReply.failure`.
    pub const FAILURE: NsApplicationDelegateReply = NsApplicationDelegateReply(2);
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
    rydshift_tool::apple(raw = "AppKit.NSApplication.OcclusionState", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsApplicationOcclusionState(pub usize);

impl std::ops::BitOr for NsApplicationOcclusionState {
    type Output = NsApplicationOcclusionState;

    fn bitor(self, other: NsApplicationOcclusionState) -> NsApplicationOcclusionState {
        NsApplicationOcclusionState(self.0 | other.0)
    }
}

impl NsApplicationOcclusionState {
    /// `AppKit.NSApplication.OcclusionState.visible`.
    pub const VISIBLE: NsApplicationOcclusionState = NsApplicationOcclusionState(2);
}

/// `AppKit.NSApplication.PresentationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSApplication.PresentationOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsApplicationPresentationOptions(pub usize);

impl std::ops::BitOr for NsApplicationPresentationOptions {
    type Output = NsApplicationPresentationOptions;

    fn bitor(self, other: NsApplicationPresentationOptions) -> NsApplicationPresentationOptions {
        NsApplicationPresentationOptions(self.0 | other.0)
    }
}

impl NsApplicationPresentationOptions {
    /// `AppKit.NSApplication.PresentationOptions.autoHideDock`.
    pub const AUTO_HIDE_DOCK: NsApplicationPresentationOptions =
        NsApplicationPresentationOptions(1);

    /// `AppKit.NSApplication.PresentationOptions.hideDock`.
    pub const HIDE_DOCK: NsApplicationPresentationOptions = NsApplicationPresentationOptions(2);

    /// `AppKit.NSApplication.PresentationOptions.autoHideMenuBar`.
    pub const AUTO_HIDE_MENU_BAR: NsApplicationPresentationOptions =
        NsApplicationPresentationOptions(4);

    /// `AppKit.NSApplication.PresentationOptions.hideMenuBar`.
    pub const HIDE_MENU_BAR: NsApplicationPresentationOptions = NsApplicationPresentationOptions(8);

    /// `AppKit.NSApplication.PresentationOptions.disableAppleMenu`.
    pub const DISABLE_APPLE_MENU: NsApplicationPresentationOptions =
        NsApplicationPresentationOptions(16);

    /// `AppKit.NSApplication.PresentationOptions.disableProcessSwitching`.
    pub const DISABLE_PROCESS_SWITCHING: NsApplicationPresentationOptions =
        NsApplicationPresentationOptions(32);

    /// `AppKit.NSApplication.PresentationOptions.disableForceQuit`.
    pub const DISABLE_FORCE_QUIT: NsApplicationPresentationOptions =
        NsApplicationPresentationOptions(64);

    /// `AppKit.NSApplication.PresentationOptions.disableSessionTermination`.
    pub const DISABLE_SESSION_TERMINATION: NsApplicationPresentationOptions =
        NsApplicationPresentationOptions(128);

    /// `AppKit.NSApplication.PresentationOptions.disableHideApplication`.
    pub const DISABLE_HIDE_APPLICATION: NsApplicationPresentationOptions =
        NsApplicationPresentationOptions(256);

    /// `AppKit.NSApplication.PresentationOptions.disableMenuBarTransparency`.
    pub const DISABLE_MENU_BAR_TRANSPARENCY: NsApplicationPresentationOptions =
        NsApplicationPresentationOptions(512);

    /// `AppKit.NSApplication.PresentationOptions.fullScreen`.
    pub const FULL_SCREEN: NsApplicationPresentationOptions =
        NsApplicationPresentationOptions(1024);

    /// `AppKit.NSApplication.PresentationOptions.autoHideToolbar`.
    pub const AUTO_HIDE_TOOLBAR: NsApplicationPresentationOptions =
        NsApplicationPresentationOptions(2048);

    /// `AppKit.NSApplication.PresentationOptions.disableCursorLocationAssistance`.
    pub const DISABLE_CURSOR_LOCATION_ASSISTANCE: NsApplicationPresentationOptions =
        NsApplicationPresentationOptions(4096);
}

/// `AppKit.NSApplication.PrintReply`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSApplication.PrintReply")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsApplicationPrintReply(pub usize);
