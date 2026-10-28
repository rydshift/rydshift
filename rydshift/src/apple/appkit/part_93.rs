// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCell {
    /// `AppKit.NSCell.stopTracking(last:current:in:mouseIsUp:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "stopTracking(last:current:in:mouseIsUp:)")
    )]
    pub fn stop_tracking(
        &self,
        last_point: CgPoint,
        stop_point: CgPoint,
        control_view: &NsView,
        flag: bool,
    ) {
        let _ = (last_point, stop_point, control_view, flag);
        match self.absent {}
    }

    /// `AppKit.NSCell.trackMouse(with:in:of:untilMouseUp:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "trackMouse(with:in:of:untilMouseUp:)")
    )]
    pub fn track_mouse(
        &self,
        event: &NsEvent,
        cell_frame: CgRect,
        control_view: &NsView,
        flag: bool,
    ) -> bool {
        let _ = (event, cell_frame, control_view, flag);
        match self.absent {}
    }

    /// `AppKit.NSCell.edit(withFrame:in:editor:delegate:event:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "edit(withFrame:in:editor:delegate:event:)")
    )]
    pub fn edit(
        &self,
        rect: CgRect,
        control_view: &NsView,
        text_obj: &NsText,
        delegate: Option<&NsObject>,
        event: Option<&NsEvent>,
    ) {
        let _ = (rect, control_view, text_obj, delegate, event);
        match self.absent {}
    }

    /// `AppKit.NSCell.select(withFrame:in:editor:delegate:start:length:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "select(withFrame:in:editor:delegate:start:length:)")
    )]
    pub fn select(
        &self,
        rect: CgRect,
        control_view: &NsView,
        text_obj: &NsText,
        delegate: Option<&NsObject>,
        sel_start: isize,
        sel_length: isize,
    ) {
        let _ = (
            rect,
            control_view,
            text_obj,
            delegate,
            sel_start,
            sel_length,
        );
        match self.absent {}
    }

    /// `AppKit.NSCell.endEditing(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endEditing(_:)"))]
    pub fn end_editing(&self, text_obj: &NsText) {
        let _ = text_obj;
        match self.absent {}
    }

    /// `AppKit.NSCell.resetCursorRect(_:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resetCursorRect(_:in:)"))]
    pub fn reset_cursor_rect(&self, cell_frame: CgRect, control_view: &NsView) {
        let _ = (cell_frame, control_view);
        match self.absent {}
    }

    /// `AppKit.NSCell.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menu"))]
    pub fn menu(&self) -> Option<NsMenu> {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menu", set))]
    pub fn set_menu(&self, value: Option<&NsMenu>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.menu(for:in:of:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "menu(for:in:of:)"))]
    pub fn menu_for_in_of(
        &self,
        event: &NsEvent,
        cell_frame: CgRect,
        view: &NsView,
    ) -> Option<NsMenu> {
        let _ = (event, cell_frame, view);
        match self.absent {}
    }

    /// `AppKit.NSCell.defaultMenu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "defaultMenu"))]
    pub fn default_menu(main: MainThread) -> Option<NsMenu> {
        main.never()
    }
}

impl NsCell {
    /// `AppKit.NSCell.sendsActionOnEndEditing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sendsActionOnEndEditing"))]
    pub fn sends_action_on_end_editing(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.sendsActionOnEndEditing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "sendsActionOnEndEditing", set)
    )]
    pub fn set_sends_action_on_end_editing(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.baseWritingDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "baseWritingDirection"))]
    pub fn base_writing_direction(&self) -> NsWritingDirection {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.baseWritingDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "baseWritingDirection", set))]
    pub fn set_base_writing_direction(&self, value: NsWritingDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.lineBreakMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakMode"))]
    pub fn line_break_mode(&self) -> NsLineBreakMode {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.lineBreakMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakMode", set))]
    pub fn set_line_break_mode(&self, value: NsLineBreakMode) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.allowsUndo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsUndo"))]
    pub fn allows_undo(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.allowsUndo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsUndo", set))]
    pub fn set_allows_undo(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.truncatesLastVisibleLine`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "truncatesLastVisibleLine"))]
    pub fn truncates_last_visible_line(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.truncatesLastVisibleLine`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "truncatesLastVisibleLine", set)
    )]
    pub fn set_truncates_last_visible_line(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
