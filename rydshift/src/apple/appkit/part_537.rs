// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsWindow {
    /// Sets `AppKit.NSWindow.toolbar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "toolbar", set))]
    pub fn set_toolbar(&self, value: Option<&NsToolbar>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.toggleToolbarShown(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "toggleToolbarShown(_:)"))]
    pub fn toggle_toolbar_shown(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSWindow.runToolbarCustomizationPalette(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "runToolbarCustomizationPalette(_:)")
    )]
    pub fn run_toolbar_customization_palette(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSWindow.allowsAutomaticWindowTabbing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "allowsAutomaticWindowTabbing")
    )]
    pub fn allows_automatic_window_tabbing(main: MainThread) -> bool {
        main.never()
    }

    /// Sets `AppKit.NSWindow.allowsAutomaticWindowTabbing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "allowsAutomaticWindowTabbing", set)
    )]
    pub fn set_allows_automatic_window_tabbing(main: MainThread, value: bool) {
        let _ = value;
        main.never()
    }

    /// `AppKit.NSWindow.userTabbingPreference`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "userTabbingPreference")
    )]
    pub fn user_tabbing_preference(main: MainThread) -> NsWindowUserTabbingPreference {
        main.never()
    }

    /// `AppKit.NSWindow.tabbingMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabbingMode"))]
    pub fn tabbing_mode(&self) -> NsWindowTabbingMode {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.tabbingMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabbingMode", set))]
    pub fn set_tabbing_mode(&self, value: NsWindowTabbingMode) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.selectNextTab(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectNextTab(_:)"))]
    pub fn select_next_tab(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSWindow.selectPreviousTab(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectPreviousTab(_:)"))]
    pub fn select_previous_tab(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }
}

impl NsWindow {
    /// `AppKit.NSWindow.moveTabToNewWindow(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "moveTabToNewWindow(_:)"))]
    pub fn move_tab_to_new_window(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSWindow.mergeAllWindows(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "mergeAllWindows(_:)"))]
    pub fn merge_all_windows(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSWindow.toggleTabBar(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "toggleTabBar(_:)"))]
    pub fn toggle_tab_bar(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSWindow.toggleTabOverview(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "toggleTabOverview(_:)"))]
    pub fn toggle_tab_overview(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSWindow.tabbedWindows`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabbedWindows"))]
    pub fn tabbed_windows(&self) -> Option<Vec<NsWindow>> {
        match self.absent {}
    }

    /// `AppKit.NSWindow.addTabbedWindow(_:ordered:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addTabbedWindow(_:ordered:)"))]
    pub fn add_tabbed_window(&self, window: &NsWindow, ordered: NsWindowOrderingMode) {
        let _ = (window, ordered);
        match self.absent {}
    }

    /// `AppKit.NSWindow.tab`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tab"))]
    pub fn tab(&self) -> NsWindowTab {
        match self.absent {}
    }

    /// `AppKit.NSWindow.tabGroup`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabGroup"))]
    pub fn tab_group(&self) -> Option<NsWindowTabGroup> {
        match self.absent {}
    }

    /// `AppKit.NSWindow.hasActiveWindowSharingSession`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "hasActiveWindowSharingSession")
    )]
    pub fn has_active_window_sharing_session(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWindow.windowTitlebarLayoutDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "windowTitlebarLayoutDirection")
    )]
    pub fn window_titlebar_layout_direction(&self) -> NsUserInterfaceLayoutDirection {
        match self.absent {}
    }
}

impl NsWindow {
    /// `AppKit.NSWindow.nextEvent(matching:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "nextEvent(matching:)"))]
    pub fn next_event_matching(&self, mask: NsEventEventTypeMask) -> Option<NsEvent> {
        let _ = mask;
        match self.absent {}
    }

    /// `AppKit.NSWindow.nextEvent(matching:until:inMode:dequeue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "nextEvent(matching:until:inMode:dequeue:)")
    )]
    pub fn next_event_matching_until_in_mode_dequeue(
        &self,
        mask: NsEventEventTypeMask,
        expiration: Option<&Date>,
        mode: &RunLoopMode,
        deq_flag: bool,
    ) -> Option<NsEvent> {
        let _ = (mask, expiration, mode, deq_flag);
        match self.absent {}
    }

    /// `AppKit.NSWindow.discardEvents(matching:before:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "discardEvents(matching:before:)")
    )]
    pub fn discard_events(&self, mask: NsEventEventTypeMask, last_event: Option<&NsEvent>) {
        let _ = (mask, last_event);
        match self.absent {}
    }

    /// `AppKit.NSWindow.postEvent(_:atStart:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "postEvent(_:atStart:)"))]
    pub fn post_event(&self, event: &NsEvent, flag: bool) {
        let _ = (event, flag);
        match self.absent {}
    }

    /// `AppKit.NSWindow.sendEvent(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sendEvent(_:)"))]
    pub fn send_event(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSWindow.currentEvent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentEvent"))]
    pub fn current_event(&self) -> Option<NsEvent> {
        match self.absent {}
    }

    /// `AppKit.NSWindow.acceptsMouseMovedEvents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "acceptsMouseMovedEvents"))]
    pub fn accepts_mouse_moved_events(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.acceptsMouseMovedEvents`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "acceptsMouseMovedEvents", set)
    )]
    pub fn set_accepts_mouse_moved_events(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.ignoresMouseEvents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "ignoresMouseEvents"))]
    pub fn ignores_mouse_events(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.ignoresMouseEvents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "ignoresMouseEvents", set))]
    pub fn set_ignores_mouse_events(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
