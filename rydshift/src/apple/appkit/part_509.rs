// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsView {
    /// `AppKit.NSView.allowedTouchTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedTouchTypes"))]
    pub fn allowed_touch_types(&self) -> NsTouchTouchTypeMask {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.allowedTouchTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedTouchTypes", set))]
    pub fn set_allowed_touch_types(&self, value: NsTouchTouchTypeMask) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.safeAreaInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "safeAreaInsets"))]
    pub fn safe_area_insets(&self) -> NsEdgeInsets {
        match self.absent {}
    }

    /// `AppKit.NSView.additionalSafeAreaInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "additionalSafeAreaInsets"))]
    pub fn additional_safe_area_insets(&self) -> NsEdgeInsets {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.additionalSafeAreaInsets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "additionalSafeAreaInsets", set)
    )]
    pub fn set_additional_safe_area_insets(&self, value: NsEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.safeAreaLayoutGuide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "safeAreaLayoutGuide"))]
    pub fn safe_area_layout_guide(&self) -> NsLayoutGuide {
        match self.absent {}
    }

    /// `AppKit.NSView.safeAreaRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "safeAreaRect"))]
    pub fn safe_area_rect(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSView.layoutMarginsGuide`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutMarginsGuide"))]
    pub fn layout_margins_guide(&self) -> NsLayoutGuide {
        match self.absent {}
    }

    /// `AppKit.NSView.prefersCompactControlSizeMetrics`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "prefersCompactControlSizeMetrics",
            available = "macOS 26.0"
        )
    )]
    pub fn prefers_compact_control_size_metrics(&self, since: SinceMacos26_0) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// Sets `AppKit.NSView.prefersCompactControlSizeMetrics`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "prefersCompactControlSizeMetrics",
            set,
            available = "macOS 26.0"
        )
    )]
    pub fn set_prefers_compact_control_size_metrics(&self, since: SinceMacos26_0, value: bool) {
        let _ = (since, value);
        match self.absent {}
    }
}

impl NsView {
    /// `AppKit.NSView.addTrackingArea(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addTrackingArea(_:)"))]
    pub fn add_tracking_area(&self, tracking_area: &NsTrackingArea) {
        let _ = tracking_area;
        match self.absent {}
    }

    /// `AppKit.NSView.removeTrackingArea(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeTrackingArea(_:)"))]
    pub fn remove_tracking_area(&self, tracking_area: &NsTrackingArea) {
        let _ = tracking_area;
        match self.absent {}
    }

    /// `AppKit.NSView.trackingAreas`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trackingAreas"))]
    pub fn tracking_areas(&self) -> Vec<NsTrackingArea> {
        match self.absent {}
    }

    /// `AppKit.NSView.updateTrackingAreas()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateTrackingAreas()"))]
    pub fn update_tracking_areas(&self) {
        match self.absent {}
    }

    /// `AppKit.NSView.addCursorRect(_:cursor:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addCursorRect(_:cursor:)"))]
    pub fn add_cursor_rect(&self, rect: CgRect, object: &NsCursor) {
        let _ = (rect, object);
        match self.absent {}
    }

    /// `AppKit.NSView.removeCursorRect(_:cursor:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeCursorRect(_:cursor:)"))]
    pub fn remove_cursor_rect(&self, rect: CgRect, object: &NsCursor) {
        let _ = (rect, object);
        match self.absent {}
    }

    /// `AppKit.NSView.discardCursorRects()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "discardCursorRects()"))]
    pub fn discard_cursor_rects(&self) {
        match self.absent {}
    }

    /// `AppKit.NSView.resetCursorRects()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resetCursorRects()"))]
    pub fn reset_cursor_rects(&self) {
        match self.absent {}
    }

    /// `AppKit.NSView.frameDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "frameDidChangeNotification")
    )]
    pub fn frame_did_change_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSView.boundsDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "boundsDidChangeNotification")
    )]
    pub fn bounds_did_change_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }
}
