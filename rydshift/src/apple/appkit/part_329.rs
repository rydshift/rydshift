// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextFieldCell {
    /// Sets `AppKit.NSTextFieldCell.bezelStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bezelStyle", set))]
    pub fn set_bezel_style(&self, value: NsTextFieldBezelStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextFieldCell.placeholderString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "placeholderString"))]
    pub fn placeholder_string(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextFieldCell.placeholderString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "placeholderString", set))]
    pub fn set_placeholder_string(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextFieldCell.placeholderAttributedString`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "placeholderAttributedString")
    )]
    pub fn placeholder_attributed_string(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextFieldCell.placeholderAttributedString`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "placeholderAttributedString", set)
    )]
    pub fn set_placeholder_attributed_string(&self, value: Option<&NsAttributedString>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextFieldCell.setWantsNotificationForMarkedText(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setWantsNotificationForMarkedText(_:)")
    )]
    pub fn set_wants_notification_for_marked_text(&self, flag: bool) {
        let _ = flag;
        match self.absent {}
    }

    /// `AppKit.NSTextFieldCell.allowedInputSourceLocales`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedInputSourceLocales"))]
    pub fn allowed_input_source_locales(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextFieldCell.allowedInputSourceLocales`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowedInputSourceLocales", set)
    )]
    pub fn set_allowed_input_source_locales(&self, value: Option<&[&str]>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextFieldCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsTextFieldCell {
        main.never()
    }
}

/// `AppKit.NSTextFinder`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTextFinder"))]
pub struct NsTextFinder {
    pub(crate) absent: Absent,
}

impl Clone for NsTextFinder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTextFinder {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTextFinder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTextFinder> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTextFinder) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTextFinder {
    /// `AppKit.NSTextFinder.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTextFinder {
        platform.never()
    }

    /// `AppKit.NSTextFinder.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> NsTextFinder {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSTextFinder.performAction(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "performAction(_:)"))]
    pub fn perform_action(&self, op: NsTextFinderAction) {
        let _ = op;
        match self.absent {}
    }

    /// `AppKit.NSTextFinder.validateAction(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "validateAction(_:)"))]
    pub fn validate_action(&self, op: NsTextFinderAction) -> bool {
        let _ = op;
        match self.absent {}
    }

    /// `AppKit.NSTextFinder.cancelFindIndicator()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cancelFindIndicator()"))]
    pub fn cancel_find_indicator(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextFinder.findIndicatorNeedsUpdate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "findIndicatorNeedsUpdate"))]
    pub fn find_indicator_needs_update(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextFinder.findIndicatorNeedsUpdate`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "findIndicatorNeedsUpdate", set)
    )]
    pub fn set_find_indicator_needs_update(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextFinder.isIncrementalSearchingEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isIncrementalSearchingEnabled")
    )]
    pub fn is_incremental_searching_enabled(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextFinder.isIncrementalSearchingEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isIncrementalSearchingEnabled", set)
    )]
    pub fn set_is_incremental_searching_enabled(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextFinder.incrementalSearchingShouldDimContentView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "incrementalSearchingShouldDimContentView")
    )]
    pub fn incremental_searching_should_dim_content_view(&self) -> bool {
        match self.absent {}
    }
}

impl NsTextFinder {
    /// Sets `AppKit.NSTextFinder.incrementalSearchingShouldDimContentView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "incrementalSearchingShouldDimContentView", set)
    )]
    pub fn set_incremental_searching_should_dim_content_view(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextFinder.incrementalMatchRanges`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "incrementalMatchRanges"))]
    pub fn incremental_match_ranges(&self) -> Vec<NsValue> {
        match self.absent {}
    }

    /// `AppKit.NSTextFinder.drawIncrementalMatchHighlight(in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "drawIncrementalMatchHighlight(in:)")
    )]
    pub fn draw_incremental_match_highlight(platform: Platform, rect: CgRect) {
        let _ = rect;
        platform.never()
    }

    /// `AppKit.NSTextFinder.noteClientStringWillChange()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "noteClientStringWillChange()")
    )]
    pub fn note_client_string_will_change(&self) {
        match self.absent {}
    }
}
