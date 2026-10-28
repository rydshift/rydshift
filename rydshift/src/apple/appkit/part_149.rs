// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsControl {
    /// Sets `AppKit.NSControl.stringValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "stringValue", set))]
    pub fn set_string_value(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSControl.attributedStringValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedStringValue"))]
    pub fn attributed_string_value(&self) -> NsAttributedString {
        match self.absent {}
    }

    /// Sets `AppKit.NSControl.attributedStringValue`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "attributedStringValue", set)
    )]
    pub fn set_attributed_string_value(&self, value: &NsAttributedString) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSControl.intValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "intValue"))]
    pub fn int_value(&self) -> i32 {
        match self.absent {}
    }

    /// Sets `AppKit.NSControl.intValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "intValue", set))]
    pub fn set_int_value(&self, value: i32) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSControl.integerValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "integerValue"))]
    pub fn integer_value(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSControl.integerValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "integerValue", set))]
    pub fn set_integer_value(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSControl.floatValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "floatValue"))]
    pub fn float_value(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `AppKit.NSControl.floatValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "floatValue", set))]
    pub fn set_float_value(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSControl.doubleValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "doubleValue"))]
    pub fn double_value(&self) -> f64 {
        match self.absent {}
    }
}

impl NsControl {
    /// Sets `AppKit.NSControl.doubleValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "doubleValue", set))]
    pub fn set_double_value(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSControl.sizeThatFits(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sizeThatFits(_:)"))]
    pub fn size_that_fits(&self, size: CgSize) -> CgSize {
        let _ = size;
        match self.absent {}
    }

    /// `AppKit.NSControl.sizeToFit()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sizeToFit()"))]
    pub fn size_to_fit(&self) {
        match self.absent {}
    }

    /// `AppKit.NSControl.sendAction(on:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sendAction(on:)"))]
    pub fn send_action(&self, mask: NsEventEventTypeMask) -> isize {
        let _ = mask;
        match self.absent {}
    }

    /// `AppKit.NSControl.takeIntValueFrom(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "takeIntValueFrom(_:)"))]
    pub fn take_int_value_from(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSControl.takeFloatValueFrom(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "takeFloatValueFrom(_:)"))]
    pub fn take_float_value_from(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSControl.takeDoubleValueFrom(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "takeDoubleValueFrom(_:)"))]
    pub fn take_double_value_from(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSControl.takeStringValueFrom(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "takeStringValueFrom(_:)"))]
    pub fn take_string_value_from(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSControl.takeObjectValueFrom(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "takeObjectValueFrom(_:)"))]
    pub fn take_object_value_from(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSControl.takeIntegerValueFrom(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "takeIntegerValueFrom(_:)"))]
    pub fn take_integer_value_from(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }
}

impl NsControl {
    /// `AppKit.NSControl.performClick(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "performClick(_:)"))]
    pub fn perform_click(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSControl.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font"))]
    pub fn font(&self) -> Option<NsFont> {
        match self.absent {}
    }

    /// Sets `AppKit.NSControl.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font", set))]
    pub fn set_font(&self, value: Option<&NsFont>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSControl.usesSingleLineMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesSingleLineMode"))]
    pub fn uses_single_line_mode(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSControl.usesSingleLineMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesSingleLineMode", set))]
    pub fn set_uses_single_line_mode(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSControl.lineBreakMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakMode"))]
    pub fn line_break_mode(&self) -> NsLineBreakMode {
        match self.absent {}
    }

    /// Sets `AppKit.NSControl.lineBreakMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lineBreakMode", set))]
    pub fn set_line_break_mode(&self, value: NsLineBreakMode) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSControl.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment"))]
    pub fn alignment(&self) -> NsTextAlignment {
        match self.absent {}
    }

    /// Sets `AppKit.NSControl.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment", set))]
    pub fn set_alignment(&self, value: NsTextAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSControl.baseWritingDirection`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "baseWritingDirection"))]
    pub fn base_writing_direction(&self) -> NsWritingDirection {
        match self.absent {}
    }
}
