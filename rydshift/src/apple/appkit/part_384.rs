// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `AppKit.NSTableView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSTableView", main_actor)
)]
pub struct NsTableView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsTableView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsTableView {
    /// The value as a `AppKit.NSControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_control(&self) -> NsControl {
        match self.absent {}
    }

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

    /// The value, where `object` is a `AppKit.NSTableView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTableView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTableView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTableView {
    /// `AppKit.NSTableView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsTableView {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSTableView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsTableView> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSTableView.headerView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "headerView"))]
    pub fn header_view(&self) -> Option<NsTableHeaderView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.headerView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "headerView", set))]
    pub fn set_header_view(&self, value: Option<&NsTableHeaderView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableView.cornerView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cornerView"))]
    pub fn corner_view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.cornerView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cornerView", set))]
    pub fn set_corner_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableView.allowsColumnReordering`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsColumnReordering"))]
    pub fn allows_column_reordering(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.allowsColumnReordering`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsColumnReordering", set)
    )]
    pub fn set_allows_column_reordering(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableView.allowsColumnResizing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsColumnResizing"))]
    pub fn allows_column_resizing(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.allowsColumnResizing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsColumnResizing", set))]
    pub fn set_allows_column_resizing(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
