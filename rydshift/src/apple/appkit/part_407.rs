// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextField {
    /// `AppKit.NSTextField.placeholderString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "placeholderString"))]
    pub fn placeholder_string(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextField.placeholderString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "placeholderString", set))]
    pub fn set_placeholder_string(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextField.placeholderAttributedString`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "placeholderAttributedString")
    )]
    pub fn placeholder_attributed_string(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextField.placeholderAttributedString`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "placeholderAttributedString", set)
    )]
    pub fn set_placeholder_attributed_string(&self, value: Option<&NsAttributedString>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextField.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextField.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&self, value: Option<&NsColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextField.drawsBackground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "drawsBackground"))]
    pub fn draws_background(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextField.drawsBackground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "drawsBackground", set))]
    pub fn set_draws_background(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextField.textColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textColor"))]
    pub fn text_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextField.textColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textColor", set))]
    pub fn set_text_color(&self, value: Option<&NsColor>) {
        let _ = value;
        match self.absent {}
    }
}

impl NsTextField {
    /// `AppKit.NSTextField.isBordered`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isBordered"))]
    pub fn is_bordered(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextField.isBordered`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isBordered", set))]
    pub fn set_is_bordered(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextField.isBezeled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isBezeled"))]
    pub fn is_bezeled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextField.isBezeled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isBezeled", set))]
    pub fn set_is_bezeled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextField.isEditable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditable"))]
    pub fn is_editable(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextField.isEditable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditable", set))]
    pub fn set_is_editable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextField.isSelectable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelectable"))]
    pub fn is_selectable(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextField.isSelectable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelectable", set))]
    pub fn set_is_selectable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextField.selectText(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectText(_:)"))]
    pub fn select_text(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSTextField.textShouldBeginEditing(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textShouldBeginEditing(_:)"))]
    pub fn text_should_begin_editing(&self, text_object: &NsText) -> bool {
        let _ = text_object;
        match self.absent {}
    }
}

impl NsTextField {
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
}
