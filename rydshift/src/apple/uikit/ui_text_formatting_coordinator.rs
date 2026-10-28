// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `any UIKit.UITextFormattingCoordinatorDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITextFormattingCoordinatorDelegate", main_actor)
)]
pub struct AnyUiTextFormattingCoordinatorDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTextFormattingCoordinatorDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTextFormattingCoordinatorDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTextFormattingCoordinatorDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UITextFormattingViewController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        class = "UIKit.UITextFormattingViewController",
        main_actor,
        available = "iOS 18.0"
    )
)]
pub struct UiTextFormattingViewController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTextFormattingViewController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTextFormattingViewController {
    /// The value as a `UIKit.UIViewController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view_controller(&self) -> UiViewController {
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

    /// The value, where `object` is a `UIKit.UITextFormattingViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTextFormattingViewController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTextFormattingViewController) -> bool {
        let _ = other;
        match self.absent {}
    }
}
