// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPrintOperation {
    /// `AppKit.NSPrintOperation.pdfPanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pdfPanel"))]
    pub fn pdf_panel(&self) -> NspdfPanel {
        match self.absent {}
    }

    /// Sets `AppKit.NSPrintOperation.pdfPanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pdfPanel", set))]
    pub fn set_pdf_panel(&self, value: &NspdfPanel) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPrintOperation.canSpawnSeparateThread`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canSpawnSeparateThread"))]
    pub fn can_spawn_separate_thread(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSPrintOperation.canSpawnSeparateThread`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "canSpawnSeparateThread", set)
    )]
    pub fn set_can_spawn_separate_thread(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPrintOperation.pageOrder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pageOrder"))]
    pub fn page_order(&self) -> NsPrintOperationPageOrder {
        match self.absent {}
    }

    /// Sets `AppKit.NSPrintOperation.pageOrder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pageOrder", set))]
    pub fn set_page_order(&self, value: NsPrintOperationPageOrder) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPrintOperation.run()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "run()"))]
    pub fn run(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSPrintOperation.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// `AppKit.NSPrintOperation.printInfo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "printInfo"))]
    pub fn print_info(&self) -> NsPrintInfo {
        match self.absent {}
    }

    /// Sets `AppKit.NSPrintOperation.printInfo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "printInfo", set))]
    pub fn set_print_info(&self, value: &NsPrintInfo) {
        let _ = value;
        match self.absent {}
    }
}

impl NsPrintOperation {
    /// `AppKit.NSPrintOperation.context`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "context"))]
    pub fn context(&self) -> Option<NsGraphicsContext> {
        match self.absent {}
    }

    /// `AppKit.NSPrintOperation.pageRange`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pageRange"))]
    pub fn page_range(&self) -> NsRange {
        match self.absent {}
    }

    /// `AppKit.NSPrintOperation.currentPage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentPage"))]
    pub fn current_page(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSPrintOperation.createContext()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "createContext()"))]
    pub fn create_context(&self) -> Option<NsGraphicsContext> {
        match self.absent {}
    }

    /// `AppKit.NSPrintOperation.destroyContext()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "destroyContext()"))]
    pub fn destroy_context(&self) {
        match self.absent {}
    }

    /// `AppKit.NSPrintOperation.deliverResult()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "deliverResult()"))]
    pub fn deliver_result(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSPrintOperation.cleanUp()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "cleanUp()"))]
    pub fn clean_up(&self) {
        match self.absent {}
    }

    /// `AppKit.NSPrintOperation.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsPrintOperation {
        main.never()
    }
}

/// `AppKit.NSPrintOperation.PageOrder`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSPrintOperation.PageOrder")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsPrintOperationPageOrder(pub isize);

impl NsPrintOperationPageOrder {
    /// `AppKit.NSPrintOperation.PageOrder.descendingPageOrder`.
    pub const DESCENDING_PAGE_ORDER: NsPrintOperationPageOrder = NsPrintOperationPageOrder(-1);

    /// `AppKit.NSPrintOperation.PageOrder.specialPageOrder`.
    pub const SPECIAL_PAGE_ORDER: NsPrintOperationPageOrder = NsPrintOperationPageOrder(0);

    /// `AppKit.NSPrintOperation.PageOrder.ascendingPageOrder`.
    pub const ASCENDING_PAGE_ORDER: NsPrintOperationPageOrder = NsPrintOperationPageOrder(1);

    /// `AppKit.NSPrintOperation.PageOrder.unknownPageOrder`.
    pub const UNKNOWN_PAGE_ORDER: NsPrintOperationPageOrder = NsPrintOperationPageOrder(2);
}

/// `AppKit.NSPrintOperation.RenderingQuality`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSPrintOperation.RenderingQuality")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsPrintOperationRenderingQuality(pub isize);

impl NsPrintOperationRenderingQuality {
    /// `AppKit.NSPrintOperation.RenderingQuality.best`.
    pub const BEST: NsPrintOperationRenderingQuality = NsPrintOperationRenderingQuality(0);

    /// `AppKit.NSPrintOperation.RenderingQuality.responsive`.
    pub const RESPONSIVE: NsPrintOperationRenderingQuality = NsPrintOperationRenderingQuality(1);
}

/// `AppKit.NSPrintPanel`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSPrintPanel", main_actor)
)]
pub struct NsPrintPanel {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsPrintPanel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsPrintPanel {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSPrintPanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPrintPanel> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPrintPanel) -> bool {
        let _ = other;
        match self.absent {}
    }
}
