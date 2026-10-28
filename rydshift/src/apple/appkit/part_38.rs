// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsApplication {
    /// `AppKit.NSApplication.window(withWindowNumber:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "window(withWindowNumber:)"))]
    pub fn window(&self, window_num: isize) -> Option<NsWindow> {
        let _ = window_num;
        match self.absent {}
    }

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
}

impl NsApplication {
    /// `AppKit.NSApplication.yieldActivation(toApplicationWithBundleIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "yieldActivation(toApplicationWithBundleIdentifier:)")
    )]
    pub fn yield_activation_to_application_with_bundle_identifier(&self, bundle_identifier: &str) {
        let _ = bundle_identifier;
        match self.absent {}
    }

    /// `AppKit.NSApplication.hideOtherApplications(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "hideOtherApplications(_:)"))]
    pub fn hide_other_applications(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSApplication.unhideAllApplications(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "unhideAllApplications(_:)"))]
    pub fn unhide_all_applications(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSApplication.finishLaunching()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "finishLaunching()"))]
    pub fn finish_launching(&self) {
        match self.absent {}
    }

    /// `AppKit.NSApplication.run()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "run()"))]
    pub fn run(&self) {
        match self.absent {}
    }

    /// `AppKit.NSApplication.runModal(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "runModal(for:)"))]
    pub fn run_modal(&self, window: &NsWindow) -> NsApplicationModalResponse {
        let _ = window;
        match self.absent {}
    }

    /// `AppKit.NSApplication.stop(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stop(_:)"))]
    pub fn stop(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSApplication.stopModal()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stopModal()"))]
    pub fn stop_modal(&self) {
        match self.absent {}
    }

    /// `AppKit.NSApplication.stopModal(withCode:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stopModal(withCode:)"))]
    pub fn stop_modal_with_code(&self, return_code: &NsApplicationModalResponse) {
        let _ = return_code;
        match self.absent {}
    }

    /// `AppKit.NSApplication.abortModal()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "abortModal()"))]
    pub fn abort_modal(&self) {
        match self.absent {}
    }
}

impl NsApplication {
    /// `AppKit.NSApplication.modalWindow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "modalWindow"))]
    pub fn modal_window(&self) -> Option<NsWindow> {
        match self.absent {}
    }

    /// `AppKit.NSApplication.terminate(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "terminate(_:)"))]
    pub fn terminate(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSApplication.requestUserAttention(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "requestUserAttention(_:)"))]
    pub fn request_user_attention(
        &self,
        request_type: NsApplicationRequestUserAttentionType,
    ) -> isize {
        let _ = request_type;
        match self.absent {}
    }

    /// `AppKit.NSApplication.cancelUserAttentionRequest(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "cancelUserAttentionRequest(_:)")
    )]
    pub fn cancel_user_attention_request(&self, request: isize) {
        let _ = request;
        match self.absent {}
    }

    /// `AppKit.NSApplication.preventWindowOrdering()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "preventWindowOrdering()"))]
    pub fn prevent_window_ordering(&self) {
        match self.absent {}
    }

    /// `AppKit.NSApplication.windows`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "windows"))]
    pub fn windows(&self) -> Vec<NsWindow> {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setWindowsNeedUpdate(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setWindowsNeedUpdate(_:)"))]
    pub fn set_windows_need_update(&self, need_update: bool) {
        let _ = need_update;
        match self.absent {}
    }

    /// `AppKit.NSApplication.updateWindows()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateWindows()"))]
    pub fn update_windows(&self) {
        match self.absent {}
    }

    /// `AppKit.NSApplication.mainMenu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mainMenu"))]
    pub fn main_menu(&self) -> Option<NsMenu> {
        match self.absent {}
    }

    /// Sets `AppKit.NSApplication.mainMenu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mainMenu", set))]
    pub fn set_main_menu(&self, value: Option<&NsMenu>) {
        let _ = value;
        match self.absent {}
    }
}
