// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPrintPanel {
    /// `AppKit.NSPrintPanel.accessoryControllers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessoryControllers"))]
    pub fn accessory_controllers(&self) -> Vec<NsViewController> {
        match self.absent {}
    }

    /// `AppKit.NSPrintPanel.options`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "options"))]
    pub fn options(&self) -> NsPrintPanelOptions {
        match self.absent {}
    }

    /// Sets `AppKit.NSPrintPanel.options`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "options", set))]
    pub fn set_options(&self, value: NsPrintPanelOptions) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPrintPanel.setDefaultButtonTitle(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setDefaultButtonTitle(_:)"))]
    pub fn set_default_button_title(&self, default_button_title: Option<&str>) {
        let _ = default_button_title;
        match self.absent {}
    }

    /// `AppKit.NSPrintPanel.defaultButtonTitle()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "defaultButtonTitle()"))]
    pub fn default_button_title(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSPrintPanel.jobStyleHint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "jobStyleHint"))]
    pub fn job_style_hint(&self) -> Option<NsPrintPanelJobStyleHint> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPrintPanel.jobStyleHint`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "jobStyleHint", set))]
    pub fn set_job_style_hint(&self, value: Option<&NsPrintPanelJobStyleHint>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPrintPanel.runModal(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "runModal(with:)"))]
    pub fn run_modal_with(&self, print_info: &NsPrintInfo) -> isize {
        let _ = print_info;
        match self.absent {}
    }

    /// `AppKit.NSPrintPanel.runModal()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "runModal()"))]
    pub fn run_modal(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSPrintPanel.printInfo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "printInfo"))]
    pub fn print_info(&self) -> NsPrintInfo {
        match self.absent {}
    }
}

impl NsPrintPanel {
    /// `AppKit.NSPrintPanel.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsPrintPanel {
        main.never()
    }
}

/// `any AppKit.NSPrintPanelAccessorizing`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSPrintPanelAccessorizing")
)]
pub struct AnyNsPrintPanelAccessorizing {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsPrintPanelAccessorizing {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsPrintPanelAccessorizing {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsPrintPanelAccessorizing) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSPrintPanel.AccessorySummaryKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSPrintPanel.AccessorySummaryKey")
)]
pub struct NsPrintPanelAccessorySummaryKey {
    pub(crate) absent: Absent,
}

impl Clone for NsPrintPanelAccessorySummaryKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPrintPanelAccessorySummaryKey {
    /// `AppKit.NSPrintPanel.AccessorySummaryKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: &str) -> NsPrintPanelAccessorySummaryKey {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSPrintPanel.AccessorySummaryKey.itemName`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "itemName", main_actor)
    )]
    pub fn item_name(main: MainThread) -> NsPrintPanelAccessorySummaryKey {
        main.never()
    }

    /// `AppKit.NSPrintPanel.AccessorySummaryKey.itemDescription`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "itemDescription", main_actor)
    )]
    pub fn item_description(main: MainThread) -> NsPrintPanelAccessorySummaryKey {
        main.never()
    }
}

/// `AppKit.NSPrintPanel.JobStyleHint`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSPrintPanel.JobStyleHint")
)]
pub struct NsPrintPanelJobStyleHint {
    pub(crate) absent: Absent,
}

impl Clone for NsPrintPanelJobStyleHint {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPrintPanelJobStyleHint {
    /// `AppKit.NSPrintPanel.JobStyleHint.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: &str) -> NsPrintPanelJobStyleHint {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSPrintPanel.JobStyleHint.photo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "photo", main_actor))]
    pub fn photo(main: MainThread) -> NsPrintPanelJobStyleHint {
        main.never()
    }

    /// `AppKit.NSPrintPanel.JobStyleHint.allPresets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "allPresets", main_actor)
    )]
    pub fn all_presets(main: MainThread) -> NsPrintPanelJobStyleHint {
        main.never()
    }

    /// `AppKit.NSPrintPanel.JobStyleHint.noPresets`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "noPresets", main_actor)
    )]
    pub fn no_presets(main: MainThread) -> NsPrintPanelJobStyleHint {
        main.never()
    }
}

/// `AppKit.NSPrintPanel.Options`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSPrintPanel.Options", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsPrintPanelOptions(pub usize);

impl std::ops::BitOr for NsPrintPanelOptions {
    type Output = NsPrintPanelOptions;

    fn bitor(self, other: NsPrintPanelOptions) -> NsPrintPanelOptions {
        NsPrintPanelOptions(self.0 | other.0)
    }
}
