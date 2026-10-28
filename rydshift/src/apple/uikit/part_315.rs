// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTextField {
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
        rydshift_tool::apple(static_property = "textDidBeginEditingNotification")
    )]
    pub fn text_did_begin_editing_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UITextField.textDidEndEditingNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textDidEndEditingNotification")
    )]
    pub fn text_did_end_editing_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UITextField.textDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "textDidChangeNotification")
    )]
    pub fn text_did_change_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `UIKit.UITextField.didEndEditingReasonUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didEndEditingReasonUserInfoKey")
    )]
    pub fn did_end_editing_reason_user_info_key(main: MainThread) -> String {
        main.never()
    }

    /// `UIKit.UITextField.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame: CgRect) -> UiTextField {
        let _ = frame;
        main.never()
    }

    /// `UIKit.UITextField.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiTextField> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UITextField.init(frame:primaryAction:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:primaryAction:)"))]
    pub fn with_frame_primary_action(
        main: MainThread,
        frame: CgRect,
        primary_action: Option<&UiAction>,
    ) -> UiTextField {
        let _ = (frame, primary_action);
        main.never()
    }
}

impl UiTextField {
    /// `UIKit.UITextField.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTextField {
        main.never()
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

impl UiTextFormattingCoordinator {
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
}
