// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIPrintInteractionController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPrintInteractionController", main_actor)
)]
pub struct UiPrintInteractionController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPrintInteractionController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPrintInteractionController {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPrintInteractionController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPrintInteractionController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPrintInteractionController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPrintInteractionController {
    /// `UIKit.UIPrintInteractionController.isPrintingAvailable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "isPrintingAvailable")
    )]
    pub fn is_printing_available(main: MainThread) -> bool {
        main.never()
    }

    /// `UIKit.UIPrintInteractionController.canPrint(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "canPrint(_:)"))]
    pub fn can_print_url(main: MainThread, url: &Url) -> bool {
        let _ = url;
        main.never()
    }

    /// `UIKit.UIPrintInteractionController.canPrint(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "canPrint(_:)"))]
    pub fn can_print_u8(main: MainThread, data: &[u8]) -> bool {
        let _ = data;
        main.never()
    }

    /// `UIKit.UIPrintInteractionController.shared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shared"))]
    pub fn shared(main: MainThread) -> UiPrintInteractionController {
        main.never()
    }

    /// `UIKit.UIPrintInteractionController.printInfo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "printInfo"))]
    pub fn print_info(&self) -> Option<UiPrintInfo> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPrintInteractionController.printInfo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "printInfo", set))]
    pub fn set_print_info(&self, value: Option<&UiPrintInfo>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPrintInteractionController.showsNumberOfCopies`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsNumberOfCopies"))]
    pub fn shows_number_of_copies(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIPrintInteractionController.showsNumberOfCopies`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsNumberOfCopies", set))]
    pub fn set_shows_number_of_copies(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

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
}

impl UiPrintInteractionController {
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

    /// `UIKit.UIPrintInteractionController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPrintInteractionController {
        main.never()
    }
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
