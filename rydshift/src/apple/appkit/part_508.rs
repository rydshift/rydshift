// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsView {
    /// `AppKit.NSView.focusRingMaskBounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "focusRingMaskBounds"))]
    pub fn focus_ring_mask_bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSView.noteFocusRingMaskChanged()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "noteFocusRingMaskChanged()"))]
    pub fn note_focus_ring_mask_changed(&self) {
        match self.absent {}
    }

    /// `AppKit.NSView.writeEPS(inside:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "writeEPS(inside:to:)"))]
    pub fn write_eps(&self, rect: CgRect, pasteboard: &NsPasteboard) {
        let _ = (rect, pasteboard);
        match self.absent {}
    }

    /// `AppKit.NSView.dataWithEPS(inside:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dataWithEPS(inside:)"))]
    pub fn data_with_eps(&self, rect: CgRect) -> Vec<u8> {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSView.writePDF(inside:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "writePDF(inside:to:)"))]
    pub fn write_pdf(&self, rect: CgRect, pasteboard: &NsPasteboard) {
        let _ = (rect, pasteboard);
        match self.absent {}
    }

    /// `AppKit.NSView.dataWithPDF(inside:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dataWithPDF(inside:)"))]
    pub fn data_with_pdf(&self, rect: CgRect) -> Vec<u8> {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSView.printView(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "printView(_:)"))]
    pub fn print_view(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSView.heightAdjustLimit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "heightAdjustLimit"))]
    pub fn height_adjust_limit(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSView.widthAdjustLimit`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "widthAdjustLimit"))]
    pub fn width_adjust_limit(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSView.rectForPage(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rectForPage(_:)"))]
    pub fn rect_for_page(&self, page: isize) -> CgRect {
        let _ = page;
        match self.absent {}
    }
}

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

    /// `AppKit.NSView.beginDraggingSession(with:event:source:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "beginDraggingSession(with:event:source:)")
    )]
    pub fn begin_dragging_session(
        &self,
        items: &[&NsDraggingItem],
        event: &NsEvent,
        source: &AnyNsDraggingSource,
    ) -> NsDraggingSession {
        let _ = (items, event, source);
        match self.absent {}
    }
}

impl NsView {
    /// `AppKit.NSView.registeredDraggedTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "registeredDraggedTypes"))]
    pub fn registered_dragged_types(&self) -> Vec<NsPasteboardPasteboardType> {
        match self.absent {}
    }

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
}
