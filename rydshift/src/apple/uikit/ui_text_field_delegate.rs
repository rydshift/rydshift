// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl UiTextFormattingCoordinator {
    /// `UIKit.UITextFormattingCoordinator.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiTextFormattingCoordinatorDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UITextFormattingCoordinator.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiTextFormattingCoordinatorDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UITextFormattingCoordinator.isFontPanelVisible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "isFontPanelVisible"))]
    pub fn is_font_panel_visible(main: MainThread) -> bool {
        main.never()
    }

    /// `UIKit.UITextFormattingCoordinator.init(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(for:)"))]
    pub fn with_for(main: MainThread, window_scene: &UiWindowScene) -> UiTextFormattingCoordinator {
        let _ = window_scene;
        main.never()
    }

    /// `UIKit.UITextFormattingCoordinator.init(windowScene:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(windowScene:)"))]
    pub fn with_window_scene(
        main: MainThread,
        window_scene: &UiWindowScene,
    ) -> UiTextFormattingCoordinator {
        let _ = window_scene;
        main.never()
    }

    /// `UIKit.UITextFormattingCoordinator.toggleFontPanel(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "toggleFontPanel(_:)"))]
    pub fn toggle_font_panel(main: MainThread, sender: &NsObject) {
        let _ = sender;
        main.never()
    }

    /// `UIKit.UITextFormattingCoordinator.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTextFormattingCoordinator {
        main.never()
    }

    /// `UIKit.UITextFormattingCoordinator.fontPickerViewControllerDidCancel(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "fontPickerViewControllerDidCancel(_:)")
    )]
    pub fn font_picker_view_controller_did_cancel(
        &self,
        view_controller: &UiFontPickerViewController,
    ) {
        let _ = view_controller;
        match self.absent {}
    }

    /// `UIKit.UITextFormattingCoordinator.fontPickerViewControllerDidPickFont(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "fontPickerViewControllerDidPickFont(_:)")
    )]
    pub fn font_picker_view_controller_did_pick_font(
        &self,
        view_controller: &UiFontPickerViewController,
    ) {
        let _ = view_controller;
        match self.absent {}
    }
}
