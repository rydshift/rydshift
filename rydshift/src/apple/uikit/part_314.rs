// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTextField {
    /// `UIKit.UITextField.minimumFontSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumFontSize"))]
    pub fn minimum_font_size(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.minimumFontSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumFontSize", set))]
    pub fn set_minimum_font_size(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.background`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "background"))]
    pub fn background(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.background`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "background", set))]
    pub fn set_background(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.disabledBackground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "disabledBackground"))]
    pub fn disabled_background(&self) -> Option<UiImage> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.disabledBackground`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "disabledBackground", set))]
    pub fn set_disabled_background(&self, value: Option<&UiImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.isEditing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditing"))]
    pub fn is_editing(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UITextField.allowsEditingTextAttributes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsEditingTextAttributes")
    )]
    pub fn allows_editing_text_attributes(&self) -> bool {
        match self.absent {}
    }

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
}

impl UiTextField {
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
}

impl UiTextField {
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
}
