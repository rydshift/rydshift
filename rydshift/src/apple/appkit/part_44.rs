// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsApplication {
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

    /// `AppKit.NSApplication.modalWindow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "modalWindow"))]
    pub fn modal_window(&self) -> Option<NsWindow> {
        match self.absent {}
    }
}

impl NsApplication {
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

    /// `AppKit.NSApplication.helpMenu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "helpMenu"))]
    pub fn help_menu(&self) -> Option<NsMenu> {
        match self.absent {}
    }
}

impl NsApplication {
    /// Sets `AppKit.NSApplication.helpMenu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "helpMenu", set))]
    pub fn set_help_menu(&self, value: Option<&NsMenu>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSApplication.applicationIconImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "applicationIconImage"))]
    pub fn application_icon_image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSApplication.applicationIconImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "applicationIconImage", set))]
    pub fn set_application_icon_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSApplication.activationPolicy()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "activationPolicy()"))]
    pub fn activation_policy(&self) -> NsApplicationActivationPolicy {
        match self.absent {}
    }

    /// `AppKit.NSApplication.setActivationPolicy(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setActivationPolicy(_:)"))]
    pub fn set_activation_policy(&self, activation_policy: NsApplicationActivationPolicy) -> bool {
        let _ = activation_policy;
        match self.absent {}
    }

    /// `AppKit.NSApplication.dockTile`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dockTile"))]
    pub fn dock_tile(&self) -> NsDockTile {
        match self.absent {}
    }

    /// `AppKit.NSApplication.reportException(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reportException(_:)"))]
    pub fn report_exception(&self, exception: &NsException) {
        let _ = exception;
        match self.absent {}
    }

    /// `AppKit.NSApplication.reply(toApplicationShouldTerminate:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "reply(toApplicationShouldTerminate:)")
    )]
    pub fn reply_to_application_should_terminate(&self, should_terminate: bool) {
        let _ = should_terminate;
        match self.absent {}
    }

    /// `AppKit.NSApplication.reply(toOpenOrPrint:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reply(toOpenOrPrint:)"))]
    pub fn reply_to_open_or_print(&self, reply: NsApplicationDelegateReply) {
        let _ = reply;
        match self.absent {}
    }

    /// `AppKit.NSApplication.orderFrontCharacterPalette(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "orderFrontCharacterPalette(_:)")
    )]
    pub fn order_front_character_palette(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }
}
