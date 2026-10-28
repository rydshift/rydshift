// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsView {
    /// `AppKit.NSView.locationOfPrintRect(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "locationOfPrintRect(_:)"))]
    pub fn location_of_print_rect(&self, rect: CgRect) -> CgPoint {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSView.drawPageBorder(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawPageBorder(with:)"))]
    pub fn draw_page_border(&self, border_size: CgSize) {
        let _ = border_size;
        match self.absent {}
    }

    /// `AppKit.NSView.pageHeader`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pageHeader"))]
    pub fn page_header(&self) -> NsAttributedString {
        match self.absent {}
    }

    /// `AppKit.NSView.pageFooter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pageFooter"))]
    pub fn page_footer(&self) -> NsAttributedString {
        match self.absent {}
    }

    /// `AppKit.NSView.printJobTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "printJobTitle"))]
    pub fn print_job_title(&self) -> String {
        match self.absent {}
    }

    /// `AppKit.NSView.beginDocument()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "beginDocument()"))]
    pub fn begin_document(&self) {
        match self.absent {}
    }

    /// `AppKit.NSView.endDocument()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endDocument()"))]
    pub fn end_document(&self) {
        match self.absent {}
    }

    /// `AppKit.NSView.beginPage(in:atPlacement:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "beginPage(in:atPlacement:)"))]
    pub fn begin_page(&self, rect: CgRect, location: CgPoint) {
        let _ = (rect, location);
        match self.absent {}
    }

    /// `AppKit.NSView.endPage()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endPage()"))]
    pub fn end_page(&self) {
        match self.absent {}
    }

    /// `AppKit.NSView.registeredDraggedTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "registeredDraggedTypes"))]
    pub fn registered_dragged_types(&self) -> Vec<NsPasteboardPasteboardType> {
        match self.absent {}
    }
}

impl NsView {
    /// `AppKit.NSView.registerForDraggedTypes(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "registerForDraggedTypes(_:)"))]
    pub fn register_for_dragged_types(&self, new_types: &[&NsPasteboardPasteboardType]) {
        let _ = new_types;
        match self.absent {}
    }

    /// `AppKit.NSView.unregisterDraggedTypes()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "unregisterDraggedTypes()"))]
    pub fn unregister_dragged_types(&self) {
        match self.absent {}
    }

    /// `AppKit.NSView.isInFullScreenMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isInFullScreenMode"))]
    pub fn is_in_full_screen_mode(&self) -> bool {
        match self.absent {}
    }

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
}

impl NsView {
    /// Sets `AppKit.NSView.allowedTouchTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedTouchTypes", set))]
    pub fn set_allowed_touch_types(&self, value: &NsTouchTouchTypeMask) {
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

    /// `AppKit.NSView.addTrackingArea(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addTrackingArea(_:)"))]
    pub fn add_tracking_area(&self, tracking_area: &NsTrackingArea) {
        let _ = tracking_area;
        match self.absent {}
    }
}
