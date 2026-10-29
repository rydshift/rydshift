// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTableColumn {
    /// Sets `AppKit.NSTableColumn.sortDescriptorPrototype`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sortDescriptorPrototype", set)
    )]
    pub fn set_sort_descriptor_prototype(&self, value: Option<&NsSortDescriptor>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableColumn.resizingMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "resizingMask"))]
    pub fn resizing_mask(&self) -> NsTableColumnResizingOptions {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableColumn.resizingMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "resizingMask", set))]
    pub fn set_resizing_mask(&self, value: NsTableColumnResizingOptions) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableColumn.headerToolTip`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "headerToolTip"))]
    pub fn header_tool_tip(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableColumn.headerToolTip`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "headerToolTip", set))]
    pub fn set_header_tool_tip(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableColumn.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden"))]
    pub fn is_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableColumn.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden", set))]
    pub fn set_is_hidden(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableColumn.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsTableColumn {
        main.never()
    }

    /// `AppKit.NSTableColumn.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `AppKit.NSTableColumn.ResizingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSTableColumn.ResizingOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTableColumnResizingOptions(pub usize);

impl std::ops::BitOr for NsTableColumnResizingOptions {
    type Output = NsTableColumnResizingOptions;

    fn bitor(self, other: NsTableColumnResizingOptions) -> NsTableColumnResizingOptions {
        NsTableColumnResizingOptions(self.0 | other.0)
    }
}

impl NsTableColumnResizingOptions {
    /// `AppKit.NSTableColumn.ResizingOptions.autoresizingMask`.
    pub const AUTORESIZING_MASK: NsTableColumnResizingOptions = NsTableColumnResizingOptions(1);

    /// `AppKit.NSTableColumn.ResizingOptions.userResizingMask`.
    pub const USER_RESIZING_MASK: NsTableColumnResizingOptions = NsTableColumnResizingOptions(2);
}

/// `AppKit.NSTableHeaderCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSTableHeaderCell", main_actor)
)]
pub struct NsTableHeaderCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsTableHeaderCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsTableHeaderCell {
    /// The value as a `AppKit.NSTextFieldCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_text_field_cell(&self) -> NsTextFieldCell {
        match self.absent {}
    }

    /// The value as a `AppKit.NSActionCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_action_cell(&self) -> NsActionCell {
        match self.absent {}
    }

    /// The value as a `AppKit.NSCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_cell(&self) -> NsCell {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTableHeaderCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTableHeaderCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTableHeaderCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTableHeaderCell {
    /// `AppKit.NSTableHeaderCell.drawSortIndicator(withFrame:in:ascending:priority:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "drawSortIndicator(withFrame:in:ascending:priority:)")
    )]
    pub fn draw_sort_indicator(
        &self,
        cell_frame: CgRect,
        control_view: &NsView,
        ascending: bool,
        priority: isize,
    ) {
        let _ = (cell_frame, control_view, ascending, priority);
        match self.absent {}
    }

    /// `AppKit.NSTableHeaderCell.sortIndicatorRect(forBounds:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "sortIndicatorRect(forBounds:)")
    )]
    pub fn sort_indicator_rect(&self, rect: CgRect) -> CgRect {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSTableHeaderCell.init(textCell:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(textCell:)"))]
    pub fn with_text_cell(main: MainThread, string: &str) -> NsTableHeaderCell {
        let _ = string;
        main.never()
    }

    /// `AppKit.NSTableHeaderCell.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> NsTableHeaderCell {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSTableHeaderCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsTableHeaderCell {
        main.never()
    }
}
