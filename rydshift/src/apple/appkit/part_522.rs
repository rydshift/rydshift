// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsView {
    /// `AppKit.NSView.showDefinition(for:at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "showDefinition(for:at:)"))]
    pub fn show_definition(
        &self,
        attr_string: Option<&NsAttributedString>,
        text_baseline_origin: CgPoint,
    ) {
        let _ = (attr_string, text_baseline_origin);
        match self.absent {}
    }

    /// `AppKit.NSView.isDrawingFindIndicator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDrawingFindIndicator"))]
    pub fn is_drawing_find_indicator(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSView.gestureRecognizers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "gestureRecognizers"))]
    pub fn gesture_recognizers(&self) -> Vec<NsGestureRecognizer> {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.gestureRecognizers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "gestureRecognizers", set))]
    pub fn set_gesture_recognizers(&self, value: &[&NsGestureRecognizer]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.addGestureRecognizer(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addGestureRecognizer(_:)"))]
    pub fn add_gesture_recognizer(&self, gesture_recognizer: &NsGestureRecognizer) {
        let _ = gesture_recognizer;
        match self.absent {}
    }

    /// `AppKit.NSView.removeGestureRecognizer(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeGestureRecognizer(_:)"))]
    pub fn remove_gesture_recognizer(&self, gesture_recognizer: &NsGestureRecognizer) {
        let _ = gesture_recognizer;
        match self.absent {}
    }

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
}

impl NsView {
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
}

impl NsView {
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

    /// `AppKit.NSView.didUpdateTrackingAreasNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didUpdateTrackingAreasNotification")
    )]
    pub fn did_update_tracking_areas_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSView.leadingAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leadingAnchor"))]
    pub fn leading_anchor(&self) -> NsLayoutXAxisAnchor {
        match self.absent {}
    }

    /// `AppKit.NSView.trailingAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trailingAnchor"))]
    pub fn trailing_anchor(&self) -> NsLayoutXAxisAnchor {
        match self.absent {}
    }

    /// `AppKit.NSView.leftAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leftAnchor"))]
    pub fn left_anchor(&self) -> NsLayoutXAxisAnchor {
        match self.absent {}
    }
}
