// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTextField {
    /// `UIKit.UITextField.text`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "text"))]
    pub fn text(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.text`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "text", set))]
    pub fn set_text(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.attributedText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedText"))]
    pub fn attributed_text(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.attributedText`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedText", set))]
    pub fn set_attributed_text(&self, value: Option<&NsAttributedString>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.textColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textColor"))]
    pub fn text_color(&self) -> Option<UiColor> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.textColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textColor", set))]
    pub fn set_text_color(&self, value: Option<&UiColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font"))]
    pub fn font(&self) -> Option<UiFont> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.font`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "font", set))]
    pub fn set_font(&self, value: Option<&UiFont>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.textAlignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textAlignment"))]
    pub fn text_alignment(&self) -> NsTextAlignment {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.textAlignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textAlignment", set))]
    pub fn set_text_alignment(&self, value: NsTextAlignment) {
        let _ = value;
        match self.absent {}
    }
}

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
