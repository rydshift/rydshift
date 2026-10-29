// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiPrintPageRenderer {
    /// `UIKit.UIPrintPageRenderer.addPrintFormatter(_:startingAtPageAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addPrintFormatter(_:startingAtPageAt:)")
    )]
    pub fn add_print_formatter(&self, formatter: &UiPrintFormatter, page_index: isize) {
        let _ = (formatter, page_index);
        match self.absent {}
    }

    /// `UIKit.UIPrintPageRenderer.currentRenderingQuality(forRequested:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "currentRenderingQuality(forRequested:)")
    )]
    pub fn current_rendering_quality(
        &self,
        requested_rendering_quality: UiPrintRenderingQuality,
    ) -> UiPrintRenderingQuality {
        let _ = requested_rendering_quality;
        match self.absent {}
    }

    /// `UIKit.UIPrintPageRenderer.prepare(forDrawingPages:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "prepare(forDrawingPages:)"))]
    pub fn prepare(&self, range: NsRange) {
        let _ = range;
        match self.absent {}
    }

    /// `UIKit.UIPrintPageRenderer.drawPage(at:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawPage(at:in:)"))]
    pub fn draw_page(&self, page_index: isize, printable_rect: CgRect) {
        let _ = (page_index, printable_rect);
        match self.absent {}
    }

    /// `UIKit.UIPrintPageRenderer.drawPrintFormatter(_:forPageAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "drawPrintFormatter(_:forPageAt:)")
    )]
    pub fn draw_print_formatter(&self, print_formatter: &UiPrintFormatter, page_index: isize) {
        let _ = (print_formatter, page_index);
        match self.absent {}
    }

    /// `UIKit.UIPrintPageRenderer.drawHeaderForPage(at:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawHeaderForPage(at:in:)"))]
    pub fn draw_header_for_page(&self, page_index: isize, header_rect: CgRect) {
        let _ = (page_index, header_rect);
        match self.absent {}
    }

    /// `UIKit.UIPrintPageRenderer.drawContentForPage(at:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawContentForPage(at:in:)"))]
    pub fn draw_content_for_page(&self, page_index: isize, content_rect: CgRect) {
        let _ = (page_index, content_rect);
        match self.absent {}
    }

    /// `UIKit.UIPrintPageRenderer.drawFooterForPage(at:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawFooterForPage(at:in:)"))]
    pub fn draw_footer_for_page(&self, page_index: isize, footer_rect: CgRect) {
        let _ = (page_index, footer_rect);
        match self.absent {}
    }

    /// `UIKit.UIPrintPageRenderer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiPrintPageRenderer {
        platform.never()
    }
}

/// `UIKit.UIPrintPaper`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIPrintPaper"))]
pub struct UiPrintPaper {
    pub(crate) absent: Absent,
}

impl Clone for UiPrintPaper {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiPrintPaper {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPrintPaper`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPrintPaper> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPrintPaper) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPrintPaper {
    /// `UIKit.UIPrintPaper.bestPaper(forPageSize:withPapersFrom:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "bestPaper(forPageSize:withPapersFrom:)")
    )]
    pub fn best_paper(
        platform: Platform,
        content_size: CgSize,
        paper_list: &[&UiPrintPaper],
    ) -> UiPrintPaper {
        let _ = (content_size, paper_list);
        platform.never()
    }

    /// `UIKit.UIPrintPaper.paperSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paperSize"))]
    pub fn paper_size(&self) -> CgSize {
        match self.absent {}
    }

    /// `UIKit.UIPrintPaper.printableRect`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "printableRect"))]
    pub fn printable_rect(&self) -> CgRect {
        match self.absent {}
    }

    /// `UIKit.UIPrintPaper.printRect()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "printRect()"))]
    pub fn print_rect(&self) -> CgRect {
        match self.absent {}
    }

    /// `UIKit.UIPrintPaper.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiPrintPaper {
        platform.never()
    }
}

/// `UIKit.UIPrintRenderingQuality`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "UIKit.UIPrintRenderingQuality"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiPrintRenderingQuality(pub isize);

impl UiPrintRenderingQuality {
    /// `UIKit.UIPrintRenderingQuality.best`.
    pub const BEST: UiPrintRenderingQuality = UiPrintRenderingQuality(0);

    /// `UIKit.UIPrintRenderingQuality.responsive`.
    pub const RESPONSIVE: UiPrintRenderingQuality = UiPrintRenderingQuality(1);
}

/// `UIKit.UIPrintServiceExtension`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPrintServiceExtension", main_actor)
)]
pub struct UiPrintServiceExtension {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPrintServiceExtension {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPrintServiceExtension {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPrintServiceExtension`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPrintServiceExtension> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPrintServiceExtension) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPrintServiceExtension {
    /// `UIKit.UIPrintServiceExtension.printerDestinations(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "printerDestinations(for:)"))]
    pub fn printer_destinations(&self, print_info: &UiPrintInfo) -> Vec<UiPrinterDestination> {
        let _ = print_info;
        match self.absent {}
    }

    /// `UIKit.UIPrintServiceExtension.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPrintServiceExtension {
        main.never()
    }
}
