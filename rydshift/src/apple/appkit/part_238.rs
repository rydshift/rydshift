// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPrintPanelOptions {
    /// `AppKit.NSPrintPanel.Options.showsCopies`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "showsCopies", main_actor)
    )]
    pub fn shows_copies(main: MainThread) -> NsPrintPanelOptions {
        main.never()
    }

    /// `AppKit.NSPrintPanel.Options.showsPageRange`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "showsPageRange", main_actor)
    )]
    pub fn shows_page_range(main: MainThread) -> NsPrintPanelOptions {
        main.never()
    }

    /// `AppKit.NSPrintPanel.Options.showsPaperSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "showsPaperSize", main_actor)
    )]
    pub fn shows_paper_size(main: MainThread) -> NsPrintPanelOptions {
        main.never()
    }

    /// `AppKit.NSPrintPanel.Options.showsOrientation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "showsOrientation", main_actor)
    )]
    pub fn shows_orientation(main: MainThread) -> NsPrintPanelOptions {
        main.never()
    }

    /// `AppKit.NSPrintPanel.Options.showsScaling`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "showsScaling", main_actor)
    )]
    pub fn shows_scaling(main: MainThread) -> NsPrintPanelOptions {
        main.never()
    }

    /// `AppKit.NSPrintPanel.Options.showsPrintSelection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "showsPrintSelection", main_actor)
    )]
    pub fn shows_print_selection(main: MainThread) -> NsPrintPanelOptions {
        main.never()
    }

    /// `AppKit.NSPrintPanel.Options.showsPageSetupAccessory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "showsPageSetupAccessory", main_actor)
    )]
    pub fn shows_page_setup_accessory(main: MainThread) -> NsPrintPanelOptions {
        main.never()
    }

    /// `AppKit.NSPrintPanel.Options.showsPreview`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "showsPreview", main_actor)
    )]
    pub fn shows_preview(main: MainThread) -> NsPrintPanelOptions {
        main.never()
    }
}

/// `AppKit.NSPrintPanel.Result`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSPrintPanel.Result"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsPrintPanelResult {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cancelled"))]
    Cancelled,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "printed"))]
    Printed,
}

/// `AppKit.NSPrinter`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSPrinter"))]
pub struct NsPrinter {
    pub(crate) absent: Absent,
}

impl Clone for NsPrinter {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPrinter {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSPrinter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPrinter> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPrinter) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsPrinter {
    /// `AppKit.NSPrinter.printerNames`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "printerNames"))]
    pub fn printer_names(platform: Platform) -> Vec<String> {
        platform.never()
    }

    /// `AppKit.NSPrinter.printerTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "printerTypes"))]
    pub fn printer_types(platform: Platform) -> Vec<NsPrinterTypeName> {
        platform.never()
    }

    /// `AppKit.NSPrinter.init(name:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(name:)"))]
    pub fn with_name(platform: Platform, name: &str) -> Option<NsPrinter> {
        let _ = name;
        platform.never()
    }

    /// `AppKit.NSPrinter.init(type:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(type:)"))]
    pub fn with_type(platform: Platform, type_: &NsPrinterTypeName) -> Option<NsPrinter> {
        let _ = type_;
        platform.never()
    }

    /// `AppKit.NSPrinter.name`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "name"))]
    pub fn name(&self) -> String {
        match self.absent {}
    }

    /// `AppKit.NSPrinter.type`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "type"))]
    pub fn type_(&self) -> NsPrinterTypeName {
        match self.absent {}
    }

    /// `AppKit.NSPrinter.languageLevel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "languageLevel"))]
    pub fn language_level(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSPrinter.pageSize(forPaper:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "pageSize(forPaper:)"))]
    pub fn page_size(&self, paper_name: &NsPrinterPaperName) -> CgSize {
        let _ = paper_name;
        match self.absent {}
    }

    /// `AppKit.NSPrinter.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsPrinter> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSPrinter.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsPrinter {
        platform.never()
    }
}

/// `AppKit.NSPrinter.PaperName`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSPrinter.PaperName")
)]
pub struct NsPrinterPaperName {
    pub(crate) absent: Absent,
}

impl Clone for NsPrinterPaperName {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPrinterPaperName {
    /// `AppKit.NSPrinter.PaperName.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsPrinterPaperName {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSPrinter.PaperName.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsPrinterPaperName {
        let _ = raw_value;
        platform.never()
    }
}

/// `AppKit.NSPrinter.TableStatus`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSPrinter.TableStatus"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsPrinterTableStatus {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "ok"))]
    Ok,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "notFound"))]
    NotFound,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "error"))]
    Error,
}
