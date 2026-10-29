// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiPrintInteractionController {
    /// `UIKit.UIPrintInteractionController.showsPaperSelectionForLoadedPapers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsPaperSelectionForLoadedPapers")
    )]
    pub fn shows_paper_selection_for_loaded_papers(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIPrintInteractionController.showsPaperSelectionForLoadedPapers`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsPaperSelectionForLoadedPapers", set)
    )]
    pub fn set_shows_paper_selection_for_loaded_papers(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPrintInteractionController.showsPaperOrientation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsPaperOrientation"))]
    pub fn shows_paper_orientation(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIPrintInteractionController.showsPaperOrientation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsPaperOrientation", set)
    )]
    pub fn set_shows_paper_orientation(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPrintInteractionController.printPaper`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "printPaper"))]
    pub fn print_paper(&self) -> Option<UiPrintPaper> {
        match self.absent {}
    }

    /// `UIKit.UIPrintInteractionController.printPageRenderer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "printPageRenderer"))]
    pub fn print_page_renderer(&self) -> Option<UiPrintPageRenderer> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPrintInteractionController.printPageRenderer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "printPageRenderer", set))]
    pub fn set_print_page_renderer(&self, value: Option<&UiPrintPageRenderer>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPrintInteractionController.printFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "printFormatter"))]
    pub fn print_formatter(&self) -> Option<UiPrintFormatter> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPrintInteractionController.printFormatter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "printFormatter", set))]
    pub fn set_print_formatter(&self, value: Option<&UiPrintFormatter>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPrintInteractionController.dismiss(animated:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dismiss(animated:)"))]
    pub fn dismiss(&self, animated: bool) {
        let _ = animated;
        match self.absent {}
    }
}

impl UiPrintInteractionController {
    /// `UIKit.UIPrintInteractionController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPrintInteractionController {
        main.never()
    }
}

/// `any UIKit.UIPrintInteractionControllerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIPrintInteractionControllerDelegate", main_actor)
)]
pub struct AnyUiPrintInteractionControllerDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiPrintInteractionControllerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiPrintInteractionControllerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiPrintInteractionControllerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiPrintInteractionControllerDelegate {
    /// An object that conforms to `UIKit.UIPrintInteractionControllerDelegate` by `value`'s impl of `UiPrintInteractionControllerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiPrintInteractionControllerDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiPrintInteractionControllerDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIPrintInteractionControllerDelegate`, which a type conforms to through an adapter: `AnyUiPrintInteractionControllerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIPrintInteractionControllerDelegate")
)]
pub trait UiPrintInteractionControllerDelegate: Sized + 'static {
    optional_requirement!("printInteractionController(_:choosePaper:)" fn print_interaction_controller(&self, main: MainThread, print_interaction_controller: UiPrintInteractionController, paper_list: Vec<UiPrintPaper>) -> UiPrintPaper);
    optional_requirement!("printInteractionControllerDidDismissPrinterOptions(_:)" fn print_interaction_controller_did_dismiss_printer_options(&self, main: MainThread, print_interaction_controller: UiPrintInteractionController));
    optional_requirement!("printInteractionControllerDidFinishJob(_:)" fn print_interaction_controller_did_finish_job(&self, main: MainThread, print_interaction_controller: UiPrintInteractionController));
    optional_requirement!("printInteractionControllerDidPresentPrinterOptions(_:)" fn print_interaction_controller_did_present_printer_options(&self, main: MainThread, print_interaction_controller: UiPrintInteractionController));
    optional_requirement!("printInteractionControllerParentViewController(_:)" fn print_interaction_controller_parent_view_controller(&self, main: MainThread, print_interaction_controller: UiPrintInteractionController) -> Option<UiViewController>);
    optional_requirement!("printInteractionControllerWillDismissPrinterOptions(_:)" fn print_interaction_controller_will_dismiss_printer_options(&self, main: MainThread, print_interaction_controller: UiPrintInteractionController));
    optional_requirement!("printInteractionControllerWillPresentPrinterOptions(_:)" fn print_interaction_controller_will_present_printer_options(&self, main: MainThread, print_interaction_controller: UiPrintInteractionController));
    optional_requirement!("printInteractionControllerWillStartJob(_:)" fn print_interaction_controller_will_start_job(&self, main: MainThread, print_interaction_controller: UiPrintInteractionController));
}

/// `UIKit.UIPrintPageRenderer`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIPrintPageRenderer"))]
pub struct UiPrintPageRenderer {
    pub(crate) absent: Absent,
}

impl Clone for UiPrintPageRenderer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiPrintPageRenderer {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPrintPageRenderer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPrintPageRenderer> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPrintPageRenderer) -> bool {
        let _ = other;
        match self.absent {}
    }
}
