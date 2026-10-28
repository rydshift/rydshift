// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `UIKit.UITextFieldDelegate`, which a type conforms to through an adapter: `AnyUiTextFieldDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "UIKit.UITextFieldDelegate"))]
pub trait UiTextFieldDelegate: Sized + 'static {
    optional_requirement!("textFieldDidBeginEditing(_:)" fn text_field_did_begin_editing(&self, main: MainThread, text_field: UiTextField));
    optional_requirement!("textFieldDidChangeSelection(_:)" fn text_field_did_change_selection(&self, main: MainThread, text_field: UiTextField));
    optional_requirement!("textFieldDidEndEditing(_:)" fn text_field_did_end_editing(&self, main: MainThread, text_field: UiTextField));
    optional_requirement!("textFieldDidEndEditing(_:reason:)" fn text_field_did_end_editing_reason(&self, main: MainThread, text_field: UiTextField, reason: UiTextFieldDidEndEditingReason));
    optional_requirement!("textFieldShouldBeginEditing(_:)" fn text_field_should_begin_editing(&self, main: MainThread, text_field: UiTextField) -> bool);
    optional_requirement!("textFieldShouldClear(_:)" fn text_field_should_clear(&self, main: MainThread, text_field: UiTextField) -> bool);
    optional_requirement!("textFieldShouldEndEditing(_:)" fn text_field_should_end_editing(&self, main: MainThread, text_field: UiTextField) -> bool);
    optional_requirement!("textFieldShouldReturn(_:)" fn text_field_should_return(&self, main: MainThread, text_field: UiTextField) -> bool);
    optional_requirement!("textField(_:willDismissEditMenuWith:)" fn text_field_will_dismiss_edit_menu_with(&self, main: MainThread, text_field: UiTextField, animator: AnyUiEditMenuInteractionAnimating));
    optional_requirement!("textField(_:willPresentEditMenuWith:)" fn text_field_will_present_edit_menu_with(&self, main: MainThread, text_field: UiTextField, animator: AnyUiEditMenuInteractionAnimating));
}

/// `UIKit.UITextField.DidEndEditingReason`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UITextField.DidEndEditingReason")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTextFieldDidEndEditingReason(pub isize);

impl UiTextFieldDidEndEditingReason {
    /// `UIKit.UITextField.DidEndEditingReason.committed`.
    pub const COMMITTED: UiTextFieldDidEndEditingReason = UiTextFieldDidEndEditingReason(0);
}

/// `UIKit.UITextField.ViewMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UITextField.ViewMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiTextFieldViewMode(pub isize);

impl UiTextFieldViewMode {
    /// `UIKit.UITextField.ViewMode.never`.
    pub const NEVER: UiTextFieldViewMode = UiTextFieldViewMode(0);

    /// `UIKit.UITextField.ViewMode.whileEditing`.
    pub const WHILE_EDITING: UiTextFieldViewMode = UiTextFieldViewMode(1);

    /// `UIKit.UITextField.ViewMode.unlessEditing`.
    pub const UNLESS_EDITING: UiTextFieldViewMode = UiTextFieldViewMode(2);

    /// `UIKit.UITextField.ViewMode.always`.
    pub const ALWAYS: UiTextFieldViewMode = UiTextFieldViewMode(3);
}
