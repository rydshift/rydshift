// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiPrintFormatter {
    /// `UIKit.UIPrintFormatter.pageCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pageCount"))]
    pub fn page_count(&self) -> isize {
        match self.absent {}
    }

    /// `UIKit.UIPrintFormatter.requiresMainThread`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "requiresMainThread"))]
    pub fn requires_main_thread(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIPrintFormatter.rectForPage(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rectForPage(at:)"))]
    pub fn rect_for_page(&self, page_index: isize) -> CgRect {
        let _ = page_index;
        match self.absent {}
    }

    /// `UIKit.UIPrintFormatter.draw(in:forPageAt:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "draw(in:forPageAt:)"))]
    pub fn draw(&self, rect: CgRect, page_index: isize) {
        let _ = (rect, page_index);
        match self.absent {}
    }

    /// `UIKit.UIPrintFormatter.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiPrintFormatter {
        platform.never()
    }
}

/// `UIKit.UIPrintInfo`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPrintInfo", main_actor)
)]
pub struct UiPrintInfo {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPrintInfo {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPrintInfo {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPrintInfo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPrintInfo> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPrintInfo) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPrintInfo {
    /// `UIKit.UIPrintInfo.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiPrintInfo> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIPrintInfo.printInfo()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "printInfo()"))]
    pub fn print_info(main: MainThread) -> UiPrintInfo {
        main.never()
    }

    /// `UIKit.UIPrintInfo.printerID`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "printerID"))]
    pub fn printer_id(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPrintInfo.printerID`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "printerID", set))]
    pub fn set_printer_id(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPrintInfo.jobName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "jobName"))]
    pub fn job_name(&self) -> String {
        match self.absent {}
    }

    /// Sets `UIKit.UIPrintInfo.jobName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "jobName", set))]
    pub fn set_job_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPrintInfo.outputType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "outputType"))]
    pub fn output_type(&self) -> UiPrintInfoOutputType {
        match self.absent {}
    }

    /// Sets `UIKit.UIPrintInfo.outputType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "outputType", set))]
    pub fn set_output_type(&self, value: UiPrintInfoOutputType) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPrintInfo.orientation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "orientation"))]
    pub fn orientation(&self) -> UiPrintInfoOrientation {
        match self.absent {}
    }

    /// Sets `UIKit.UIPrintInfo.orientation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "orientation", set))]
    pub fn set_orientation(&self, value: UiPrintInfoOrientation) {
        let _ = value;
        match self.absent {}
    }
}

impl UiPrintInfo {
    /// `UIKit.UIPrintInfo.duplex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "duplex"))]
    pub fn duplex(&self) -> UiPrintInfoDuplex {
        match self.absent {}
    }

    /// Sets `UIKit.UIPrintInfo.duplex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "duplex", set))]
    pub fn set_duplex(&self, value: UiPrintInfoDuplex) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPrintInfo.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `UIKit.UIPrintInfo.Duplex`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIPrintInfo.Duplex"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiPrintInfoDuplex {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "longEdge"))]
    LongEdge,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "shortEdge"))]
    ShortEdge,
}

/// `UIKit.UIPrintInfo.Orientation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIPrintInfo.Orientation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiPrintInfoOrientation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "portrait"))]
    Portrait,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "landscape"))]
    Landscape,
}

/// `UIKit.UIPrintInfo.OutputType`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIPrintInfo.OutputType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiPrintInfoOutputType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "general"))]
    General,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "photo"))]
    Photo,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "grayscale"))]
    Grayscale,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "photoGrayscale"))]
    PhotoGrayscale,
}
