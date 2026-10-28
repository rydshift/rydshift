// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextView {
    /// `AppKit.NSTextView.writingToolsBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "writingToolsBehavior"))]
    pub fn writing_tools_behavior(&self) -> NsWritingToolsBehavior {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.writingToolsBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "writingToolsBehavior", set))]
    pub fn set_writing_tools_behavior(&self, value: NsWritingToolsBehavior) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.allowedWritingToolsResultOptions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowedWritingToolsResultOptions")
    )]
    pub fn allowed_writing_tools_result_options(&self) -> NsWritingToolsResultOptions {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.allowedWritingToolsResultOptions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowedWritingToolsResultOptions", set)
    )]
    pub fn set_allowed_writing_tools_result_options(&self, value: &NsWritingToolsResultOptions) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.smartInsertDeleteEnabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "smartInsertDeleteEnabled"))]
    pub fn smart_insert_delete_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.smartInsertDeleteEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "smartInsertDeleteEnabled", set)
    )]
    pub fn set_smart_insert_delete_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.smartDeleteRange(forProposedRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "smartDeleteRange(forProposedRange:)")
    )]
    pub fn smart_delete_range(&self, proposed_char_range: NsRange) -> NsRange {
        let _ = proposed_char_range;
        match self.absent {}
    }

    /// `AppKit.NSTextView.toggleSmartInsertDelete(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "toggleSmartInsertDelete(_:)"))]
    pub fn toggle_smart_insert_delete(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.smartInsert(beforeStringFor:replacing:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "smartInsert(beforeStringFor:replacing:)")
    )]
    pub fn smart_insert_before_string_for_replacing(
        &self,
        paste_string: &str,
        char_range_to_replace: NsRange,
    ) -> Option<String> {
        let _ = (paste_string, char_range_to_replace);
        match self.absent {}
    }

    /// `AppKit.NSTextView.smartInsert(afterStringFor:replacing:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "smartInsert(afterStringFor:replacing:)")
    )]
    pub fn smart_insert_after_string_for_replacing(
        &self,
        paste_string: &str,
        char_range_to_replace: NsRange,
    ) -> Option<String> {
        let _ = (paste_string, char_range_to_replace);
        match self.absent {}
    }
}

impl NsTextView {
    /// `AppKit.NSTextView.isAutomaticQuoteSubstitutionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isAutomaticQuoteSubstitutionEnabled")
    )]
    pub fn is_automatic_quote_substitution_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.isAutomaticQuoteSubstitutionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isAutomaticQuoteSubstitutionEnabled", set)
    )]
    pub fn set_is_automatic_quote_substitution_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.toggleAutomaticQuoteSubstitution(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "toggleAutomaticQuoteSubstitution(_:)")
    )]
    pub fn toggle_automatic_quote_substitution(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.isAutomaticLinkDetectionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isAutomaticLinkDetectionEnabled")
    )]
    pub fn is_automatic_link_detection_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.isAutomaticLinkDetectionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isAutomaticLinkDetectionEnabled", set)
    )]
    pub fn set_is_automatic_link_detection_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.toggleAutomaticLinkDetection(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "toggleAutomaticLinkDetection(_:)")
    )]
    pub fn toggle_automatic_link_detection(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.isAutomaticDataDetectionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isAutomaticDataDetectionEnabled")
    )]
    pub fn is_automatic_data_detection_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.isAutomaticDataDetectionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isAutomaticDataDetectionEnabled", set)
    )]
    pub fn set_is_automatic_data_detection_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.toggleAutomaticDataDetection(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "toggleAutomaticDataDetection(_:)")
    )]
    pub fn toggle_automatic_data_detection(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextView.isAutomaticDashSubstitutionEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isAutomaticDashSubstitutionEnabled")
    )]
    pub fn is_automatic_dash_substitution_enabled(&self) -> bool {
        match self.absent {}
    }
}
