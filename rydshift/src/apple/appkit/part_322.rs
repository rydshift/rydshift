// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPrintPanelOptions {
    /// `AppKit.NSPrintPanel.Options.showsCopies`.
    pub const SHOWS_COPIES: NsPrintPanelOptions = NsPrintPanelOptions(1);

    /// `AppKit.NSPrintPanel.Options.showsPageRange`.
    pub const SHOWS_PAGE_RANGE: NsPrintPanelOptions = NsPrintPanelOptions(2);

    /// `AppKit.NSPrintPanel.Options.showsPaperSize`.
    pub const SHOWS_PAPER_SIZE: NsPrintPanelOptions = NsPrintPanelOptions(4);

    /// `AppKit.NSPrintPanel.Options.showsOrientation`.
    pub const SHOWS_ORIENTATION: NsPrintPanelOptions = NsPrintPanelOptions(8);

    /// `AppKit.NSPrintPanel.Options.showsScaling`.
    pub const SHOWS_SCALING: NsPrintPanelOptions = NsPrintPanelOptions(16);

    /// `AppKit.NSPrintPanel.Options.showsPrintSelection`.
    pub const SHOWS_PRINT_SELECTION: NsPrintPanelOptions = NsPrintPanelOptions(32);

    /// `AppKit.NSPrintPanel.Options.showsPageSetupAccessory`.
    pub const SHOWS_PAGE_SETUP_ACCESSORY: NsPrintPanelOptions = NsPrintPanelOptions(256);

    /// `AppKit.NSPrintPanel.Options.showsPreview`.
    pub const SHOWS_PREVIEW: NsPrintPanelOptions = NsPrintPanelOptions(131072);
}

/// `AppKit.NSPrintPanel.Result`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSPrintPanel.Result"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsPrintPanelResult(pub isize);

impl NsPrintPanelResult {
    /// `AppKit.NSPrintPanel.Result.cancelled`.
    pub const CANCELLED: NsPrintPanelResult = NsPrintPanelResult(0);

    /// `AppKit.NSPrintPanel.Result.printed`.
    pub const PRINTED: NsPrintPanelResult = NsPrintPanelResult(1);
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

impl NsPrinter {
    /// `AppKit.NSPrinter.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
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
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSPrinter.TableStatus"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsPrinterTableStatus(pub usize);

impl NsPrinterTableStatus {
    /// `AppKit.NSPrinter.TableStatus.ok`.
    pub const OK: NsPrinterTableStatus = NsPrinterTableStatus(0);

    /// `AppKit.NSPrinter.TableStatus.notFound`.
    pub const NOT_FOUND: NsPrinterTableStatus = NsPrinterTableStatus(1);

    /// `AppKit.NSPrinter.TableStatus.error`.
    pub const ERROR: NsPrinterTableStatus = NsPrinterTableStatus(2);
}

/// `AppKit.NSPrinter.TypeName`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSPrinter.TypeName")
)]
pub struct NsPrinterTypeName {
    pub(crate) absent: Absent,
}

impl Clone for NsPrinterTypeName {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
