// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTableHeaderView {
    /// `AppKit.NSTableHeaderView.tableView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tableView"))]
    pub fn table_view(&self) -> Option<NsTableView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableHeaderView.tableView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tableView", set))]
    pub fn set_table_view(&self, value: Option<&NsTableView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableHeaderView.draggedColumn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "draggedColumn"))]
    pub fn dragged_column(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSTableHeaderView.draggedDistance`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "draggedDistance"))]
    pub fn dragged_distance(&self) -> f64 {
        match self.absent {}
    }

    /// `AppKit.NSTableHeaderView.resizedColumn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "resizedColumn"))]
    pub fn resized_column(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSTableHeaderView.headerRect(ofColumn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "headerRect(ofColumn:)"))]
    pub fn header_rect(&self, column: isize) -> CgRect {
        let _ = column;
        match self.absent {}
    }

    /// `AppKit.NSTableHeaderView.column(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "column(at:)"))]
    pub fn column(&self, point: CgPoint) -> isize {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSTableHeaderView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsTableHeaderView {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSTableHeaderView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsTableHeaderView> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSTableHeaderView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsTableHeaderView {
        main.never()
    }
}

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
