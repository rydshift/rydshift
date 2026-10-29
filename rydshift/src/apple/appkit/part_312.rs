// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPopover {
    /// `AppKit.NSPopover.isAccessibilityHidden()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityHidden()"))]
    pub fn is_accessibility_hidden(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSPopover.setAccessibilityHidden(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityHidden(_:)"))]
    pub fn set_accessibility_hidden(&self, accessibility_hidden: bool) {
        let _ = accessibility_hidden;
        match self.absent {}
    }

    /// `AppKit.NSPopover.isAccessibilityFrontmost()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isAccessibilityFrontmost()"))]
    pub fn is_accessibility_frontmost(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSPopover.setAccessibilityFrontmost(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityFrontmost(_:)")
    )]
    pub fn set_accessibility_frontmost(&self, accessibility_frontmost: bool) {
        let _ = accessibility_frontmost;
        match self.absent {}
    }

    /// `AppKit.NSPopover.setAccessibilityFocusedWindow(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityFocusedWindow(_:)")
    )]
    pub fn set_accessibility_focused_window(
        &self,
        accessibility_focused_window: Option<&NsObject>,
    ) {
        let _ = accessibility_focused_window;
        match self.absent {}
    }

    /// `AppKit.NSPopover.setAccessibilityWindows(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityWindows(_:)"))]
    pub fn set_accessibility_windows(&self, accessibility_windows: Option<&[&NsObject]>) {
        let _ = accessibility_windows;
        match self.absent {}
    }

    /// `AppKit.NSPopover.setAccessibilityExtrasMenuBar(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityExtrasMenuBar(_:)")
    )]
    pub fn set_accessibility_extras_menu_bar(
        &self,
        accessibility_extras_menu_bar: Option<&NsObject>,
    ) {
        let _ = accessibility_extras_menu_bar;
        match self.absent {}
    }

    /// `AppKit.NSPopover.setAccessibilityMenuBar(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityMenuBar(_:)"))]
    pub fn set_accessibility_menu_bar(&self, accessibility_menu_bar: Option<&NsObject>) {
        let _ = accessibility_menu_bar;
        match self.absent {}
    }

    /// `AppKit.NSPopover.setAccessibilityColumnTitles(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityColumnTitles(_:)")
    )]
    pub fn set_accessibility_column_titles(
        &self,
        accessibility_column_titles: Option<&[&NsObject]>,
    ) {
        let _ = accessibility_column_titles;
        match self.absent {}
    }

    /// `AppKit.NSPopover.isAccessibilityOrderedByRow()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "isAccessibilityOrderedByRow()")
    )]
    pub fn is_accessibility_ordered_by_row(&self) -> bool {
        match self.absent {}
    }
}

impl NsPopover {
    /// `AppKit.NSPopover.setAccessibilityOrderedByRow(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityOrderedByRow(_:)")
    )]
    pub fn set_accessibility_ordered_by_row(&self, accessibility_ordered_by_row: bool) {
        let _ = accessibility_ordered_by_row;
        match self.absent {}
    }

    /// `AppKit.NSPopover.accessibilityHorizontalUnits()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityHorizontalUnits()")
    )]
    pub fn accessibility_horizontal_units(&self) -> NsAccessibilityUnits {
        match self.absent {}
    }

    /// `AppKit.NSPopover.setAccessibilityHorizontalUnits(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityHorizontalUnits(_:)")
    )]
    pub fn set_accessibility_horizontal_units(
        &self,
        accessibility_horizontal_units: NsAccessibilityUnits,
    ) {
        let _ = accessibility_horizontal_units;
        match self.absent {}
    }

    /// `AppKit.NSPopover.accessibilityVerticalUnits()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityVerticalUnits()")
    )]
    pub fn accessibility_vertical_units(&self) -> NsAccessibilityUnits {
        match self.absent {}
    }

    /// `AppKit.NSPopover.setAccessibilityVerticalUnits(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityVerticalUnits(_:)")
    )]
    pub fn set_accessibility_vertical_units(
        &self,
        accessibility_vertical_units: NsAccessibilityUnits,
    ) {
        let _ = accessibility_vertical_units;
        match self.absent {}
    }

    /// `AppKit.NSPopover.accessibilityHorizontalUnitDescription()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityHorizontalUnitDescription()")
    )]
    pub fn accessibility_horizontal_unit_description(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSPopover.setAccessibilityHorizontalUnitDescription(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityHorizontalUnitDescription(_:)")
    )]
    pub fn set_accessibility_horizontal_unit_description(
        &self,
        accessibility_horizontal_unit_description: Option<&str>,
    ) {
        let _ = accessibility_horizontal_unit_description;
        match self.absent {}
    }

    /// `AppKit.NSPopover.accessibilityVerticalUnitDescription()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityVerticalUnitDescription()")
    )]
    pub fn accessibility_vertical_unit_description(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSPopover.setAccessibilityVerticalUnitDescription(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setAccessibilityVerticalUnitDescription(_:)")
    )]
    pub fn set_accessibility_vertical_unit_description(
        &self,
        accessibility_vertical_unit_description: Option<&str>,
    ) {
        let _ = accessibility_vertical_unit_description;
        match self.absent {}
    }

    /// `AppKit.NSPopover.setAccessibilityHandles(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAccessibilityHandles(_:)"))]
    pub fn set_accessibility_handles(&self, accessibility_handles: Option<&[&NsObject]>) {
        let _ = accessibility_handles;
        match self.absent {}
    }
}
