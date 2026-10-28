// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsWindow {
    /// `AppKit.NSWindow.sheets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sheets"))]
    pub fn sheets(&self) -> Vec<NsWindow> {
        match self.absent {}
    }

    /// `AppKit.NSWindow.attachedSheet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attachedSheet"))]
    pub fn attached_sheet(&self) -> Option<NsWindow> {
        match self.absent {}
    }

    /// `AppKit.NSWindow.isSheet`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSheet"))]
    pub fn is_sheet(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWindow.sheetParent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sheetParent"))]
    pub fn sheet_parent(&self) -> Option<NsWindow> {
        match self.absent {}
    }

    /// `AppKit.NSWindow.standardWindowButton(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "standardWindowButton(_:for:)")
    )]
    pub fn standard_window_button_for(
        main: MainThread,
        b: NsWindowButtonType,
        style_mask: NsWindowStyleMask,
    ) -> Option<NsButton> {
        let _ = (b, style_mask);
        main.never()
    }

    /// `AppKit.NSWindow.standardWindowButton(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "standardWindowButton(_:)"))]
    pub fn standard_window_button(&self, b: NsWindowButtonType) -> Option<NsButton> {
        let _ = b;
        match self.absent {}
    }

    /// `AppKit.NSWindow.addChildWindow(_:ordered:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addChildWindow(_:ordered:)"))]
    pub fn add_child_window(&self, child_win: &NsWindow, place: NsWindowOrderingMode) {
        let _ = (child_win, place);
        match self.absent {}
    }

    /// `AppKit.NSWindow.removeChildWindow(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeChildWindow(_:)"))]
    pub fn remove_child_window(&self, child_win: &NsWindow) {
        let _ = child_win;
        match self.absent {}
    }

    /// `AppKit.NSWindow.childWindows`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "childWindows"))]
    pub fn child_windows(&self) -> Option<Vec<NsWindow>> {
        match self.absent {}
    }

    /// `AppKit.NSWindow.parent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "parent"))]
    pub fn parent(&self) -> Option<NsWindow> {
        match self.absent {}
    }
}

impl NsWindow {
    /// Sets `AppKit.NSWindow.parent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "parent", set))]
    pub fn set_parent(&self, value: Option<&NsWindow>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.appearanceSource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "appearanceSource"))]
    pub fn appearance_source(&self) -> Option<AnyNsAppearanceCustomization> {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.appearanceSource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "appearanceSource", set))]
    pub fn set_appearance_source(&self, value: Option<&AnyNsAppearanceCustomization>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.colorSpace`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colorSpace"))]
    pub fn color_space(&self) -> Option<NsColorSpace> {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.colorSpace`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "colorSpace", set))]
    pub fn set_color_space(&self, value: Option<&NsColorSpace>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.canRepresent(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "canRepresent(_:)"))]
    pub fn can_represent(&self, display_gamut: NsDisplayGamut) -> bool {
        let _ = display_gamut;
        match self.absent {}
    }

    /// `AppKit.NSWindow.windowNumbers(options:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "windowNumbers(options:)")
    )]
    pub fn window_numbers(
        main: MainThread,
        options: NsWindowNumberListOptions,
    ) -> Option<Vec<NsNumber>> {
        let _ = options;
        main.never()
    }

    /// `AppKit.NSWindow.windowNumber(at:belowWindowWithWindowNumber:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "windowNumber(at:belowWindowWithWindowNumber:)")
    )]
    pub fn window_number_at_below_window_with_window_number(
        main: MainThread,
        point: CgPoint,
        window_number: isize,
    ) -> isize {
        let _ = (point, window_number);
        main.never()
    }

    /// `AppKit.NSWindow.occlusionState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "occlusionState"))]
    pub fn occlusion_state(&self) -> NsWindowOcclusionState {
        match self.absent {}
    }

    /// `AppKit.NSWindow.titlebarSeparatorStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "titlebarSeparatorStyle"))]
    pub fn titlebar_separator_style(&self) -> NsTitlebarSeparatorStyle {
        match self.absent {}
    }
}

impl NsWindow {
    /// Sets `AppKit.NSWindow.titlebarSeparatorStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "titlebarSeparatorStyle", set)
    )]
    pub fn set_titlebar_separator_style(&self, value: NsTitlebarSeparatorStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.contentViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentViewController"))]
    pub fn content_view_controller(&self) -> Option<NsViewController> {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.contentViewController`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentViewController", set)
    )]
    pub fn set_content_view_controller(&self, value: Option<&NsViewController>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.init(contentViewController:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(contentViewController:)"))]
    pub fn with_content_view_controller(
        main: MainThread,
        content_view_controller: &NsViewController,
    ) -> NsWindow {
        let _ = content_view_controller;
        main.never()
    }

    /// `AppKit.NSWindow.performDrag(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "performDrag(with:)"))]
    pub fn perform_drag(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSWindow.initialFirstResponder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "initialFirstResponder"))]
    pub fn initial_first_responder(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.initialFirstResponder`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "initialFirstResponder", set)
    )]
    pub fn set_initial_first_responder(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.selectNextKeyView(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectNextKeyView(_:)"))]
    pub fn select_next_key_view(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSWindow.selectPreviousKeyView(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectPreviousKeyView(_:)"))]
    pub fn select_previous_key_view(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSWindow.selectKeyView(following:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectKeyView(following:)"))]
    pub fn select_key_view_following(&self, view: &NsView) {
        let _ = view;
        match self.absent {}
    }
}
