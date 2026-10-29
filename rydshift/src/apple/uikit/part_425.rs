// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTextField {
    /// Sets `UIKit.UITextField.rightViewMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rightViewMode", set))]
    pub fn set_right_view_mode(&self, value: UiTextFieldViewMode) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.borderRect(forBounds:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "borderRect(forBounds:)"))]
    pub fn border_rect(&self, bounds: CgRect) -> CgRect {
        let _ = bounds;
        match self.absent {}
    }

    /// `UIKit.UITextField.textRect(forBounds:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "textRect(forBounds:)"))]
    pub fn text_rect(&self, bounds: CgRect) -> CgRect {
        let _ = bounds;
        match self.absent {}
    }

    /// `UIKit.UITextField.placeholderRect(forBounds:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "placeholderRect(forBounds:)"))]
    pub fn placeholder_rect(&self, bounds: CgRect) -> CgRect {
        let _ = bounds;
        match self.absent {}
    }

    /// `UIKit.UITextField.editingRect(forBounds:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "editingRect(forBounds:)"))]
    pub fn editing_rect(&self, bounds: CgRect) -> CgRect {
        let _ = bounds;
        match self.absent {}
    }

    /// `UIKit.UITextField.clearButtonRect(forBounds:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "clearButtonRect(forBounds:)"))]
    pub fn clear_button_rect(&self, bounds: CgRect) -> CgRect {
        let _ = bounds;
        match self.absent {}
    }

    /// `UIKit.UITextField.leftViewRect(forBounds:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "leftViewRect(forBounds:)"))]
    pub fn left_view_rect(&self, bounds: CgRect) -> CgRect {
        let _ = bounds;
        match self.absent {}
    }

    /// `UIKit.UITextField.rightViewRect(forBounds:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rightViewRect(forBounds:)"))]
    pub fn right_view_rect(&self, bounds: CgRect) -> CgRect {
        let _ = bounds;
        match self.absent {}
    }

    /// `UIKit.UITextField.drawPlaceholder(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawPlaceholder(in:)"))]
    pub fn draw_placeholder(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }

    /// `UIKit.UITextField.inputView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inputView"))]
    pub fn input_view(&self) -> Option<UiView> {
        match self.absent {}
    }
}

impl UiTextField {
    /// Sets `UIKit.UITextField.inputView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inputView", set))]
    pub fn set_input_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.inputAccessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inputAccessoryView"))]
    pub fn input_accessory_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.inputAccessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "inputAccessoryView", set))]
    pub fn set_input_accessory_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.clearsOnInsertion`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "clearsOnInsertion"))]
    pub fn clears_on_insertion(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.clearsOnInsertion`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "clearsOnInsertion", set))]
    pub fn set_clears_on_insertion(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.textDidBeginEditingNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textDidBeginEditingNotification")
    )]
    pub fn text_did_begin_editing_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UITextField.textDidEndEditingNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textDidEndEditingNotification")
    )]
    pub fn text_did_end_editing_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UITextField.textDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textDidChangeNotification")
    )]
    pub fn text_did_change_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UITextField.didEndEditingReasonUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didEndEditingReasonUserInfoKey")
    )]
    pub fn did_end_editing_reason_user_info_key(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UITextField.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiTextField {
        let _ = frame;
        main.never()
    }
}

impl UiTextField {
    /// `UIKit.UITextField.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiTextField> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UITextField.init(frame:primaryAction:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:primaryAction:)"))]
    pub fn with_frame_primary_action(
        main: MainThread,
        frame: CgRect,
        primary_action: Option<&UiAction>,
    ) -> UiTextField {
        let _ = (frame, primary_action);
        main.never()
    }

    /// `UIKit.UITextField.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTextField {
        main.never()
    }

    /// `UIKit.UITextField.adjustsFontForContentSizeCategory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "adjustsFontForContentSizeCategory")
    )]
    pub fn adjusts_font_for_content_size_category(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.adjustsFontForContentSizeCategory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "adjustsFontForContentSizeCategory", set)
    )]
    pub fn set_adjusts_font_for_content_size_category(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.hasText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasText"))]
    pub fn has_text(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UITextField.insertText(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertText(_:)"))]
    pub fn insert_text(&self, text: &str) {
        let _ = text;
        match self.absent {}
    }

    /// `UIKit.UITextField.deleteBackward()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deleteBackward()"))]
    pub fn delete_backward(&self) {
        match self.absent {}
    }

    /// `UIKit.UITextField.sizingRule`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sizingRule"))]
    pub fn sizing_rule(&self) -> UiLetterformAwareSizingRule {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.sizingRule`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sizingRule", set))]
    pub fn set_sizing_rule(&self, value: UiLetterformAwareSizingRule) {
        let _ = value;
        match self.absent {}
    }
}
