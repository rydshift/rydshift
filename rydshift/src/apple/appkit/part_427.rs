// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextView {
    /// `AppKit.NSTextView.loosenKerning(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "loosenKerning(_:)"))]
    pub fn loosen_kerning(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.useStandardKerning(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "useStandardKerning(_:)"))]
    pub fn use_standard_kerning(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.turnOffLigatures(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "turnOffLigatures(_:)"))]
    pub fn turn_off_ligatures(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.useStandardLigatures(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "useStandardLigatures(_:)"))]
    pub fn use_standard_ligatures(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.useAllLigatures(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "useAllLigatures(_:)"))]
    pub fn use_all_ligatures(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.raiseBaseline(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "raiseBaseline(_:)"))]
    pub fn raise_baseline(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.lowerBaseline(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "lowerBaseline(_:)"))]
    pub fn lower_baseline(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.outline(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "outline(_:)"))]
    pub fn outline(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.performFindPanelAction(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "performFindPanelAction(_:)"))]
    pub fn perform_find_panel_action(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.alignJustified(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "alignJustified(_:)"))]
    pub fn align_justified(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }
}

impl NsTextView {
    /// `AppKit.NSTextView.changeColor(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "changeColor(_:)"))]
    pub fn change_color(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.changeAttributes(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "changeAttributes(_:)"))]
    pub fn change_attributes(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.changeDocumentBackgroundColor(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "changeDocumentBackgroundColor(_:)")
    )]
    pub fn change_document_background_color(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.orderFrontSpacingPanel(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "orderFrontSpacingPanel(_:)"))]
    pub fn order_front_spacing_panel(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.orderFrontLinkPanel(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "orderFrontLinkPanel(_:)"))]
    pub fn order_front_link_panel(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.orderFrontListPanel(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "orderFrontListPanel(_:)"))]
    pub fn order_front_list_panel(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.orderFrontTablePanel(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "orderFrontTablePanel(_:)"))]
    pub fn order_front_table_panel(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.rulerView(_:didMove:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rulerView(_:didMove:)"))]
    pub fn ruler_view_did_move(&self, ruler: &NsRulerView, marker: &NsRulerMarker) {
        let _ = (ruler, marker);
        match self.absent {}
    }

    /// `AppKit.NSTextView.rulerView(_:didRemove:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rulerView(_:didRemove:)"))]
    pub fn ruler_view_did_remove(&self, ruler: &NsRulerView, marker: &NsRulerMarker) {
        let _ = (ruler, marker);
        match self.absent {}
    }

    /// `AppKit.NSTextView.rulerView(_:didAdd:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rulerView(_:didAdd:)"))]
    pub fn ruler_view_did_add(&self, ruler: &NsRulerView, marker: &NsRulerMarker) {
        let _ = (ruler, marker);
        match self.absent {}
    }
}
