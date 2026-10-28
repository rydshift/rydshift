// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsApplicationWindowListOptions {
    /// `AppKit.NSApplication.WindowListOptions.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: isize) -> NsApplicationWindowListOptions {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSApplication.WindowListOptions.orderedFrontToBack`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "orderedFrontToBack", main_actor)
    )]
    pub fn ordered_front_to_back(main: MainThread) -> NsApplicationWindowListOptions {
        main.never()
    }
}

/// `AppKit.NSArrayController`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSArrayController"))]
pub struct NsArrayController {
    pub(crate) absent: Absent,
}

impl Clone for NsArrayController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsArrayController {
    /// The value as a `AppKit.NSObjectController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object_controller(&self) -> NsObjectController {
        match self.absent {}
    }

    /// The value as a `AppKit.NSController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_controller(&self) -> NsController {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSArrayController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsArrayController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsArrayController) -> bool {
        let _ = other;
        match self.absent {}
    }
}
