// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsApplication {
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

    /// `AppKit.NSApplication.presentationOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "presentationOptions"))]
    pub fn presentation_options(&self) -> NsApplicationPresentationOptions {
        match self.absent {}
    }

    /// Sets `AppKit.NSApplication.presentationOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "presentationOptions", set))]
    pub fn set_presentation_options(&self, value: NsApplicationPresentationOptions) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSApplication.currentSystemPresentationOptions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "currentSystemPresentationOptions")
    )]
    pub fn current_system_presentation_options(&self) -> NsApplicationPresentationOptions {
        match self.absent {}
    }

    /// `AppKit.NSApplication.occlusionState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "occlusionState"))]
    pub fn occlusion_state(&self) -> NsApplicationOcclusionState {
        match self.absent {}
    }

    /// `AppKit.NSApplication.isProtectedDataAvailable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isProtectedDataAvailable"))]
    pub fn is_protected_data_available(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSApplication.appearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "appearance"))]
    pub fn appearance(&self) -> Option<NsAppearance> {
        match self.absent {}
    }

    /// Sets `AppKit.NSApplication.appearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "appearance", set))]
    pub fn set_appearance(&self, value: Option<&NsAppearance>) {
        let _ = value;
        match self.absent {}
    }
}

impl NsApplication {
    /// `AppKit.NSApplication.effectiveAppearance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "effectiveAppearance"))]
    pub fn effective_appearance(&self) -> NsAppearance {
        match self.absent {}
    }

    /// `AppKit.NSApplication.sendEvent(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sendEvent(_:)"))]
    pub fn send_event(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSApplication.postEvent(_:atStart:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "postEvent(_:atStart:)"))]
    pub fn post_event(&self, event: &NsEvent, at_start: bool) {
        let _ = (event, at_start);
        match self.absent {}
    }

    /// `AppKit.NSApplication.currentEvent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentEvent"))]
    pub fn current_event(&self) -> Option<NsEvent> {
        match self.absent {}
    }

    /// `AppKit.NSApplication.nextEvent(matching:until:inMode:dequeue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "nextEvent(matching:until:inMode:dequeue:)")
    )]
    pub fn next_event(
        &self,
        mask: NsEventEventTypeMask,
        expiration: Option<&Date>,
        mode: &RunLoopMode,
        deq_flag: bool,
    ) -> Option<NsEvent> {
        let _ = (mask, expiration, mode, deq_flag);
        match self.absent {}
    }

    /// `AppKit.NSApplication.discardEvents(matching:before:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "discardEvents(matching:before:)")
    )]
    pub fn discard_events(&self, mask: NsEventEventTypeMask, last_event: Option<&NsEvent>) {
        let _ = (mask, last_event);
        match self.absent {}
    }

    /// `AppKit.NSApplication.windowsMenu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "windowsMenu"))]
    pub fn windows_menu(&self) -> Option<NsMenu> {
        match self.absent {}
    }

    /// Sets `AppKit.NSApplication.windowsMenu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "windowsMenu", set))]
    pub fn set_windows_menu(&self, value: Option<&NsMenu>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSApplication.arrangeInFront(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "arrangeInFront(_:)"))]
    pub fn arrange_in_front(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSApplication.removeWindowsItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeWindowsItem(_:)"))]
    pub fn remove_windows_item(&self, win: &NsWindow) {
        let _ = win;
        match self.absent {}
    }
}

impl NsApplication {
    /// `AppKit.NSApplication.addWindowsItem(_:title:filename:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addWindowsItem(_:title:filename:)")
    )]
    pub fn add_windows_item(&self, win: &NsWindow, string: &str, is_filename: bool) {
        let _ = (win, string, is_filename);
        match self.absent {}
    }

    /// `AppKit.NSApplication.changeWindowsItem(_:title:filename:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "changeWindowsItem(_:title:filename:)")
    )]
    pub fn change_windows_item(&self, win: &NsWindow, string: &str, is_filename: bool) {
        let _ = (win, string, is_filename);
        match self.absent {}
    }

    /// `AppKit.NSApplication.updateWindowsItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateWindowsItem(_:)"))]
    pub fn update_windows_item(&self, win: &NsWindow) {
        let _ = win;
        match self.absent {}
    }

    /// `AppKit.NSApplication.miniaturizeAll(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "miniaturizeAll(_:)"))]
    pub fn miniaturize_all(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSApplication.isFullKeyboardAccessEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isFullKeyboardAccessEnabled")
    )]
    pub fn is_full_keyboard_access_enabled(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSApplication.servicesMenu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "servicesMenu"))]
    pub fn services_menu(&self) -> Option<NsMenu> {
        match self.absent {}
    }

    /// Sets `AppKit.NSApplication.servicesMenu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "servicesMenu", set))]
    pub fn set_services_menu(&self, value: Option<&NsMenu>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSApplication.registerServicesMenuSendTypes(_:returnTypes:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "registerServicesMenuSendTypes(_:returnTypes:)")
    )]
    pub fn register_services_menu_send_types(
        &self,
        send_types: &[&NsPasteboardPasteboardType],
        return_types: &[&NsPasteboardPasteboardType],
    ) {
        let _ = (send_types, return_types);
        match self.absent {}
    }

    /// `AppKit.NSApplication.orderFrontStandardAboutPanel(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "orderFrontStandardAboutPanel(_:)")
    )]
    pub fn order_front_standard_about_panel(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSApplication.userInterfaceLayoutDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "userInterfaceLayoutDirection")
    )]
    pub fn user_interface_layout_direction(&self) -> NsUserInterfaceLayoutDirection {
        match self.absent {}
    }
}
