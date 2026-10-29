// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextView {
    /// `AppKit.NSTextView.rulerView(_:shouldMove:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rulerView(_:shouldMove:)"))]
    pub fn ruler_view_should_move(&self, ruler: &NsRulerView, marker: &NsRulerMarker) -> bool {
        let _ = (ruler, marker);
        match self.absent {}
    }

    /// `AppKit.NSTextView.rulerView(_:shouldAdd:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rulerView(_:shouldAdd:)"))]
    pub fn ruler_view_should_add(&self, ruler: &NsRulerView, marker: &NsRulerMarker) -> bool {
        let _ = (ruler, marker);
        match self.absent {}
    }

    /// `AppKit.NSTextView.rulerView(_:willMove:toLocation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "rulerView(_:willMove:toLocation:)")
    )]
    pub fn ruler_view_will_move_to_location(
        &self,
        ruler: &NsRulerView,
        marker: &NsRulerMarker,
        location: f64,
    ) -> f64 {
        let _ = (ruler, marker, location);
        match self.absent {}
    }

    /// `AppKit.NSTextView.rulerView(_:shouldRemove:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rulerView(_:shouldRemove:)"))]
    pub fn ruler_view_should_remove(&self, ruler: &NsRulerView, marker: &NsRulerMarker) -> bool {
        let _ = (ruler, marker);
        match self.absent {}
    }

    /// `AppKit.NSTextView.rulerView(_:willAdd:atLocation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "rulerView(_:willAdd:atLocation:)")
    )]
    pub fn ruler_view_will_add_at_location(
        &self,
        ruler: &NsRulerView,
        marker: &NsRulerMarker,
        location: f64,
    ) -> f64 {
        let _ = (ruler, marker, location);
        match self.absent {}
    }

    /// `AppKit.NSTextView.rulerView(_:handleMouseDownWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "rulerView(_:handleMouseDownWith:)")
    )]
    pub fn ruler_view_handle_mouse_down_with(&self, ruler: &NsRulerView, event: &NsEvent) {
        let _ = (ruler, event);
        match self.absent {}
    }

    /// `AppKit.NSTextView.setNeedsDisplay(_:avoidAdditionalLayout:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setNeedsDisplay(_:avoidAdditionalLayout:)")
    )]
    pub fn set_needs_display(&self, rect: CgRect, flag: bool) {
        let _ = (rect, flag);
        match self.absent {}
    }

    /// `AppKit.NSTextView.shouldDrawInsertionPoint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shouldDrawInsertionPoint"))]
    pub fn should_draw_insertion_point(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSTextView.drawInsertionPoint(in:color:turnedOn:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "drawInsertionPoint(in:color:turnedOn:)")
    )]
    pub fn draw_insertion_point(&self, rect: CgRect, color: &NsColor, flag: bool) {
        let _ = (rect, color, flag);
        match self.absent {}
    }

    /// `AppKit.NSTextView.drawBackground(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawBackground(in:)"))]
    pub fn draw_background(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }
}

impl NsTextView {
    /// `AppKit.NSTextView.updateRuler()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateRuler()"))]
    pub fn update_ruler(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextView.updateFontPanel()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateFontPanel()"))]
    pub fn update_font_panel(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextView.updateDragTypeRegistration()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "updateDragTypeRegistration()")
    )]
    pub fn update_drag_type_registration(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextView.selectionRange(forProposedRange:granularity:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "selectionRange(forProposedRange:granularity:)")
    )]
    pub fn selection_range(
        &self,
        proposed_char_range: NsRange,
        granularity: NsSelectionGranularity,
    ) -> NsRange {
        let _ = (proposed_char_range, granularity);
        match self.absent {}
    }

    /// `AppKit.NSTextView.clicked(onLink:at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "clicked(onLink:at:)"))]
    pub fn clicked(&self, link: &NsObject, char_index: isize) {
        let _ = (link, char_index);
        match self.absent {}
    }

    /// `AppKit.NSTextView.startSpeaking(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "startSpeaking(_:)"))]
    pub fn start_speaking(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.stopSpeaking(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stopSpeaking(_:)"))]
    pub fn stop_speaking(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.setLayoutOrientation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setLayoutOrientation(_:)"))]
    pub fn set_layout_orientation(&self, orientation: NsLayoutManagerTextLayoutOrientation) {
        let _ = orientation;
        match self.absent {}
    }

    /// `AppKit.NSTextView.changeLayoutOrientation(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "changeLayoutOrientation(_:)"))]
    pub fn change_layout_orientation(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.characterIndexForInsertion(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "characterIndexForInsertion(at:)")
    )]
    pub fn character_index_for_insertion(&self, point: CgPoint) -> isize {
        let _ = point;
        match self.absent {}
    }
}
