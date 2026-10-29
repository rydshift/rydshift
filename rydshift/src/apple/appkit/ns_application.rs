// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSApplication`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSApplication", main_actor)
)]
pub struct NsApplication {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsApplication {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsApplication {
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

    /// The value, where `object` is a `AppKit.NSApplication`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsApplication> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsApplication) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsApplication {
    /// `AppKit.NSApplication.loadApplication()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "loadApplication()"))]
    pub fn load_application(main: MainThread) {
        main.never()
    }

    /// `AppKit.NSApplication.orderedDocuments`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "orderedDocuments"))]
    pub fn ordered_documents(&self) -> Vec<NsDocument> {
        match self.absent {}
    }

    /// `AppKit.NSApplication.orderedWindows`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "orderedWindows"))]
    pub fn ordered_windows(&self) -> Vec<NsWindow> {
        match self.absent {}
    }

    /// `AppKit.NSApplication.shared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shared"))]
    pub fn shared(main: MainThread) -> NsApplication {
        main.never()
    }

    /// `AppKit.NSApplication.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsApplicationDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSApplication.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsApplicationDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSApplication.hide(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "hide(_:)"))]
    pub fn hide(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSApplication.unhide(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "unhide(_:)"))]
    pub fn unhide(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSApplication.unhideWithoutActivation()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "unhideWithoutActivation()"))]
    pub fn unhide_without_activation(&self) {
        match self.absent {}
    }

    /// `AppKit.NSApplication.window(withWindowNumber:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "window(withWindowNumber:)"))]
    pub fn window(&self, window_num: isize) -> Option<NsWindow> {
        let _ = window_num;
        match self.absent {}
    }
}

impl NsApplication {
    /// `AppKit.NSApplication.mainWindow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mainWindow"))]
    pub fn main_window(&self) -> Option<NsWindow> {
        match self.absent {}
    }

    /// `AppKit.NSApplication.keyWindow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyWindow"))]
    pub fn key_window(&self) -> Option<NsWindow> {
        match self.absent {}
    }

    /// `AppKit.NSApplication.isActive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isActive"))]
    pub fn is_active(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSApplication.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden"))]
    pub fn is_hidden(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSApplication.isRunning`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isRunning"))]
    pub fn is_running(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSApplication.applicationShouldSuppressHighDynamicRangeContent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "applicationShouldSuppressHighDynamicRangeContent",
            available = "macOS 26.0"
        )
    )]
    pub fn application_should_suppress_high_dynamic_range_content(
        &self,
        since: SinceMacos26_0,
    ) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// `AppKit.NSApplication.deactivate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deactivate()"))]
    pub fn deactivate(&self) {
        match self.absent {}
    }

    /// `AppKit.NSApplication.activate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "activate()"))]
    pub fn activate(&self) {
        match self.absent {}
    }

    /// `AppKit.NSApplication.yieldActivation(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "yieldActivation(to:)"))]
    pub fn yield_activation_to(&self, application: &NsRunningApplication) {
        let _ = application;
        match self.absent {}
    }

    /// `AppKit.NSApplication.yieldActivation(toApplicationWithBundleIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "yieldActivation(toApplicationWithBundleIdentifier:)")
    )]
    pub fn yield_activation_to_application_with_bundle_identifier(&self, bundle_identifier: &str) {
        let _ = bundle_identifier;
        match self.absent {}
    }
}
