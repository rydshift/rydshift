// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPopover {
    /// `AppKit.NSPopover.performClose(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "performClose(_:)"))]
    pub fn perform_close(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSPopover.close()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "close()"))]
    pub fn close(&self) {
        match self.absent {}
    }

    /// `AppKit.NSPopover.closeReasonUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "closeReasonUserInfoKey")
    )]
    pub fn close_reason_user_info_key(main: MainThread) -> String {
        main.never()
    }

    /// `AppKit.NSPopover.willShowNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willShowNotification")
    )]
    pub fn will_show_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSPopover.didShowNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didShowNotification")
    )]
    pub fn did_show_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSPopover.willCloseNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "willCloseNotification")
    )]
    pub fn will_close_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSPopover.didCloseNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didCloseNotification")
    )]
    pub fn did_close_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSPopover.accessibilityLayoutPoint(forScreenPoint:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityLayoutPoint(forScreenPoint:)")
    )]
    pub fn accessibility_layout_point(&self, point: CgPoint) -> CgPoint {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSPopover.accessibilityLayoutSize(forScreenSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityLayoutSize(forScreenSize:)")
    )]
    pub fn accessibility_layout_size(&self, size: CgSize) -> CgSize {
        let _ = size;
        match self.absent {}
    }

    /// `AppKit.NSPopover.accessibilityScreenPoint(forLayoutPoint:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityScreenPoint(forLayoutPoint:)")
    )]
    pub fn accessibility_screen_point(&self, point: CgPoint) -> CgPoint {
        let _ = point;
        match self.absent {}
    }
}

impl NsPopover {
    /// `AppKit.NSPopover.accessibilityScreenSize(forLayoutSize:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityScreenSize(forLayoutSize:)")
    )]
    pub fn accessibility_screen_size(&self, size: CgSize) -> CgSize {
        let _ = size;
        match self.absent {}
    }

    /// `AppKit.NSPopover.accessibilityAttributedString(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityAttributedString(for:)")
    )]
    pub fn accessibility_attributed_string(&self, range: NsRange) -> Option<NsAttributedString> {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSPopover.accessibilityRange(forLine:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityRange(forLine:)")
    )]
    pub fn accessibility_range_for_line(&self, line: isize) -> NsRange {
        let _ = line;
        match self.absent {}
    }

    /// `AppKit.NSPopover.accessibilityString(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityString(for:)"))]
    pub fn accessibility_string(&self, range: NsRange) -> Option<String> {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSPopover.accessibilityRange(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityRange(for:)"))]
    pub fn accessibility_range_for(&self, point: CgPoint) -> NsRange {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSPopover.accessibilityFrame(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityFrame(for:)"))]
    pub fn accessibility_frame_for(&self, range: NsRange) -> CgRect {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSPopover.accessibilityRTF(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityRTF(for:)"))]
    pub fn accessibility_rtf(&self, range: NsRange) -> Option<Vec<u8>> {
        let _ = range;
        match self.absent {}
    }

    /// `AppKit.NSPopover.accessibilityStyleRange(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityStyleRange(for:)")
    )]
    pub fn accessibility_style_range(&self, index: isize) -> NsRange {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSPopover.accessibilityLine(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityLine(for:)"))]
    pub fn accessibility_line(&self, index: isize) -> isize {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSPopover.accessibilityPerformCancel()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformCancel()")
    )]
    pub fn accessibility_perform_cancel(&self) -> bool {
        match self.absent {}
    }
}

impl NsPopover {
    /// `AppKit.NSPopover.accessibilityPerformConfirm()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformConfirm()")
    )]
    pub fn accessibility_perform_confirm(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSPopover.accessibilityPerformDecrement()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformDecrement()")
    )]
    pub fn accessibility_perform_decrement(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSPopover.accessibilityPerformDelete()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformDelete()")
    )]
    pub fn accessibility_perform_delete(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSPopover.accessibilityPerformIncrement()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformIncrement()")
    )]
    pub fn accessibility_perform_increment(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSPopover.accessibilityPerformPick()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityPerformPick()"))]
    pub fn accessibility_perform_pick(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSPopover.accessibilityPerformPress()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityPerformPress()"))]
    pub fn accessibility_perform_press(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSPopover.accessibilityPerformRaise()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "accessibilityPerformRaise()"))]
    pub fn accessibility_perform_raise(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSPopover.accessibilityPerformShowAlternateUI()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformShowAlternateUI()")
    )]
    pub fn accessibility_perform_show_alternate_ui(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSPopover.accessibilityPerformShowDefaultUI()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformShowDefaultUI()")
    )]
    pub fn accessibility_perform_show_default_ui(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSPopover.accessibilityPerformShowMenu()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "accessibilityPerformShowMenu()")
    )]
    pub fn accessibility_perform_show_menu(&self) -> bool {
        match self.absent {}
    }
}
