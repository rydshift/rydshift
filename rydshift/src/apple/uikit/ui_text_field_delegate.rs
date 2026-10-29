// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UITextFieldDelegate`, which a type conforms to through an adapter: `AnyUiTextFieldDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "UIKit.UITextFieldDelegate"))]
pub trait UiTextFieldDelegate: Sized + 'static {
    /// `UIKit.UITextFieldDelegate.textFieldDidBeginEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textFieldDidBeginEditing(_:)")
    )]
    fn text_field_did_begin_editing(&self, main: MainThread, text_field: UiTextField) {
        let _ = text_field;
        main.never()
    }

    /// `UIKit.UITextFieldDelegate.textFieldDidChangeSelection(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textFieldDidChangeSelection(_:)")
    )]
    fn text_field_did_change_selection(&self, main: MainThread, text_field: UiTextField) {
        let _ = text_field;
        main.never()
    }

    /// `UIKit.UITextFieldDelegate.textFieldDidEndEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textFieldDidEndEditing(_:)")
    )]
    fn text_field_did_end_editing(&self, main: MainThread, text_field: UiTextField) {
        let _ = text_field;
        main.never()
    }

    /// `UIKit.UITextFieldDelegate.textFieldDidEndEditing(_:reason:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textFieldDidEndEditing(_:reason:)")
    )]
    fn text_field_did_end_editing_reason(
        &self,
        main: MainThread,
        text_field: UiTextField,
        reason: UiTextFieldDidEndEditingReason,
    ) {
        let _ = (text_field, reason);
        main.never()
    }

    /// `UIKit.UITextFieldDelegate.textFieldShouldBeginEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textFieldShouldBeginEditing(_:)")
    )]
    fn text_field_should_begin_editing(&self, main: MainThread, text_field: UiTextField) -> bool {
        let _ = text_field;
        main.never()
    }

    /// `UIKit.UITextFieldDelegate.textFieldShouldClear(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textFieldShouldClear(_:)")
    )]
    fn text_field_should_clear(&self, main: MainThread, text_field: UiTextField) -> bool {
        let _ = text_field;
        main.never()
    }

    /// `UIKit.UITextFieldDelegate.textFieldShouldEndEditing(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textFieldShouldEndEditing(_:)")
    )]
    fn text_field_should_end_editing(&self, main: MainThread, text_field: UiTextField) -> bool {
        let _ = text_field;
        main.never()
    }

    /// `UIKit.UITextFieldDelegate.textFieldShouldReturn(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textFieldShouldReturn(_:)")
    )]
    fn text_field_should_return(&self, main: MainThread, text_field: UiTextField) -> bool {
        let _ = text_field;
        main.never()
    }

    /// `UIKit.UITextFieldDelegate.textField(_:willDismissEditMenuWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textField(_:willDismissEditMenuWith:)")
    )]
    fn text_field_will_dismiss_edit_menu_with(
        &self,
        main: MainThread,
        text_field: UiTextField,
        animator: AnyUiEditMenuInteractionAnimating,
    ) {
        let _ = (text_field, animator);
        main.never()
    }

    /// `UIKit.UITextFieldDelegate.textField(_:willPresentEditMenuWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "textField(_:willPresentEditMenuWith:)")
    )]
    fn text_field_will_present_edit_menu_with(
        &self,
        main: MainThread,
        text_field: UiTextField,
        animator: AnyUiEditMenuInteractionAnimating,
    ) {
        let _ = (text_field, animator);
        main.never()
    }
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
