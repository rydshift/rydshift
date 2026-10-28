// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIPrintRenderingQuality`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIPrintRenderingQuality")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiPrintRenderingQuality {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "best"))]
    Best,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "responsive"))]
    Responsive,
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

/// `UIKit.UIPrinter`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "UIKit.UIPrinter", main_actor))]
pub struct UiPrinter {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPrinter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPrinter {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPrinter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPrinter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPrinter) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPrinter {
    /// `UIKit.UIPrinter.init(url:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(url:)"))]
    pub fn with_url(main: MainThread, url: &Url) -> UiPrinter {
        let _ = url;
        main.never()
    }

    /// `UIKit.UIPrinter.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url"))]
    pub fn url(&self) -> Url {
        match self.absent {}
    }

    /// `UIKit.UIPrinter.displayName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayName"))]
    pub fn display_name(&self) -> String {
        match self.absent {}
    }

    /// `UIKit.UIPrinter.displayLocation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "displayLocation"))]
    pub fn display_location(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UIPrinter.supportedJobTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "supportedJobTypes"))]
    pub fn supported_job_types(&self) -> UiPrinterJobTypes {
        match self.absent {}
    }

    /// `UIKit.UIPrinter.makeAndModel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "makeAndModel"))]
    pub fn make_and_model(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UIPrinter.supportsColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "supportsColor"))]
    pub fn supports_color(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIPrinter.supportsDuplex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "supportsDuplex"))]
    pub fn supports_duplex(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIPrinter.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPrinter {
        main.never()
    }
}

/// `UIKit.UIPrinter.CutterBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIPrinter.CutterBehavior")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiPrinterCutterBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "noCut"))]
    NoCut,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "printerDefault"))]
    PrinterDefault,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cutAfterEachPage"))]
    CutAfterEachPage,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cutAfterEachCopy"))]
    CutAfterEachCopy,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cutAfterEachJob"))]
    CutAfterEachJob,
}

/// `UIKit.UIPrinterDestination`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPrinterDestination", main_actor)
)]
pub struct UiPrinterDestination {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPrinterDestination {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPrinterDestination {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPrinterDestination`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPrinterDestination> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPrinterDestination) -> bool {
        let _ = other;
        match self.absent {}
    }
}
