// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextView {
    /// `AppKit.NSTextView.selectedRanges`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedRanges"))]
    pub fn selected_ranges(&self) -> Vec<NsValue> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.selectedRanges`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedRanges", set))]
    pub fn set_selected_ranges(&self, value: &[&NsValue]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.setSelectedRanges(_:affinity:stillSelecting:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setSelectedRanges(_:affinity:stillSelecting:)")
    )]
    pub fn set_selected_ranges_affinity_still_selecting(
        &self,
        ranges: &[&NsValue],
        affinity: NsSelectionAffinity,
        still_selecting_flag: bool,
    ) {
        let _ = (ranges, affinity, still_selecting_flag);
        match self.absent {}
    }

    /// `AppKit.NSTextView.setSelectedRange(_:affinity:stillSelecting:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setSelectedRange(_:affinity:stillSelecting:)")
    )]
    pub fn set_selected_range_affinity_still_selecting(
        &self,
        char_range: NsRange,
        affinity: NsSelectionAffinity,
        still_selecting_flag: bool,
    ) {
        let _ = (char_range, affinity, still_selecting_flag);
        match self.absent {}
    }

    /// `AppKit.NSTextView.selectionAffinity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionAffinity"))]
    pub fn selection_affinity(&self) -> NsSelectionAffinity {
        match self.absent {}
    }

    /// `AppKit.NSTextView.selectionGranularity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionGranularity"))]
    pub fn selection_granularity(&self) -> NsSelectionGranularity {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.selectionGranularity`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectionGranularity", set))]
    pub fn set_selection_granularity(&self, value: NsSelectionGranularity) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.insertionPointColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "insertionPointColor"))]
    pub fn insertion_point_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.insertionPointColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "insertionPointColor", set))]
    pub fn set_insertion_point_color(&self, value: Option<&NsColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.updateInsertionPointStateAndRestartTimer(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "updateInsertionPointStateAndRestartTimer(_:)")
    )]
    pub fn update_insertion_point_state_and_restart_timer(&self, restart_flag: bool) {
        let _ = restart_flag;
        match self.absent {}
    }
}

impl NsTextView {
    /// `AppKit.NSTextView.displaysLinkToolTips`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displaysLinkToolTips"))]
    pub fn displays_link_tool_tips(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.displaysLinkToolTips`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displaysLinkToolTips", set))]
    pub fn set_displays_link_tool_tips(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.acceptsGlyphInfo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "acceptsGlyphInfo"))]
    pub fn accepts_glyph_info(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.acceptsGlyphInfo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "acceptsGlyphInfo", set))]
    pub fn set_accepts_glyph_info(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.usesRuler`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesRuler"))]
    pub fn uses_ruler(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.usesRuler`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesRuler", set))]
    pub fn set_uses_ruler(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.usesInspectorBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesInspectorBar"))]
    pub fn uses_inspector_bar(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.usesInspectorBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesInspectorBar", set))]
    pub fn set_uses_inspector_bar(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.isContinuousSpellCheckingEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isContinuousSpellCheckingEnabled")
    )]
    pub fn is_continuous_spell_checking_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.isContinuousSpellCheckingEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isContinuousSpellCheckingEnabled", set)
    )]
    pub fn set_is_continuous_spell_checking_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
