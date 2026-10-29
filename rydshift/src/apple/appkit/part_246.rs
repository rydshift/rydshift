// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsMatrix {
    /// `AppKit.NSMatrix.scrollCellToVisible(atRow:column:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollCellToVisible(atRow:column:)")
    )]
    pub fn scroll_cell_to_visible(&self, row: isize, col: isize) {
        let _ = (row, col);
        match self.absent {}
    }

    /// `AppKit.NSMatrix.mouseDownFlags`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mouseDownFlags"))]
    pub fn mouse_down_flags(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSMatrix.mouseDown(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "mouseDown(with:)"))]
    pub fn mouse_down(&self, event: &NsEvent) {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.performKeyEquivalent(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "performKeyEquivalent(with:)"))]
    pub fn perform_key_equivalent(&self, event: &NsEvent) -> bool {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.sendAction()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sendAction()"))]
    pub fn send_action(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSMatrix.sendDoubleAction()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sendDoubleAction()"))]
    pub fn send_double_action(&self) {
        match self.absent {}
    }

    /// `AppKit.NSMatrix.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsMatrixDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSMatrix.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsMatrixDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.textShouldBeginEditing(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textShouldBeginEditing(_:)"))]
    pub fn text_should_begin_editing(&self, text_object: &NsText) -> bool {
        let _ = text_object;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.textShouldEndEditing(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textShouldEndEditing(_:)"))]
    pub fn text_should_end_editing(&self, text_object: &NsText) -> bool {
        let _ = text_object;
        match self.absent {}
    }
}

impl NsMatrix {
    /// `AppKit.NSMatrix.textDidBeginEditing(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textDidBeginEditing(_:)"))]
    pub fn text_did_begin_editing(&self, notification: &Notification) {
        let _ = notification;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.textDidEndEditing(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textDidEndEditing(_:)"))]
    pub fn text_did_end_editing(&self, notification: &Notification) {
        let _ = notification;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.textDidChange(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textDidChange(_:)"))]
    pub fn text_did_change(&self, notification: &Notification) {
        let _ = notification;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.selectText(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectText(_:)"))]
    pub fn select_text(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.selectText(atRow:column:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectText(atRow:column:)"))]
    pub fn select_text_at_row_column(&self, row: isize, col: isize) -> Option<NsCell> {
        let _ = (row, col);
        match self.absent {}
    }

    /// `AppKit.NSMatrix.acceptsFirstMouse(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "acceptsFirstMouse(for:)"))]
    pub fn accepts_first_mouse(&self, event: Option<&NsEvent>) -> bool {
        let _ = event;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.resetCursorRects()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resetCursorRects()"))]
    pub fn reset_cursor_rects(&self) {
        match self.absent {}
    }

    /// `AppKit.NSMatrix.setToolTip(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setToolTip(_:for:)"))]
    pub fn set_tool_tip(&self, tool_tip_string: Option<&str>, cell: &NsCell) {
        let _ = (tool_tip_string, cell);
        match self.absent {}
    }

    /// `AppKit.NSMatrix.toolTip(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "toolTip(for:)"))]
    pub fn tool_tip(&self, cell: &NsCell) -> Option<String> {
        let _ = cell;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.autorecalculatesCellSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autorecalculatesCellSize"))]
    pub fn autorecalculates_cell_size(&self) -> bool {
        match self.absent {}
    }
}

impl NsMatrix {
    /// Sets `AppKit.NSMatrix.autorecalculatesCellSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "autorecalculatesCellSize", set)
    )]
    pub fn set_autorecalculates_cell_size(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.selectedCell()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectedCell()"))]
    pub fn selected_cell(&self) -> Option<NsCell> {
        match self.absent {}
    }

    /// `AppKit.NSMatrix.tabKeyTraversesCells`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabKeyTraversesCells"))]
    pub fn tab_key_traverses_cells(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSMatrix.tabKeyTraversesCells`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabKeyTraversesCells", set))]
    pub fn set_tab_key_traverses_cells(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.keyCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyCell"))]
    pub fn key_cell(&self) -> Option<NsCell> {
        match self.absent {}
    }

    /// Sets `AppKit.NSMatrix.keyCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyCell", set))]
    pub fn set_key_cell(&self, value: Option<&NsCell>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMatrix.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsMatrix> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSMatrix.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsMatrix {
        main.never()
    }

    /// `AppKit.NSMatrix.validateUserInterfaceItem(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "validateUserInterfaceItem(_:)")
    )]
    pub fn validate_user_interface_item(&self, item: &AnyNsValidatedUserInterfaceItem) -> bool {
        let _ = item;
        match self.absent {}
    }
}
