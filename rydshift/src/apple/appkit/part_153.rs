// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsControl {
    /// Sets `AppKit.NSControl.baseWritingDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "baseWritingDirection", set))]
    pub fn set_base_writing_direction(&self, value: NsWritingDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSControl.allowsExpansionToolTips`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsExpansionToolTips"))]
    pub fn allows_expansion_tool_tips(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSControl.allowsExpansionToolTips`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsExpansionToolTips", set)
    )]
    pub fn set_allows_expansion_tool_tips(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSControl.expansionFrame(withFrame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "expansionFrame(withFrame:)"))]
    pub fn expansion_frame(&self, content_frame: CgRect) -> CgRect {
        let _ = content_frame;
        match self.absent {}
    }

    /// `AppKit.NSControl.draw(withExpansionFrame:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "draw(withExpansionFrame:in:)")
    )]
    pub fn draw(&self, content_frame: CgRect, view: &NsView) {
        let _ = (content_frame, view);
        match self.absent {}
    }

    /// `AppKit.NSControl.currentEditor()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "currentEditor()"))]
    pub fn current_editor(&self) -> Option<NsText> {
        match self.absent {}
    }

    /// `AppKit.NSControl.abortEditing()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "abortEditing()"))]
    pub fn abort_editing(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSControl.validateEditing()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "validateEditing()"))]
    pub fn validate_editing(&self) {
        match self.absent {}
    }

    /// `AppKit.NSControl.edit(withFrame:editor:delegate:event:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "edit(withFrame:editor:delegate:event:)")
    )]
    pub fn edit(
        &self,
        rect: CgRect,
        text_obj: &NsText,
        delegate: Option<&NsObject>,
        event: &NsEvent,
    ) {
        let _ = (rect, text_obj, delegate, event);
        match self.absent {}
    }

    /// `AppKit.NSControl.select(withFrame:editor:delegate:start:length:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "select(withFrame:editor:delegate:start:length:)")
    )]
    pub fn select(
        &self,
        rect: CgRect,
        text_obj: &NsText,
        delegate: Option<&NsObject>,
        sel_start: isize,
        sel_length: isize,
    ) {
        let _ = (rect, text_obj, delegate, sel_start, sel_length);
        match self.absent {}
    }
}

impl NsControl {
    /// `AppKit.NSControl.endEditing(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endEditing(_:)"))]
    pub fn end_editing(&self, text_obj: &NsText) {
        let _ = text_obj;
        match self.absent {}
    }

    /// `AppKit.NSControl.cell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cell"))]
    pub fn cell(&self) -> Option<NsCell> {
        match self.absent {}
    }

    /// Sets `AppKit.NSControl.cell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cell", set))]
    pub fn set_cell(&self, value: Option<&NsCell>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSControl.selectedCell()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectedCell()"))]
    pub fn selected_cell(&self) -> Option<NsCell> {
        match self.absent {}
    }

    /// `AppKit.NSControl.selectedTag()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectedTag()"))]
    pub fn selected_tag(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSControl.updateCell(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateCell(_:)"))]
    pub fn update_cell(&self, cell: &NsCell) {
        let _ = cell;
        match self.absent {}
    }

    /// `AppKit.NSControl.updateCellInside(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateCellInside(_:)"))]
    pub fn update_cell_inside(&self, cell: &NsCell) {
        let _ = cell;
        match self.absent {}
    }

    /// `AppKit.NSControl.drawCellInside(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawCellInside(_:)"))]
    pub fn draw_cell_inside(&self, cell: &NsCell) {
        let _ = cell;
        match self.absent {}
    }

    /// `AppKit.NSControl.drawCell(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawCell(_:)"))]
    pub fn draw_cell(&self, cell: &NsCell) {
        let _ = cell;
        match self.absent {}
    }

    /// `AppKit.NSControl.selectCell(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectCell(_:)"))]
    pub fn select_cell(&self, cell: &NsCell) {
        let _ = cell;
        match self.absent {}
    }
}

impl NsControl {
    /// `AppKit.NSControl.textDidBeginEditingNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textDidBeginEditingNotification")
    )]
    pub fn text_did_begin_editing_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSControl.textDidEndEditingNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textDidEndEditingNotification")
    )]
    pub fn text_did_end_editing_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSControl.textDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textDidChangeNotification")
    )]
    pub fn text_did_change_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSControl.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsControl {
        main.never()
    }
}

/// `AppKit.NSControl.ControlSize`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSControl.ControlSize"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsControlControlSize(pub usize);

impl NsControlControlSize {
    /// `AppKit.NSControl.ControlSize.regular`.
    pub const REGULAR: NsControlControlSize = NsControlControlSize(0);

    /// `AppKit.NSControl.ControlSize.small`.
    pub const SMALL: NsControlControlSize = NsControlControlSize(1);

    /// `AppKit.NSControl.ControlSize.mini`.
    pub const MINI: NsControlControlSize = NsControlControlSize(2);

    /// `AppKit.NSControl.ControlSize.large`.
    pub const LARGE: NsControlControlSize = NsControlControlSize(3);

    /// `AppKit.NSControl.ControlSize.extraLarge`.
    pub const EXTRA_LARGE: NsControlControlSize = NsControlControlSize(4);
}

/// `AppKit.NSControl.ImagePosition`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSControl.ImagePosition"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsControlImagePosition(pub usize);
