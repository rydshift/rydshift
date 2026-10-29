// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `AppKit.NSTableView.dataSource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dataSource"))]
    pub fn data_source(&self) -> Option<AnyNsTableViewDataSource> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.dataSource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dataSource", set))]
    pub fn set_data_source(&self, value: Option<&AnyNsTableViewDataSource>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableView.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsTableViewDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsTableViewDelegate>) {
        let _ = value;
        match self.absent {}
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
}

impl NsTableView {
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

    /// `AppKit.NSTableView.columnAutoresizingStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "columnAutoresizingStyle"))]
    pub fn column_autoresizing_style(&self) -> NsTableViewColumnAutoresizingStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.columnAutoresizingStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "columnAutoresizingStyle", set)
    )]
    pub fn set_column_autoresizing_style(&self, value: NsTableViewColumnAutoresizingStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableView.gridStyleMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "gridStyleMask"))]
    pub fn grid_style_mask(&self) -> NsTableViewGridLineStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.gridStyleMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "gridStyleMask", set))]
    pub fn set_grid_style_mask(&self, value: NsTableViewGridLineStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableView.intercellSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "intercellSpacing"))]
    pub fn intercell_spacing(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.intercellSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "intercellSpacing", set))]
    pub fn set_intercell_spacing(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }
}
