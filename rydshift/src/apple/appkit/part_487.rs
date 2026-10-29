// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTextView {
    /// `AppKit.NSTextView.ignoreModifierKeys(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "ignoreModifierKeys(for:)"))]
    pub fn ignore_modifier_keys(&self, session: &NsDraggingSession) -> bool {
        let _ = session;
        match self.absent {}
    }

    /// `AppKit.NSTextView.validateMenuItem(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "validateMenuItem(_:)"))]
    pub fn validate_menu_item(&self, menu_item: &NsMenuItem) -> bool {
        let _ = menu_item;
        match self.absent {}
    }

    /// `AppKit.NSTextView.contentType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentType"))]
    pub fn content_type(&self) -> Option<NsTextContentType> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTextView.contentType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentType", set))]
    pub fn set_content_type(&self, value: Option<&NsTextContentType>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTextView.insertText(_:replacementRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insertText(_:replacementRange:)")
    )]
    pub fn insert_text(&self, string: &NsObject, replacement_range: NsRange) {
        let _ = (string, replacement_range);
        match self.absent {}
    }

    /// `AppKit.NSTextView.setMarkedText(_:selectedRange:replacementRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setMarkedText(_:selectedRange:replacementRange:)")
    )]
    pub fn set_marked_text(
        &self,
        string: &NsObject,
        selected_range: NsRange,
        replacement_range: NsRange,
    ) {
        let _ = (string, selected_range, replacement_range);
        match self.absent {}
    }

    /// `AppKit.NSTextView.unmarkText()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "unmarkText()"))]
    pub fn unmark_text(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTextView.selectedRange()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "selectedRange()"))]
    pub fn selected_range(&self) -> NsRange {
        match self.absent {}
    }

    /// `AppKit.NSTextView.markedRange()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "markedRange()"))]
    pub fn marked_range(&self) -> NsRange {
        match self.absent {}
    }

    /// `AppKit.NSTextView.hasMarkedText()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "hasMarkedText()"))]
    pub fn has_marked_text(&self) -> bool {
        match self.absent {}
    }
}

impl NsTextView {
    /// `AppKit.NSTextView.validAttributesForMarkedText()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "validAttributesForMarkedText()")
    )]
    pub fn valid_attributes_for_marked_text(&self) -> Vec<NsAttributedStringKey> {
        match self.absent {}
    }

    /// `AppKit.NSTextView.characterIndex(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "characterIndex(for:)"))]
    pub fn character_index(&self, point: CgPoint) -> isize {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSTextView.attributedString()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "attributedString()"))]
    pub fn attributed_string(&self) -> NsAttributedString {
        match self.absent {}
    }

    /// `AppKit.NSTextView.fractionOfDistanceThroughGlyph(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "fractionOfDistanceThroughGlyph(for:)")
    )]
    pub fn fraction_of_distance_through_glyph(&self, point: CgPoint) -> f64 {
        let _ = point;
        match self.absent {}
    }

    /// `AppKit.NSTextView.baselineDeltaForCharacter(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "baselineDeltaForCharacter(at:)")
    )]
    pub fn baseline_delta_for_character(&self, an_index: isize) -> f64 {
        let _ = an_index;
        match self.absent {}
    }

    /// `AppKit.NSTextView.windowLevel()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "windowLevel()"))]
    pub fn window_level(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSTextView.drawsVerticallyForCharacter(at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "drawsVerticallyForCharacter(at:)")
    )]
    pub fn draws_vertically_for_character(&self, char_index: isize) -> bool {
        let _ = char_index;
        match self.absent {}
    }

    /// `AppKit.NSTextView.preferredTextAccessoryPlacement()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "preferredTextAccessoryPlacement()")
    )]
    pub fn preferred_text_accessory_placement(&self) -> NsTextCursorAccessoryPlacement {
        match self.absent {}
    }

    /// `AppKit.NSTextView.unionRectInVisibleSelectedRange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "unionRectInVisibleSelectedRange")
    )]
    pub fn union_rect_in_visible_selected_range(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSTextView.documentVisibleRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentVisibleRect"))]
    pub fn document_visible_rect(&self) -> CgRect {
        match self.absent {}
    }
}

impl NsTextView {
    /// `AppKit.NSTextView.supportsAdaptiveImageGlyph`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "supportsAdaptiveImageGlyph")
    )]
    pub fn supports_adaptive_image_glyph(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSTextView.insert(_:replacementRange:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insert(_:replacementRange:)"))]
    pub fn insert(&self, adaptive_image_glyph: &NsAdaptiveImageGlyph, replacement_range: NsRange) {
        let _ = (adaptive_image_glyph, replacement_range);
        match self.absent {}
    }

    /// `AppKit.NSTextView.layoutOrientation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutOrientation"))]
    pub fn layout_orientation(&self) -> NsLayoutManagerTextLayoutOrientation {
        match self.absent {}
    }

    /// `AppKit.NSTextView.touchBar(_:makeItemForIdentifier:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "touchBar(_:makeItemForIdentifier:)")
    )]
    pub fn touch_bar(
        &self,
        touch_bar: &NsTouchBar,
        identifier: &NsTouchBarItemIdentifier,
    ) -> Option<NsTouchBarItem> {
        let _ = (touch_bar, identifier);
        match self.absent {}
    }

    /// `AppKit.NSTextView.validateUserInterfaceItem(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "validateUserInterfaceItem(_:)")
    )]
    pub fn validate_user_interface_item(&self, item: &AnyNsValidatedUserInterfaceItem) -> bool {
        let _ = item;
        match self.absent {}
    }
}

/// `any AppKit.NSTextViewDelegate`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSTextViewDelegate"))]
pub struct AnyNsTextViewDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsTextViewDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsTextViewDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsTextViewDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsTextViewDelegate {
    /// An object that conforms to `AppKit.NSTextViewDelegate` by `value`'s impl of `NsTextViewDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsTextViewDelegate>(main: MainThread, value: T) -> AnyNsTextViewDelegate {
        let _ = value;
        main.never()
    }
}
