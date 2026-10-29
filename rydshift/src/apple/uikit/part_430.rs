// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTextField {
    /// Sets `UIKit.UITextField.returnKeyType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "returnKeyType", set))]
    pub fn set_return_key_type(&self, value: UiReturnKeyType) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.enablesReturnKeyAutomatically`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "enablesReturnKeyAutomatically")
    )]
    pub fn enables_return_key_automatically(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.enablesReturnKeyAutomatically`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "enablesReturnKeyAutomatically", set)
    )]
    pub fn set_enables_return_key_automatically(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.isSecureTextEntry`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSecureTextEntry"))]
    pub fn is_secure_text_entry(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.isSecureTextEntry`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isSecureTextEntry", set))]
    pub fn set_is_secure_text_entry(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.textContentType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textContentType"))]
    pub fn text_content_type(&self) -> Option<UiTextContentType> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.textContentType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "textContentType", set))]
    pub fn set_text_content_type(&self, value: Option<&UiTextContentType>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.passwordRules`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "passwordRules"))]
    pub fn password_rules(&self) -> Option<UiTextInputPasswordRules> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.passwordRules`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "passwordRules", set))]
    pub fn set_password_rules(&self, value: Option<&UiTextInputPasswordRules>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.writingToolsBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "writingToolsBehavior"))]
    pub fn writing_tools_behavior(&self) -> UiWritingToolsBehavior {
        match self.absent {}
    }
}

impl UiTextField {
    /// Sets `UIKit.UITextField.writingToolsBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "writingToolsBehavior", set))]
    pub fn set_writing_tools_behavior(&self, value: UiWritingToolsBehavior) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.allowedWritingToolsResultOptions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowedWritingToolsResultOptions")
    )]
    pub fn allowed_writing_tools_result_options(&self) -> UiWritingToolsResultOptions {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.allowedWritingToolsResultOptions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowedWritingToolsResultOptions", set)
    )]
    pub fn set_allowed_writing_tools_result_options(&self, value: UiWritingToolsResultOptions) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextField.allowsNumberPadPopover`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "allowsNumberPadPopover",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn allows_number_pad_popover(&self, since: SinceIos26_0Catalyst26_0) -> bool {
        let _ = since;
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.allowsNumberPadPopover`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            property = "allowsNumberPadPopover",
            set,
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_allows_number_pad_popover(&self, since: SinceIos26_0Catalyst26_0, value: bool) {
        let _ = (since, value);
        match self.absent {}
    }

    /// `UIKit.UITextField.pasteDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pasteDelegate"))]
    pub fn paste_delegate(&self) -> Option<AnyUiTextPasteDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextField.pasteDelegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pasteDelegate", set))]
    pub fn set_paste_delegate(&self, value: Option<&AnyUiTextPasteDelegate>) {
        let _ = value;
        match self.absent {}
    }
}

/// `UIKit.UITextField.BorderStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UITextField.BorderStyle"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTextFieldBorderStyle(pub isize);

impl UiTextFieldBorderStyle {
    /// `UIKit.UITextField.BorderStyle.none`.
    pub const NONE: UiTextFieldBorderStyle = UiTextFieldBorderStyle(0);

    /// `UIKit.UITextField.BorderStyle.line`.
    pub const LINE: UiTextFieldBorderStyle = UiTextFieldBorderStyle(1);

    /// `UIKit.UITextField.BorderStyle.bezel`.
    pub const BEZEL: UiTextFieldBorderStyle = UiTextFieldBorderStyle(2);

    /// `UIKit.UITextField.BorderStyle.roundedRect`.
    pub const ROUNDED_RECT: UiTextFieldBorderStyle = UiTextFieldBorderStyle(3);
}

/// `any UIKit.UITextFieldDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITextFieldDelegate", main_actor)
)]
pub struct AnyUiTextFieldDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTextFieldDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTextFieldDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTextFieldDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiTextFieldDelegate {
    /// An object that conforms to `UIKit.UITextFieldDelegate` by `value`'s impl of `UiTextFieldDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiTextFieldDelegate>(main: MainThread, value: T) -> AnyUiTextFieldDelegate {
        let _ = value;
        main.never()
    }
}
