// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTextField {
    /// Sets `UIKit.UITextField.allowsEditingTextAttributes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsEditingTextAttributes", set)
    )]
    pub fn set_allows_editing_text_attributes(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.clearButtonMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "clearButtonMode"))]
    pub fn clear_button_mode(&self) -> UiTextFieldViewMode {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.clearButtonMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "clearButtonMode", set))]
    pub fn set_clear_button_mode(&self, value: UiTextFieldViewMode) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.leftView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leftView"))]
    pub fn left_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.leftView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leftView", set))]
    pub fn set_left_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.leftViewMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leftViewMode"))]
    pub fn left_view_mode(&self) -> UiTextFieldViewMode {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.leftViewMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leftViewMode", set))]
    pub fn set_left_view_mode(&self, value: UiTextFieldViewMode) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.rightView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rightView"))]
    pub fn right_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.rightView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rightView", set))]
    pub fn set_right_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.rightViewMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rightViewMode"))]
    pub fn right_view_mode(&self) -> UiTextFieldViewMode {
        match self.absent {}
    }
}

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
        rydshift_tool::apple(static_property = "textDidBeginEditingNotification", nonisolated)
    )]
    pub fn text_did_begin_editing_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UITextField.textDidEndEditingNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textDidEndEditingNotification", nonisolated)
    )]
    pub fn text_did_end_editing_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UITextField.textDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textDidChangeNotification", nonisolated)
    )]
    pub fn text_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `UIKit.UITextField.didEndEditingReasonUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didEndEditingReasonUserInfoKey", nonisolated)
    )]
    pub fn did_end_editing_reason_user_info_key(platform: Platform) -> String {
        platform.never()
    }

    /// `UIKit.UITextField.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiTextField {
        let _ = frame;
        main.never()
    }
}
