// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
