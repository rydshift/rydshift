// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiDocumentInteractionController {
    /// `UIKit.UIDocumentInteractionController.presentOptionsMenu(from:in:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentOptionsMenu(from:in:animated:)")
    )]
    pub fn present_options_menu_from_in_animated(
        &self,
        rect: CgRect,
        view: &UiView,
        animated: bool,
    ) -> bool {
        let _ = (rect, view, animated);
        match self.absent {}
    }

    /// `UIKit.UIDocumentInteractionController.presentOptionsMenu(from:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentOptionsMenu(from:animated:)")
    )]
    pub fn present_options_menu_from_animated(
        &self,
        item: &UiBarButtonItem,
        animated: bool,
    ) -> bool {
        let _ = (item, animated);
        match self.absent {}
    }

    /// `UIKit.UIDocumentInteractionController.presentPreview(animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "presentPreview(animated:)"))]
    pub fn present_preview(&self, animated: bool) -> bool {
        let _ = animated;
        match self.absent {}
    }

    /// `UIKit.UIDocumentInteractionController.presentOpenInMenu(from:in:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentOpenInMenu(from:in:animated:)")
    )]
    pub fn present_open_in_menu_from_in_animated(
        &self,
        rect: CgRect,
        view: &UiView,
        animated: bool,
    ) -> bool {
        let _ = (rect, view, animated);
        match self.absent {}
    }

    /// `UIKit.UIDocumentInteractionController.presentOpenInMenu(from:animated:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "presentOpenInMenu(from:animated:)")
    )]
    pub fn present_open_in_menu_from_animated(
        &self,
        item: &UiBarButtonItem,
        animated: bool,
    ) -> bool {
        let _ = (item, animated);
        match self.absent {}
    }

    /// `UIKit.UIDocumentInteractionController.dismissPreview(animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dismissPreview(animated:)"))]
    pub fn dismiss_preview(&self, animated: bool) {
        let _ = animated;
        match self.absent {}
    }

    /// `UIKit.UIDocumentInteractionController.dismissMenu(animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dismissMenu(animated:)"))]
    pub fn dismiss_menu(&self, animated: bool) {
        let _ = animated;
        match self.absent {}
    }

    /// `UIKit.UIDocumentInteractionController.gestureRecognizers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "gestureRecognizers"))]
    pub fn gesture_recognizers(&self) -> Vec<UiGestureRecognizer> {
        match self.absent {}
    }

    /// `UIKit.UIDocumentInteractionController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiDocumentInteractionController {
        main.never()
    }
}

/// `any UIKit.UIDocumentInteractionControllerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIDocumentInteractionControllerDelegate")
)]
pub struct AnyUiDocumentInteractionControllerDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyUiDocumentInteractionControllerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyUiDocumentInteractionControllerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiDocumentInteractionControllerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiDocumentInteractionControllerDelegate {
    /// An object that conforms to `UIKit.UIDocumentInteractionControllerDelegate` by `value`'s impl of `UiDocumentInteractionControllerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiDocumentInteractionControllerDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiDocumentInteractionControllerDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIDocumentInteractionControllerDelegate`, which a type conforms to through an adapter: `AnyUiDocumentInteractionControllerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIDocumentInteractionControllerDelegate")
)]
pub trait UiDocumentInteractionControllerDelegate: Sized + 'static {
    /// `UIKit.UIDocumentInteractionControllerDelegate.documentInteractionControllerViewControllerForPreview(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "documentInteractionControllerViewControllerForPreview(_:)"
        )
    )]
    fn document_interaction_controller_view_controller_for_preview(
        &self,
        main: MainThread,
        controller: UiDocumentInteractionController,
    ) -> UiViewController {
        let _ = controller;
        main.never()
    }
}

/// `any UIKit.UIDocumentPickerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIDocumentPickerDelegate", main_actor)
)]
pub struct AnyUiDocumentPickerDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiDocumentPickerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiDocumentPickerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiDocumentPickerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiDocumentPickerDelegate {
    /// An object that conforms to `UIKit.UIDocumentPickerDelegate` by `value`'s impl of `UiDocumentPickerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiDocumentPickerDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiDocumentPickerDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIDocumentPickerDelegate`, which a type conforms to through an adapter: `AnyUiDocumentPickerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIDocumentPickerDelegate")
)]
pub trait UiDocumentPickerDelegate: Sized + 'static {
    /// `UIKit.UIDocumentPickerDelegate.documentPicker(_:didPickDocumentsAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "documentPicker(_:didPickDocumentsAt:)")
    )]
    fn document_picker(
        &self,
        main: MainThread,
        controller: UiDocumentPickerViewController,
        urls: Vec<Url>,
    ) {
        let _ = (controller, urls);
        main.never()
    }

    /// `UIKit.UIDocumentPickerDelegate.documentPickerWasCancelled(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "documentPickerWasCancelled(_:)")
    )]
    fn document_picker_was_cancelled(
        &self,
        main: MainThread,
        controller: UiDocumentPickerViewController,
    ) {
        let _ = controller;
        main.never()
    }
}
