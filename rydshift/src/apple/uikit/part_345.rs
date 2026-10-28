// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTextField {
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

    /// Sets `UIKit.UITextField.writingToolsBehavior`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "writingToolsBehavior", set))]
    pub fn set_writing_tools_behavior(&self, value: UiWritingToolsBehavior) {
        let _ = value;
        match self.absent {}
    }
}

impl UiTextField {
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
    pub fn set_allowed_writing_tools_result_options(&self, value: &UiWritingToolsResultOptions) {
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
}

/// `UIKit.UITextField.BorderStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UITextField.BorderStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTextFieldBorderStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "line"))]
    Line,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bezel"))]
    Bezel,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "roundedRect"))]
    RoundedRect,
}

/// `UIKit.UITextField.DidEndEditingReason`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UITextField.DidEndEditingReason")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTextFieldDidEndEditingReason {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "committed"))]
    Committed,
}

/// `UIKit.UITextField.ViewMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UITextField.ViewMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiTextFieldViewMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "never"))]
    Never,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "whileEditing"))]
    WhileEditing,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unlessEditing"))]
    UnlessEditing,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "always"))]
    Always,
}

/// `UIKit.UITextFormattingCoordinator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITextFormattingCoordinator", main_actor)
)]
pub struct UiTextFormattingCoordinator {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextFormattingCoordinator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextFormattingCoordinator {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITextFormattingCoordinator`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextFormattingCoordinator> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextFormattingCoordinator) -> bool {
        let _ = other;
        match self.absent {}
    }
}
