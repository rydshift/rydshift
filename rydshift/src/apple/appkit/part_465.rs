// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextTableBlock {
    /// `AppKit.NSTextTableBlock.init(table:startingRow:rowSpan:startingColumn:columnSpan:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(table:startingRow:rowSpan:startingColumn:columnSpan:)")
    )]
    pub fn with_table_starting_row_row_span_starting_column_column_span(
        platform: Platform,
        table: &NsTextTable,
        row: isize,
        row_span: isize,
        col: isize,
        col_span: isize,
    ) -> NsTextTableBlock {
        let _ = (table, row, row_span, col, col_span);
        platform.never()
    }

    /// `AppKit.NSTextTableBlock.table`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "table"))]
    pub fn table(&self) -> NsTextTable {
        match self.absent {}
    }

    /// `AppKit.NSTextTableBlock.startingRow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startingRow"))]
    pub fn starting_row(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSTextTableBlock.rowSpan`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rowSpan"))]
    pub fn row_span(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSTextTableBlock.startingColumn`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "startingColumn"))]
    pub fn starting_column(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSTextTableBlock.columnSpan`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "columnSpan"))]
    pub fn column_span(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSTextTableBlock.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextTableBlock {
        platform.never()
    }

    /// `AppKit.NSTextTableBlock.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsTextTableBlock> {
        let _ = coder;
        platform.never()
    }
}

/// `AppKit.NSTextTable.LayoutAlgorithm`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSTextTable.LayoutAlgorithm")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTextTableLayoutAlgorithm(pub usize);

impl NsTextTableLayoutAlgorithm {
    /// `AppKit.NSTextTable.LayoutAlgorithm.automaticLayoutAlgorithm`.
    pub const AUTOMATIC_LAYOUT_ALGORITHM: NsTextTableLayoutAlgorithm =
        NsTextTableLayoutAlgorithm(0);

    /// `AppKit.NSTextTable.LayoutAlgorithm.fixedLayoutAlgorithm`.
    pub const FIXED_LAYOUT_ALGORITHM: NsTextTableLayoutAlgorithm = NsTextTableLayoutAlgorithm(1);
}

/// `AppKit.NSTextView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSTextView", main_actor)
)]
pub struct NsTextView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsTextView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsTextView {
    /// The value as a `AppKit.NSText`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_text(&self) -> NsText {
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

    /// The value, where `object` is a `AppKit.NSTextView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTextView {
    /// `AppKit.NSTextView.init(frame:textContainer:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:textContainer:)"))]
    pub fn with_frame_text_container(
        main: MainThread,
        frame_rect: CgRect,
        container: Option<&NsTextContainer>,
    ) -> NsTextView {
        let _ = (frame_rect, container);
        main.never()
    }

    /// `AppKit.NSTextView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsTextView> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSTextView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsTextView {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSTextView.init(usingTextLayoutManager:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(usingTextLayoutManager:)"))]
    pub fn with_using_text_layout_manager(
        main: MainThread,
        using_text_layout_manager: bool,
    ) -> NsTextView {
        let _ = using_text_layout_manager;
        main.never()
    }

    /// `AppKit.NSTextView.textContainer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textContainer"))]
    pub fn text_container(&self) -> Option<NsTextContainer> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.textContainer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textContainer", set))]
    pub fn set_text_container(&self, value: Option<&NsTextContainer>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.replaceTextContainer(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "replaceTextContainer(_:)"))]
    pub fn replace_text_container(&self, new_container: &NsTextContainer) {
        let _ = new_container;
        match self.absent {}
    }

    /// `AppKit.NSTextView.textContainerInset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textContainerInset"))]
    pub fn text_container_inset(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.textContainerInset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textContainerInset", set))]
    pub fn set_text_container_inset(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.textContainerOrigin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textContainerOrigin"))]
    pub fn text_container_origin(&self) -> CgPoint {
        match self.absent {}
    }
}
