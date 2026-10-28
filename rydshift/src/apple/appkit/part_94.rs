// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCell {
    /// `AppKit.NSCell.userInterfaceLayoutDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "userInterfaceLayoutDirection")
    )]
    pub fn user_interface_layout_direction(&self) -> NsUserInterfaceLayoutDirection {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.userInterfaceLayoutDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "userInterfaceLayoutDirection", set)
    )]
    pub fn set_user_interface_layout_direction(&self, value: NsUserInterfaceLayoutDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.fieldEditor(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "fieldEditor(for:)"))]
    pub fn field_editor(&self, control_view: &NsView) -> Option<NsTextView> {
        let _ = control_view;
        match self.absent {}
    }

    /// `AppKit.NSCell.usesSingleLineMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesSingleLineMode"))]
    pub fn uses_single_line_mode(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.usesSingleLineMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesSingleLineMode", set))]
    pub fn set_uses_single_line_mode(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.draggingImageComponents(withFrame:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "draggingImageComponents(withFrame:in:)")
    )]
    pub fn dragging_image_components(
        &self,
        frame: CgRect,
        view: &NsView,
    ) -> Vec<NsDraggingImageComponent> {
        let _ = (frame, view);
        match self.absent {}
    }

    /// `AppKit.NSCell.refusesFirstResponder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "refusesFirstResponder"))]
    pub fn refuses_first_responder(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.refusesFirstResponder`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "refusesFirstResponder", set)
    )]
    pub fn set_refuses_first_responder(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.acceptsFirstResponder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "acceptsFirstResponder"))]
    pub fn accepts_first_responder(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCell.showsFirstResponder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsFirstResponder"))]
    pub fn shows_first_responder(&self) -> bool {
        match self.absent {}
    }
}

impl NsCell {
    /// Sets `AppKit.NSCell.showsFirstResponder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsFirstResponder", set))]
    pub fn set_shows_first_responder(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.performClick(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "performClick(_:)"))]
    pub fn perform_click(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSCell.focusRingType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "focusRingType"))]
    pub fn focus_ring_type(&self) -> NsFocusRingType {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.focusRingType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "focusRingType", set))]
    pub fn set_focus_ring_type(&self, value: NsFocusRingType) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.defaultFocusRingType`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "defaultFocusRingType")
    )]
    pub fn default_focus_ring_type(main: MainThread) -> NsFocusRingType {
        main.never()
    }

    /// `AppKit.NSCell.drawFocusRingMask(withFrame:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "drawFocusRingMask(withFrame:in:)")
    )]
    pub fn draw_focus_ring_mask(&self, cell_frame: CgRect, control_view: &NsView) {
        let _ = (cell_frame, control_view);
        match self.absent {}
    }

    /// `AppKit.NSCell.focusRingMaskBounds(forFrame:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "focusRingMaskBounds(forFrame:in:)")
    )]
    pub fn focus_ring_mask_bounds(&self, cell_frame: CgRect, control_view: &NsView) -> CgRect {
        let _ = (cell_frame, control_view);
        match self.absent {}
    }

    /// `AppKit.NSCell.wantsNotificationForMarkedText`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "wantsNotificationForMarkedText")
    )]
    pub fn wants_notification_for_marked_text(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCell.attributedStringValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedStringValue"))]
    pub fn attributed_string_value(&self) -> NsAttributedString {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.attributedStringValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "attributedStringValue", set)
    )]
    pub fn set_attributed_string_value(&self, value: &NsAttributedString) {
        let _ = value;
        match self.absent {}
    }
}

impl NsCell {
    /// `AppKit.NSCell.allowsEditingTextAttributes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsEditingTextAttributes")
    )]
    pub fn allows_editing_text_attributes(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.allowsEditingTextAttributes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsEditingTextAttributes", set)
    )]
    pub fn set_allows_editing_text_attributes(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.importsGraphics`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "importsGraphics"))]
    pub fn imports_graphics(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.importsGraphics`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "importsGraphics", set))]
    pub fn set_imports_graphics(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.allowsMixedState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsMixedState"))]
    pub fn allows_mixed_state(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.allowsMixedState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsMixedState", set))]
    pub fn set_allows_mixed_state(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.nextState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nextState"))]
    pub fn next_state(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSCell.setNextState()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setNextState()"))]
    pub fn set_next_state(&self) {
        match self.absent {}
    }

    /// `AppKit.NSCell.hitTest(for:in:of:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "hitTest(for:in:of:)"))]
    pub fn hit_test(
        &self,
        event: &NsEvent,
        cell_frame: CgRect,
        control_view: &NsView,
    ) -> NsCellHitResult {
        let _ = (event, cell_frame, control_view);
        match self.absent {}
    }

    /// `AppKit.NSCell.expansionFrame(withFrame:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "expansionFrame(withFrame:in:)")
    )]
    pub fn expansion_frame(&self, cell_frame: CgRect, view: &NsView) -> CgRect {
        let _ = (cell_frame, view);
        match self.absent {}
    }
}
