// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTextField {
    /// `UIKit.UITextField.borderStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "borderStyle"))]
    pub fn border_style(&self) -> UiTextFieldBorderStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.borderStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "borderStyle", set))]
    pub fn set_border_style(&self, value: UiTextFieldBorderStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.placeholder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "placeholder"))]
    pub fn placeholder(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.placeholder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "placeholder", set))]
    pub fn set_placeholder(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.attributedPlaceholder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedPlaceholder"))]
    pub fn attributed_placeholder(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.attributedPlaceholder`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "attributedPlaceholder", set)
    )]
    pub fn set_attributed_placeholder(&self, value: Option<&NsAttributedString>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.clearsOnBeginEditing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "clearsOnBeginEditing"))]
    pub fn clears_on_begin_editing(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.clearsOnBeginEditing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "clearsOnBeginEditing", set))]
    pub fn set_clears_on_begin_editing(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.adjustsFontSizeToFitWidth`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "adjustsFontSizeToFitWidth"))]
    pub fn adjusts_font_size_to_fit_width(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.adjustsFontSizeToFitWidth`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "adjustsFontSizeToFitWidth", set)
    )]
    pub fn set_adjusts_font_size_to_fit_width(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}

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

    /// `UIKit.UITextField.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiTextFieldDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiTextFieldDelegate>) {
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
}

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
