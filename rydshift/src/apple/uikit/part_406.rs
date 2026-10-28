// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTextField {
    /// `UIKit.UITextField.insertTextPlaceholder(with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insertTextPlaceholder(with:)")
    )]
    pub fn insert_text_placeholder(&self, size: CgSize) -> UiTextPlaceholder {
        let _ = size;
        match self.absent {}
    }

    /// `UIKit.UITextField.remove(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "remove(_:)"))]
    pub fn remove(&self, text_placeholder: &UiTextPlaceholder) {
        let _ = text_placeholder;
        match self.absent {}
    }

    /// `UIKit.UITextField.beginFloatingCursor(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "beginFloatingCursor(at:)"))]
    pub fn begin_floating_cursor(&self, point: CgPoint) {
        let _ = point;
        match self.absent {}
    }

    /// `UIKit.UITextField.updateFloatingCursor(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateFloatingCursor(at:)"))]
    pub fn update_floating_cursor(&self, point: CgPoint) {
        let _ = point;
        match self.absent {}
    }

    /// `UIKit.UITextField.endFloatingCursor()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endFloatingCursor()"))]
    pub fn end_floating_cursor(&self) {
        match self.absent {}
    }

    /// `UIKit.UITextField.caretTransform(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "caretTransform(for:)"))]
    pub fn caret_transform(&self, position: &UiTextPosition) -> CgAffineTransform {
        let _ = position;
        match self.absent {}
    }

    /// `UIKit.UITextField.editMenu(for:suggestedActions:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "editMenu(for:suggestedActions:)")
    )]
    pub fn edit_menu(
        &self,
        text_range: &UiTextRange,
        suggested_actions: &[&UiMenuElement],
    ) -> Option<UiMenu> {
        let _ = (text_range, suggested_actions);
        match self.absent {}
    }

    /// `UIKit.UITextField.willPresentEditMenu(animator:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "willPresentEditMenu(animator:)")
    )]
    pub fn will_present_edit_menu(&self, animator: &AnyUiEditMenuInteractionAnimating) {
        let _ = animator;
        match self.absent {}
    }

    /// `UIKit.UITextField.willDismissEditMenu(animator:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "willDismissEditMenu(animator:)")
    )]
    pub fn will_dismiss_edit_menu(&self, animator: &AnyUiEditMenuInteractionAnimating) {
        let _ = animator;
        match self.absent {}
    }

    /// `UIKit.UITextField.supportsAdaptiveImageGlyph`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "supportsAdaptiveImageGlyph")
    )]
    pub fn supports_adaptive_image_glyph(&self) -> bool {
        match self.absent {}
    }
}

impl UiTextField {
    /// Sets `UIKit.UITextField.supportsAdaptiveImageGlyph`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "supportsAdaptiveImageGlyph", set)
    )]
    pub fn set_supports_adaptive_image_glyph(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.insert(_:replacementRange:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insert(_:replacementRange:)"))]
    pub fn insert(
        &self,
        adaptive_image_glyph: &NsAdaptiveImageGlyph,
        replacement_range: &UiTextRange,
    ) {
        let _ = (adaptive_image_glyph, replacement_range);
        match self.absent {}
    }

    /// `UIKit.UITextField.isEditable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditable"))]
    pub fn is_editable(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UITextField.insertAttributedText(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertAttributedText(_:)"))]
    pub fn insert_attributed_text(&self, string: &NsAttributedString) {
        let _ = string;
        match self.absent {}
    }

    /// `UIKit.UITextField.attributedText(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "attributedText(in:)"))]
    pub fn attributed_text_in(&self, range: &UiTextRange) -> NsAttributedString {
        let _ = range;
        match self.absent {}
    }

    /// `UIKit.UITextField.replace(_:withAttributedText:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "replace(_:withAttributedText:)")
    )]
    pub fn replace_with_attributed_text(
        &self,
        range: &UiTextRange,
        attributed_text: &NsAttributedString,
    ) {
        let _ = (range, attributed_text);
        match self.absent {}
    }

    /// `UIKit.UITextField.willPresentWritingTools()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willPresentWritingTools()"))]
    pub fn will_present_writing_tools(&self) {
        match self.absent {}
    }

    /// `UIKit.UITextField.didDismissWritingTools()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didDismissWritingTools()"))]
    pub fn did_dismiss_writing_tools(&self) {
        match self.absent {}
    }

    /// `UIKit.UITextField.unobscuredContentRect`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "unobscuredContentRect",
            available = "iOS 26.4, macCatalyst 26.4"
        )
    )]
    pub fn unobscured_content_rect(&self, since: SinceIos26_4Catalyst26_4) -> CgRect {
        let _ = since;
        match self.absent {}
    }

    /// `UIKit.UITextField.autocapitalizationType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autocapitalizationType"))]
    pub fn autocapitalization_type(&self) -> UiTextAutocapitalizationType {
        match self.absent {}
    }
}
