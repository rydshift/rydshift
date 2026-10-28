// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.UITextDroppable`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITextDroppable", main_actor)
)]
pub struct AnyUiTextDroppable {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTextDroppable {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTextDroppable {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTextDroppable) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UITextField`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITextField", main_actor)
)]
pub struct UiTextField {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextField {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextField {
    /// The value as a `UIKit.UIControl`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_control(&self) -> UiControl {
        match self.absent {}
    }

    /// The value as a `UIKit.UIView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view(&self) -> UiView {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITextField`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextField> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextField) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
