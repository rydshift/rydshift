// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsWindow {
    /// `AppKit.NSWindow.willStartLiveResizeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willStartLiveResizeNotification")
    )]
    pub fn will_start_live_resize_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.didEndLiveResizeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didEndLiveResizeNotification")
    )]
    pub fn did_end_live_resize_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.willEnterFullScreenNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willEnterFullScreenNotification")
    )]
    pub fn will_enter_full_screen_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.didEnterFullScreenNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didEnterFullScreenNotification")
    )]
    pub fn did_enter_full_screen_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSWindow.willExitFullScreenNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willExitFullScreenNotification")
    )]
    pub fn will_exit_full_screen_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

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
}

impl NsWindow {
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
}
