// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
