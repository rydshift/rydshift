// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIPrintInteractionControllerDelegate`, which a type conforms to through an adapter: `AnyUiPrintInteractionControllerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIPrintInteractionControllerDelegate")
)]
pub trait UiPrintInteractionControllerDelegate: Sized + 'static {
    /// `UIKit.UIPrintInteractionControllerDelegate.printInteractionController(_:choosePaper:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "printInteractionController(_:choosePaper:)")
    )]
    fn print_interaction_controller(
        &self,
        main: MainThread,
        print_interaction_controller: UiPrintInteractionController,
        paper_list: Vec<UiPrintPaper>,
    ) -> UiPrintPaper {
        let _ = (print_interaction_controller, paper_list);
        main.never()
    }

    /// `UIKit.UIPrintInteractionControllerDelegate.printInteractionControllerDidDismissPrinterOptions(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "printInteractionControllerDidDismissPrinterOptions(_:)"
        )
    )]
    fn print_interaction_controller_did_dismiss_printer_options(
        &self,
        main: MainThread,
        print_interaction_controller: UiPrintInteractionController,
    ) {
        let _ = print_interaction_controller;
        main.never()
    }

    /// `UIKit.UIPrintInteractionControllerDelegate.printInteractionControllerDidFinishJob(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "printInteractionControllerDidFinishJob(_:)")
    )]
    fn print_interaction_controller_did_finish_job(
        &self,
        main: MainThread,
        print_interaction_controller: UiPrintInteractionController,
    ) {
        let _ = print_interaction_controller;
        main.never()
    }

    /// `UIKit.UIPrintInteractionControllerDelegate.printInteractionControllerDidPresentPrinterOptions(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "printInteractionControllerDidPresentPrinterOptions(_:)"
        )
    )]
    fn print_interaction_controller_did_present_printer_options(
        &self,
        main: MainThread,
        print_interaction_controller: UiPrintInteractionController,
    ) {
        let _ = print_interaction_controller;
        main.never()
    }

    /// `UIKit.UIPrintInteractionControllerDelegate.printInteractionControllerParentViewController(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "printInteractionControllerParentViewController(_:)")
    )]
    fn print_interaction_controller_parent_view_controller(
        &self,
        main: MainThread,
        print_interaction_controller: UiPrintInteractionController,
    ) -> Option<UiViewController> {
        let _ = print_interaction_controller;
        main.never()
    }

    /// `UIKit.UIPrintInteractionControllerDelegate.printInteractionControllerWillDismissPrinterOptions(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "printInteractionControllerWillDismissPrinterOptions(_:)"
        )
    )]
    fn print_interaction_controller_will_dismiss_printer_options(
        &self,
        main: MainThread,
        print_interaction_controller: UiPrintInteractionController,
    ) {
        let _ = print_interaction_controller;
        main.never()
    }

    /// `UIKit.UIPrintInteractionControllerDelegate.printInteractionControllerWillPresentPrinterOptions(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "printInteractionControllerWillPresentPrinterOptions(_:)"
        )
    )]
    fn print_interaction_controller_will_present_printer_options(
        &self,
        main: MainThread,
        print_interaction_controller: UiPrintInteractionController,
    ) {
        let _ = print_interaction_controller;
        main.never()
    }

    /// `UIKit.UIPrintInteractionControllerDelegate.printInteractionControllerWillStartJob(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "printInteractionControllerWillStartJob(_:)")
    )]
    fn print_interaction_controller_will_start_job(
        &self,
        main: MainThread,
        print_interaction_controller: UiPrintInteractionController,
    ) {
        let _ = print_interaction_controller;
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

impl UiPrintPageRenderer {
    /// `UIKit.UIPrintPageRenderer.headerHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "headerHeight"))]
    pub fn header_height(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIPrintPageRenderer.headerHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "headerHeight", set))]
    pub fn set_header_height(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPrintPageRenderer.footerHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "footerHeight"))]
    pub fn footer_height(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIPrintPageRenderer.footerHeight`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "footerHeight", set))]
    pub fn set_footer_height(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPrintPageRenderer.paperRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paperRect"))]
    pub fn paper_rect(&self) -> CgRect {
        match self.absent {}
    }

    /// `UIKit.UIPrintPageRenderer.printableRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "printableRect"))]
    pub fn printable_rect(&self) -> CgRect {
        match self.absent {}
    }

    /// `UIKit.UIPrintPageRenderer.numberOfPages`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "numberOfPages"))]
    pub fn number_of_pages(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UIPrintPageRenderer.printFormatters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "printFormatters"))]
    pub fn print_formatters(&self) -> Option<Vec<UiPrintFormatter>> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPrintPageRenderer.printFormatters`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "printFormatters", set))]
    pub fn set_print_formatters(&self, value: Option<&[&UiPrintFormatter]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPrintPageRenderer.printFormattersForPage(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "printFormattersForPage(at:)"))]
    pub fn print_formatters_for_page(&self, page_index: isize) -> Option<Vec<UiPrintFormatter>> {
        let _ = page_index;
        match self.absent {}
    }
}
