// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTableRowView {
    /// `AppKit.NSTableRowView.isNextRowSelected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isNextRowSelected"))]
    pub fn is_next_row_selected(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableRowView.isNextRowSelected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isNextRowSelected", set))]
    pub fn set_is_next_row_selected(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableRowView.isFloating`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFloating"))]
    pub fn is_floating(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableRowView.isFloating`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFloating", set))]
    pub fn set_is_floating(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableRowView.isTargetForDropOperation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTargetForDropOperation"))]
    pub fn is_target_for_drop_operation(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableRowView.isTargetForDropOperation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isTargetForDropOperation", set)
    )]
    pub fn set_is_target_for_drop_operation(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableRowView.draggingDestinationFeedbackStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "draggingDestinationFeedbackStyle")
    )]
    pub fn dragging_destination_feedback_style(
        &self,
    ) -> NsTableViewDraggingDestinationFeedbackStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableRowView.draggingDestinationFeedbackStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "draggingDestinationFeedbackStyle", set)
    )]
    pub fn set_dragging_destination_feedback_style(
        &self,
        value: NsTableViewDraggingDestinationFeedbackStyle,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableRowView.indentationForDropOperation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "indentationForDropOperation")
    )]
    pub fn indentation_for_drop_operation(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableRowView.indentationForDropOperation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "indentationForDropOperation", set)
    )]
    pub fn set_indentation_for_drop_operation(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

impl NsTableRowView {
    /// `AppKit.NSTableRowView.interiorBackgroundStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "interiorBackgroundStyle"))]
    pub fn interior_background_style(&self) -> NsViewBackgroundStyle {
        match self.absent {}
    }

    /// `AppKit.NSTableRowView.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> NsColor {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableRowView.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&self, value: &NsColor) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableRowView.drawBackground(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawBackground(in:)"))]
    pub fn draw_background(&self, dirty_rect: CgRect) {
        let _ = dirty_rect;
        match self.absent {}
    }

    /// `AppKit.NSTableRowView.drawSelection(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawSelection(in:)"))]
    pub fn draw_selection(&self, dirty_rect: CgRect) {
        let _ = dirty_rect;
        match self.absent {}
    }

    /// `AppKit.NSTableRowView.drawSeparator(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawSeparator(in:)"))]
    pub fn draw_separator(&self, dirty_rect: CgRect) {
        let _ = dirty_rect;
        match self.absent {}
    }

    /// `AppKit.NSTableRowView.drawDraggingDestinationFeedback(in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "drawDraggingDestinationFeedback(in:)")
    )]
    pub fn draw_dragging_destination_feedback(&self, dirty_rect: CgRect) {
        let _ = dirty_rect;
        match self.absent {}
    }

    /// `AppKit.NSTableRowView.numberOfColumns`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfColumns"))]
    pub fn number_of_columns(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSTableRowView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsTableRowView {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSTableRowView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsTableRowView> {
        let _ = coder;
        main.never()
    }
}

impl NsTableRowView {
    /// `AppKit.NSTableRowView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsTableRowView {
        main.never()
    }

    /// `AppKit.NSTableRowView.accessibilityIndex()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityIndex()"))]
    pub fn accessibility_index(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSTableRowView.accessibilityDisclosureLevel()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityDisclosureLevel()")
    )]
    pub fn accessibility_disclosure_level(&self) -> isize {
        match self.absent {}
    }
}
