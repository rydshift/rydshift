// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NspdfPanel {
    /// `AppKit.NSPDFPanel.accessoryController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessoryController"))]
    pub fn accessory_controller(&self) -> Option<NsViewController> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPDFPanel.accessoryController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessoryController", set))]
    pub fn set_accessory_controller(&self, value: Option<&NsViewController>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPDFPanel.options`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "options"))]
    pub fn options(&self) -> NspdfPanelOptions {
        match self.absent {}
    }

    /// Sets `AppKit.NSPDFPanel.options`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "options", set))]
    pub fn set_options(&self, value: &NspdfPanelOptions) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPDFPanel.defaultFileName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "defaultFileName"))]
    pub fn default_file_name(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSPDFPanel.defaultFileName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "defaultFileName", set))]
    pub fn set_default_file_name(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPDFPanel.beginSheet(with:modalFor:completionHandler:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "beginSheet(with:modalFor:completionHandler:)",
            callback = "main"
        )
    )]
    pub fn begin_sheet(
        &self,
        pdf_info: &NspdfInfo,
        doc_window: Option<&NsWindow>,
        completion_handler: Box<dyn FnMut(isize)>,
    ) {
        let _ = (pdf_info, doc_window, completion_handler);
        match self.absent {}
    }

    /// `AppKit.NSPDFPanel.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NspdfPanel {
        main.never()
    }
}

/// `AppKit.NSPDFPanel.Options`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSPDFPanel.Options")
)]
pub struct NspdfPanelOptions {
    pub(crate) absent: Absent,
}

impl Clone for NspdfPanelOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NspdfPanelOptions {
    /// `AppKit.NSPDFPanel.Options.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: isize) -> NspdfPanelOptions {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSPDFPanel.Options.showsPaperSize`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "showsPaperSize", main_actor)
    )]
    pub fn shows_paper_size(main: MainThread) -> NspdfPanelOptions {
        main.never()
    }

    /// `AppKit.NSPDFPanel.Options.showsOrientation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "showsOrientation", main_actor)
    )]
    pub fn shows_orientation(main: MainThread) -> NspdfPanelOptions {
        main.never()
    }

    /// `AppKit.NSPDFPanel.Options.requestsParentDirectory`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "requestsParentDirectory", main_actor)
    )]
    pub fn requests_parent_directory(main: MainThread) -> NspdfPanelOptions {
        main.never()
    }
}

/// `AppKit.NSPICTImageRep`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSPICTImageRep"))]
pub struct NspictImageRep {
    pub(crate) absent: Absent,
}

impl Clone for NspictImageRep {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NspictImageRep {
    /// The value as a `AppKit.NSImageRep`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_image_rep(&self) -> NsImageRep {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSPICTImageRep`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NspictImageRep> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NspictImageRep) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NspictImageRep {
    /// `AppKit.NSPICTImageRep.init(data:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(data:)"))]
    pub fn with_data(platform: Platform, pict_data: &[u8]) -> Option<NspictImageRep> {
        let _ = pict_data;
        platform.never()
    }

    /// `AppKit.NSPICTImageRep.pictRepresentation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pictRepresentation"))]
    pub fn pict_representation(&self) -> Vec<u8> {
        match self.absent {}
    }

    /// `AppKit.NSPICTImageRep.boundingBox`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "boundingBox"))]
    pub fn bounding_box(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSPICTImageRep.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NspictImageRep {
        platform.never()
    }

    /// `AppKit.NSPICTImageRep.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NspictImageRep> {
        let _ = coder;
        platform.never()
    }
}

impl CgRect {
    /// `CoreFoundation.CGRect.fill(using:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "fill(using:)", module = "AppKit")
    )]
    pub fn fill(&self, platform: Platform, operation: NsCompositingOperation) {
        let _ = operation;
        platform.never()
    }

    /// `CoreFoundation.CGRect.frame(withWidth:using:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "frame(withWidth:using:)", module = "AppKit")
    )]
    pub fn frame(&self, platform: Platform, width: f64, operation: NsCompositingOperation) {
        let _ = (width, operation);
        platform.never()
    }

    /// `CoreFoundation.CGRect.clip()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "clip()", module = "AppKit"))]
    pub fn clip(&self, platform: Platform) {
        platform.never()
    }
}
