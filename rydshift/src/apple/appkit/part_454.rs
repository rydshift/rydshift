// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextField {
    /// `AppKit.NSTextField.selectText(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectText(_:)"))]
    pub fn select_text(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextField.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsTextFieldDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextField.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsTextFieldDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextField.textShouldBeginEditing(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textShouldBeginEditing(_:)"))]
    pub fn text_should_begin_editing(&self, text_object: &NsText) -> bool {
        let _ = text_object;
        match self.absent {}
    }

    /// `AppKit.NSTextField.textShouldEndEditing(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textShouldEndEditing(_:)"))]
    pub fn text_should_end_editing(&self, text_object: &NsText) -> bool {
        let _ = text_object;
        match self.absent {}
    }

    /// `AppKit.NSTextField.textDidBeginEditing(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textDidBeginEditing(_:)"))]
    pub fn text_did_begin_editing(&self, notification: &Notification) {
        let _ = notification;
        match self.absent {}
    }

    /// `AppKit.NSTextField.textDidEndEditing(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textDidEndEditing(_:)"))]
    pub fn text_did_end_editing(&self, notification: &Notification) {
        let _ = notification;
        match self.absent {}
    }

    /// `AppKit.NSTextField.textDidChange(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textDidChange(_:)"))]
    pub fn text_did_change(&self, notification: &Notification) {
        let _ = notification;
        match self.absent {}
    }

    /// `AppKit.NSTextField.acceptsFirstResponder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "acceptsFirstResponder"))]
    pub fn accepts_first_responder(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSTextField.bezelStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bezelStyle"))]
    pub fn bezel_style(&self) -> NsTextFieldBezelStyle {
        match self.absent {}
    }
}

impl NsTextField {
    /// Sets `AppKit.NSTextField.bezelStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bezelStyle", set))]
    pub fn set_bezel_style(&self, value: NsTextFieldBezelStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextField.preferredMaxLayoutWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredMaxLayoutWidth"))]
    pub fn preferred_max_layout_width(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextField.preferredMaxLayoutWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredMaxLayoutWidth", set)
    )]
    pub fn set_preferred_max_layout_width(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextField.maximumNumberOfLines`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumNumberOfLines"))]
    pub fn maximum_number_of_lines(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextField.maximumNumberOfLines`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumNumberOfLines", set))]
    pub fn set_maximum_number_of_lines(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextField.allowsDefaultTighteningForTruncation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsDefaultTighteningForTruncation")
    )]
    pub fn allows_default_tightening_for_truncation(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextField.allowsDefaultTighteningForTruncation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsDefaultTighteningForTruncation", set)
    )]
    pub fn set_allows_default_tightening_for_truncation(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextField.lineBreakStrategy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakStrategy"))]
    pub fn line_break_strategy(&self) -> NsParagraphStyleLineBreakStrategy {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextField.lineBreakStrategy`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakStrategy", set))]
    pub fn set_line_break_strategy(&self, value: NsParagraphStyleLineBreakStrategy) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextField.allowsWritingTools`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsWritingTools", available = "macOS 15.2")
    )]
    pub fn allows_writing_tools(&self, since: SinceMacos15_2) -> bool {
        let _ = since;
        match self.absent {}
    }
}
