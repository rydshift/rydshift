// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsWindow {
    /// `AppKit.NSWindow.disableKeyEquivalentForDefaultButtonCell()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "disableKeyEquivalentForDefaultButtonCell()")
    )]
    pub fn disable_key_equivalent_for_default_button_cell(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindow.enableKeyEquivalentForDefaultButtonCell()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "enableKeyEquivalentForDefaultButtonCell()")
    )]
    pub fn enable_key_equivalent_for_default_button_cell(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindow.autorecalculatesKeyViewLoop`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "autorecalculatesKeyViewLoop")
    )]
    pub fn autorecalculates_key_view_loop(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.autorecalculatesKeyViewLoop`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "autorecalculatesKeyViewLoop", set)
    )]
    pub fn set_autorecalculates_key_view_loop(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.recalculateKeyViewLoop()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "recalculateKeyViewLoop()"))]
    pub fn recalculate_key_view_loop(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindow.toolbar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "toolbar"))]
    pub fn toolbar(&self) -> Option<NsToolbar> {
        match self.absent {}
    }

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
}

impl NsWindow {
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
}
