// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTextField {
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
}

impl UiTextField {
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

    /// `UIKit.UITextField.textDragInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textDragInteraction"))]
    pub fn text_drag_interaction(&self) -> Option<UiDragInteraction> {
        match self.absent {}
    }

    /// `UIKit.UITextField.isTextDragActive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTextDragActive"))]
    pub fn is_text_drag_active(&self) -> bool {
        match self.absent {}
    }
}

impl UiTextField {
    /// `UIKit.UITextField.textDragOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textDragOptions"))]
    pub fn text_drag_options(&self) -> UiTextDragOptions {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.textDragOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textDragOptions", set))]
    pub fn set_text_drag_options(&self, value: &UiTextDragOptions) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.textDropInteraction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textDropInteraction"))]
    pub fn text_drop_interaction(&self) -> Option<UiDropInteraction> {
        match self.absent {}
    }

    /// `UIKit.UITextField.isTextDropActive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTextDropActive"))]
    pub fn is_text_drop_active(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UITextField.text(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "text(in:)"))]
    pub fn text_in(&self, range: &UiTextRange) -> Option<String> {
        let _ = range;
        match self.absent {}
    }

    /// `UIKit.UITextField.replace(_:withText:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "replace(_:withText:)"))]
    pub fn replace_with_text(&self, range: &UiTextRange, text: &str) {
        let _ = (range, text);
        match self.absent {}
    }

    /// `UIKit.UITextField.selectedTextRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedTextRange"))]
    pub fn selected_text_range(&self) -> Option<UiTextRange> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.selectedTextRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedTextRange", set))]
    pub fn set_selected_text_range(&self, value: Option<&UiTextRange>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.markedTextRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "markedTextRange"))]
    pub fn marked_text_range(&self) -> Option<UiTextRange> {
        match self.absent {}
    }

    /// `UIKit.UITextField.setMarkedText(_:selectedRange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setMarkedText(_:selectedRange:)")
    )]
    pub fn set_marked_text(&self, marked_text: Option<&str>, selected_range: NsRange) {
        let _ = (marked_text, selected_range);
        match self.absent {}
    }
}
