// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextTable {
    /// `AppKit.NSTextTable.numberOfColumns`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfColumns"))]
    pub fn number_of_columns(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextTable.numberOfColumns`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfColumns", set))]
    pub fn set_number_of_columns(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextTable.layoutAlgorithm`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutAlgorithm"))]
    pub fn layout_algorithm(&self) -> NsTextTableLayoutAlgorithm {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextTable.layoutAlgorithm`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutAlgorithm", set))]
    pub fn set_layout_algorithm(&self, value: NsTextTableLayoutAlgorithm) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextTable.collapsesBorders`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collapsesBorders"))]
    pub fn collapses_borders(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextTable.collapsesBorders`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "collapsesBorders", set))]
    pub fn set_collapses_borders(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextTable.hidesEmptyCells`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hidesEmptyCells"))]
    pub fn hides_empty_cells(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextTable.hidesEmptyCells`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hidesEmptyCells", set))]
    pub fn set_hides_empty_cells(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextTable.rect(for:layoutAt:in:textContainer:characterRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "rect(for:layoutAt:in:textContainer:characterRange:)")
    )]
    pub fn rect(
        &self,
        block: &NsTextTableBlock,
        starting_point: CgPoint,
        rect: CgRect,
        text_container: &NsTextContainer,
        char_range: NsRange,
    ) -> CgRect {
        let _ = (block, starting_point, rect, text_container, char_range);
        match self.absent {}
    }

    /// `AppKit.NSTextTable.boundsRect(for:contentRect:in:textContainer:characterRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "boundsRect(for:contentRect:in:textContainer:characterRange:)"
        )
    )]
    pub fn bounds_rect(
        &self,
        block: &NsTextTableBlock,
        content_rect: CgRect,
        rect: CgRect,
        text_container: &NsTextContainer,
        char_range: NsRange,
    ) -> CgRect {
        let _ = (block, content_rect, rect, text_container, char_range);
        match self.absent {}
    }
}

impl NsTextTable {
    /// `AppKit.NSTextTable.drawBackground(for:withFrame:in:characterRange:layoutManager:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "drawBackground(for:withFrame:in:characterRange:layoutManager:)"
        )
    )]
    pub fn draw_background(
        &self,
        block: &NsTextTableBlock,
        frame_rect: CgRect,
        control_view: &NsView,
        char_range: NsRange,
        layout_manager: &NsLayoutManager,
    ) {
        let _ = (block, frame_rect, control_view, char_range, layout_manager);
        match self.absent {}
    }

    /// `AppKit.NSTextTable.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextTable {
        platform.never()
    }

    /// `AppKit.NSTextTable.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsTextTable> {
        let _ = coder;
        platform.never()
    }
}

/// `AppKit.NSTextTableBlock`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTextTableBlock"))]
pub struct NsTextTableBlock {
    pub(crate) absent: Absent,
}

impl Clone for NsTextTableBlock {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextTableBlock {
    /// The value as a `AppKit.NSTextBlock`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_text_block(&self) -> NsTextBlock {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTextTableBlock`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextTableBlock> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextTableBlock) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
