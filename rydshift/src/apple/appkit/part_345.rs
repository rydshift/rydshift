// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsRunningApplication {
    /// `AppKit.NSRunningApplication.isTerminated`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTerminated"))]
    pub fn is_terminated(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSRunningApplication.isFinishedLaunching`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFinishedLaunching"))]
    pub fn is_finished_launching(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSRunningApplication.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden"))]
    pub fn is_hidden(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSRunningApplication.isActive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isActive"))]
    pub fn is_active(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSRunningApplication.ownsMenuBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "ownsMenuBar"))]
    pub fn owns_menu_bar(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSRunningApplication.activationPolicy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "activationPolicy"))]
    pub fn activation_policy(&self) -> NsApplicationActivationPolicy {
        match self.absent {}
    }

    /// `AppKit.NSRunningApplication.localizedName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "localizedName"))]
    pub fn localized_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSRunningApplication.bundleIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bundleIdentifier"))]
    pub fn bundle_identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSRunningApplication.bundleURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bundleURL"))]
    pub fn bundle_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `AppKit.NSRunningApplication.executableURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "executableURL"))]
    pub fn executable_url(&self) -> Option<Url> {
        match self.absent {}
    }
}

impl NsRunningApplication {
    /// `AppKit.NSRunningApplication.launchDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "launchDate"))]
    pub fn launch_date(&self) -> Option<Date> {
        match self.absent {}
    }

    /// `AppKit.NSRunningApplication.icon`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "icon"))]
    pub fn icon(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// `AppKit.NSRunningApplication.executableArchitecture`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "executableArchitecture"))]
    pub fn executable_architecture(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSRunningApplication.hide()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "hide()"))]
    pub fn hide(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSRunningApplication.unhide()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "unhide()"))]
    pub fn unhide(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSRunningApplication.activate(from:options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "activate(from:options:)"))]
    pub fn activate_from_options(
        &self,
        application: &NsRunningApplication,
        options: NsApplicationActivationOptions,
    ) -> bool {
        let _ = (application, options);
        match self.absent {}
    }

    /// `AppKit.NSRunningApplication.activate(options:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "activate(options:)"))]
    pub fn activate_options(&self, options: NsApplicationActivationOptions) -> bool {
        let _ = options;
        match self.absent {}
    }

    /// `AppKit.NSRunningApplication.terminate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "terminate()"))]
    pub fn terminate(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSRunningApplication.forceTerminate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "forceTerminate()"))]
    pub fn force_terminate(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSRunningApplication.runningApplications(withBundleIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "runningApplications(withBundleIdentifier:)")
    )]
    pub fn running_applications(
        platform: Platform,
        bundle_identifier: &str,
    ) -> Vec<NsRunningApplication> {
        let _ = bundle_identifier;
        platform.never()
    }
}

impl NsRunningApplication {
    /// `AppKit.NSRunningApplication.current`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "current"))]
    pub fn current(platform: Platform) -> NsRunningApplication {
        platform.never()
    }

    /// `AppKit.NSRunningApplication.terminateAutomaticallyTerminableApplications()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "terminateAutomaticallyTerminableApplications()")
    )]
    pub fn terminate_automatically_terminable_applications(platform: Platform) {
        platform.never()
    }

    /// `AppKit.NSRunningApplication.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsRunningApplication {
        platform.never()
    }
}

/// `AppKit.NSSavePanel`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSSavePanel", main_actor)
)]
pub struct NsSavePanel {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsSavePanel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsSavePanel {
    /// The value as a `AppKit.NSPanel`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_panel(&self) -> NsPanel {
        match self.absent {}
    }

    /// The value as a `AppKit.NSWindow`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_window(&self) -> NsWindow {
        match self.absent {}
    }

    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSSavePanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSavePanel> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSavePanel) -> bool {
        let _ = other;
        match self.absent {}
    }
}
