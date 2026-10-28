// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSTableRowView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSTableRowView", main_actor)
)]
pub struct NsTableRowView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsTableRowView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsTableRowView {
    /// The value as a `AppKit.NSView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view(&self) -> NsView {
        match self.absent {}
    }

    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTableRowView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTableRowView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTableRowView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTableRowView {
    /// `AppKit.NSTableRowView.selectionHighlightStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionHighlightStyle"))]
    pub fn selection_highlight_style(&self) -> NsTableViewSelectionHighlightStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableRowView.selectionHighlightStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "selectionHighlightStyle", set)
    )]
    pub fn set_selection_highlight_style(&self, value: NsTableViewSelectionHighlightStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableRowView.isEmphasized`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEmphasized"))]
    pub fn is_emphasized(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableRowView.isEmphasized`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEmphasized", set))]
    pub fn set_is_emphasized(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableRowView.isGroupRowStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isGroupRowStyle"))]
    pub fn is_group_row_style(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableRowView.isGroupRowStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isGroupRowStyle", set))]
    pub fn set_is_group_row_style(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableRowView.isSelected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelected"))]
    pub fn is_selected(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableRowView.isSelected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelected", set))]
    pub fn set_is_selected(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableRowView.isPreviousRowSelected`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isPreviousRowSelected"))]
    pub fn is_previous_row_selected(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableRowView.isPreviousRowSelected`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isPreviousRowSelected", set)
    )]
    pub fn set_is_previous_row_selected(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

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
