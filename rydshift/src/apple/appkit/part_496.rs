// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsWindow {
    /// `AppKit.NSWindow.didExitFullScreenNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didExitFullScreenNotification")
    )]
    pub fn did_exit_full_screen_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.willEnterVersionBrowserNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willEnterVersionBrowserNotification")
    )]
    pub fn will_enter_version_browser_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.didEnterVersionBrowserNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didEnterVersionBrowserNotification")
    )]
    pub fn did_enter_version_browser_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.willExitVersionBrowserNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willExitVersionBrowserNotification")
    )]
    pub fn will_exit_version_browser_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.didExitVersionBrowserNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didExitVersionBrowserNotification")
    )]
    pub fn did_exit_version_browser_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.didChangeOcclusionStateNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeOcclusionStateNotification")
    )]
    pub fn did_change_occlusion_state_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsWindow {
        main.never()
    }

    /// `AppKit.NSWindow.accessibilityLayoutPoint(forScreenPoint:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityLayoutPoint(forScreenPoint:)")
    )]
    pub fn accessibility_layout_point(&self, point: CgPoint) -> CgPoint {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSWindow.accessibilityLayoutSize(forScreenSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityLayoutSize(forScreenSize:)")
    )]
    pub fn accessibility_layout_size(&self, size: CgSize) -> CgSize {
        let _ = size;
        match self.absent {}
    }

    /// `AppKit.NSWindow.accessibilityScreenPoint(forLayoutPoint:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityScreenPoint(forLayoutPoint:)")
    )]
    pub fn accessibility_screen_point(&self, point: CgPoint) -> CgPoint {
        let _ = point;
        match self.absent {}
    }
}

impl NsWindow {
    /// `AppKit.NSWindow.accessibilityScreenSize(forLayoutSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityScreenSize(forLayoutSize:)")
    )]
    pub fn accessibility_screen_size(&self, size: CgSize) -> CgSize {
        let _ = size;
        match self.absent {}
    }

    /// `AppKit.NSWindow.accessibilityAttributedString(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityAttributedString(for:)")
    )]
    pub fn accessibility_attributed_string(&self, range: NsRange) -> Option<NsAttributedString> {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSWindow.accessibilityRange(forLine:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityRange(forLine:)")
    )]
    pub fn accessibility_range_for_line(&self, line: isize) -> NsRange {
        let _ = line;
        match self.absent {}
    }

    /// `AppKit.NSWindow.accessibilityString(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityString(for:)"))]
    pub fn accessibility_string(&self, range: NsRange) -> Option<String> {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSWindow.accessibilityRange(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityRange(for:)"))]
    pub fn accessibility_range_for(&self, point: CgPoint) -> NsRange {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSWindow.accessibilityFrame(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityFrame(for:)"))]
    pub fn accessibility_frame_for(&self, range: NsRange) -> CgRect {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSWindow.accessibilityRTF(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityRTF(for:)"))]
    pub fn accessibility_rtf(&self, range: NsRange) -> Option<Vec<u8>> {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSWindow.accessibilityStyleRange(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityStyleRange(for:)")
    )]
    pub fn accessibility_style_range(&self, index: isize) -> NsRange {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSWindow.accessibilityLine(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityLine(for:)"))]
    pub fn accessibility_line(&self, index: isize) -> isize {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSWindow.accessibilityPerformCancel()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformCancel()")
    )]
    pub fn accessibility_perform_cancel(&self) -> bool {
        match self.absent {}
    }
}
