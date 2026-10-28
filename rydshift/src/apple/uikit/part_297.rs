// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiPrinterPickerController {
    /// `UIKit.UIPrinterPickerController.init(initiallySelectedPrinter:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(initiallySelectedPrinter:)")
    )]
    pub fn with_initially_selected_printer(
        main: MainThread,
        printer: Option<&UiPrinter>,
    ) -> UiPrinterPickerController {
        let _ = printer;
        main.never()
    }

    /// `UIKit.UIPrinterPickerController.selectedPrinter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedPrinter"))]
    pub fn selected_printer(&self) -> Option<UiPrinter> {
        match self.absent {}
    }

    /// `UIKit.UIPrinterPickerController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiPrinterPickerControllerDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPrinterPickerController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiPrinterPickerControllerDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPrinterPickerController.dismiss(animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dismiss(animated:)"))]
    pub fn dismiss(&self, animated: bool) {
        let _ = animated;
        match self.absent {}
    }

    /// `UIKit.UIPrinterPickerController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPrinterPickerController {
        main.never()
    }
}

/// `any UIKit.UIPrinterPickerControllerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIPrinterPickerControllerDelegate", main_actor)
)]
pub struct AnyUiPrinterPickerControllerDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiPrinterPickerControllerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiPrinterPickerControllerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiPrinterPickerControllerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiPrinterPickerControllerDelegate {
    /// An object that conforms to `UIKit.UIPrinterPickerControllerDelegate` by `value`'s impl of `UiPrinterPickerControllerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiPrinterPickerControllerDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiPrinterPickerControllerDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIPrinterPickerControllerDelegate`, which a type conforms to through an adapter: `AnyUiPrinterPickerControllerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIPrinterPickerControllerDelegate")
)]
pub trait UiPrinterPickerControllerDelegate: Sized + 'static {
    optional_requirement!("printerPickerController(_:shouldShow:)" fn printer_picker_controller(&self, main: MainThread, printer_picker_controller: UiPrinterPickerController, printer: UiPrinter) -> bool);
    optional_requirement!("printerPickerControllerDidDismiss(_:)" fn printer_picker_controller_did_dismiss(&self, main: MainThread, printer_picker_controller: UiPrinterPickerController));
    optional_requirement!("printerPickerControllerDidPresent(_:)" fn printer_picker_controller_did_present(&self, main: MainThread, printer_picker_controller: UiPrinterPickerController));
    optional_requirement!("printerPickerControllerDidSelectPrinter(_:)" fn printer_picker_controller_did_select_printer(&self, main: MainThread, printer_picker_controller: UiPrinterPickerController));
    optional_requirement!("printerPickerControllerParentViewController(_:)" fn printer_picker_controller_parent_view_controller(&self, main: MainThread, printer_picker_controller: UiPrinterPickerController) -> Option<UiViewController>);
    optional_requirement!("printerPickerControllerWillDismiss(_:)" fn printer_picker_controller_will_dismiss(&self, main: MainThread, printer_picker_controller: UiPrinterPickerController));
    optional_requirement!("printerPickerControllerWillPresent(_:)" fn printer_picker_controller_will_present(&self, main: MainThread, printer_picker_controller: UiPrinterPickerController));
}

/// `UIKit.UIProgressView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIProgressView", main_actor)
)]
pub struct UiProgressView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiProgressView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiProgressView {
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

    /// The value, where `object` is a `UIKit.UIProgressView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiProgressView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiProgressView) -> bool {
        let _ = other;
        match self.absent {}
    }
}
