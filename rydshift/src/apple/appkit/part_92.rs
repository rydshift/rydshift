// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsCell {
    /// Sets `AppKit.NSCell.isContinuous`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isContinuous", set))]
    pub fn set_is_continuous(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.isEditable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditable"))]
    pub fn is_editable(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.isEditable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditable", set))]
    pub fn set_is_editable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.isSelectable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelectable"))]
    pub fn is_selectable(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.isSelectable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSelectable", set))]
    pub fn set_is_selectable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.isBordered`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isBordered"))]
    pub fn is_bordered(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.isBordered`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isBordered", set))]
    pub fn set_is_bordered(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.isBezeled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isBezeled"))]
    pub fn is_bezeled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.isBezeled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isBezeled", set))]
    pub fn set_is_bezeled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.isScrollable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isScrollable"))]
    pub fn is_scrollable(&self) -> bool {
        match self.absent {}
    }
}

impl NsCell {
    /// Sets `AppKit.NSCell.isScrollable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isScrollable", set))]
    pub fn set_is_scrollable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.isHighlighted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHighlighted"))]
    pub fn is_highlighted(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.isHighlighted`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHighlighted", set))]
    pub fn set_is_highlighted(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment"))]
    pub fn alignment(&self) -> NsTextAlignment {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment", set))]
    pub fn set_alignment(&self, value: NsTextAlignment) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.wraps`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wraps"))]
    pub fn wraps(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.wraps`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wraps", set))]
    pub fn set_wraps(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font"))]
    pub fn font(&self) -> Option<NsFont> {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font", set))]
    pub fn set_font(&self, value: Option<&NsFont>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.keyEquivalent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "keyEquivalent"))]
    pub fn key_equivalent(&self) -> String {
        match self.absent {}
    }
}

impl NsCell {
    /// `AppKit.NSCell.formatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "formatter"))]
    pub fn formatter(&self) -> Option<Formatter> {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.formatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "formatter", set))]
    pub fn set_formatter(&self, value: Option<&Formatter>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.hasValidObjectValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasValidObjectValue"))]
    pub fn has_valid_object_value(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSCell.stringValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "stringValue"))]
    pub fn string_value(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.stringValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "stringValue", set))]
    pub fn set_string_value(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.compare(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "compare(_:)"))]
    pub fn compare(&self, other_cell: &NsObject) -> ComparisonResult {
        let _ = other_cell;
        match self.absent {}
    }

    /// `AppKit.NSCell.intValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "intValue"))]
    pub fn int_value(&self) -> i32 {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.intValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "intValue", set))]
    pub fn set_int_value(&self, value: i32) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSCell.floatValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "floatValue"))]
    pub fn float_value(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `AppKit.NSCell.floatValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "floatValue", set))]
    pub fn set_float_value(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }
}
