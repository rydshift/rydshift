// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPrintInfoAttributeKey {
    /// `AppKit.NSPrintInfo.AttributeKey.reversePageOrder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "reversePageOrder"))]
    pub fn reverse_page_order(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.jobDisposition`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "jobDisposition"))]
    pub fn job_disposition(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.pagesAcross`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "pagesAcross"))]
    pub fn pages_across(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.pagesDown`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "pagesDown"))]
    pub fn pages_down(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.time`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "time"))]
    pub fn time(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.detailedErrorReporting`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "detailedErrorReporting")
    )]
    pub fn detailed_error_reporting(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.faxNumber`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "faxNumber"))]
    pub fn fax_number(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.printerName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "printerName"))]
    pub fn printer_name(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.selectionOnly`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "selectionOnly"))]
    pub fn selection_only(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.jobSavingURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "jobSavingURL"))]
    pub fn job_saving_url(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }
}

impl NsPrintInfoAttributeKey {
    /// `AppKit.NSPrintInfo.AttributeKey.jobSavingFileNameExtensionHidden`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "jobSavingFileNameExtensionHidden")
    )]
    pub fn job_saving_file_name_extension_hidden(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.AttributeKey.headerAndFooter`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "headerAndFooter"))]
    pub fn header_and_footer(platform: Platform) -> NsPrintInfoAttributeKey {
        platform.never()
    }
}

/// `AppKit.NSPrintInfo.JobDisposition`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSPrintInfo.JobDisposition")
)]
pub struct NsPrintInfoJobDisposition {
    pub(crate) absent: Absent,
}

impl Clone for NsPrintInfoJobDisposition {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPrintInfoJobDisposition {
    /// `AppKit.NSPrintInfo.JobDisposition.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsPrintInfoJobDisposition {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSPrintInfo.JobDisposition.spool`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "spool"))]
    pub fn spool(platform: Platform) -> NsPrintInfoJobDisposition {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.JobDisposition.preview`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "preview"))]
    pub fn preview(platform: Platform) -> NsPrintInfoJobDisposition {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.JobDisposition.save`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "save"))]
    pub fn save(platform: Platform) -> NsPrintInfoJobDisposition {
        platform.never()
    }

    /// `AppKit.NSPrintInfo.JobDisposition.cancel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "cancel"))]
    pub fn cancel(platform: Platform) -> NsPrintInfoJobDisposition {
        platform.never()
    }
}

/// `AppKit.NSPrintInfo.PaginationMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSPrintInfo.PaginationMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsPrintInfoPaginationMode(pub usize);

impl NsPrintInfoPaginationMode {
    /// `AppKit.NSPrintInfo.PaginationMode.automatic`.
    pub const AUTOMATIC: NsPrintInfoPaginationMode = NsPrintInfoPaginationMode(0);

    /// `AppKit.NSPrintInfo.PaginationMode.fit`.
    pub const FIT: NsPrintInfoPaginationMode = NsPrintInfoPaginationMode(1);

    /// `AppKit.NSPrintInfo.PaginationMode.clip`.
    pub const CLIP: NsPrintInfoPaginationMode = NsPrintInfoPaginationMode(2);
}

/// `AppKit.NSPrintInfo.PaperOrientation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSPrintInfo.PaperOrientation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsPrintInfoPaperOrientation(pub isize);

impl NsPrintInfoPaperOrientation {
    /// `AppKit.NSPrintInfo.PaperOrientation.portrait`.
    pub const PORTRAIT: NsPrintInfoPaperOrientation = NsPrintInfoPaperOrientation(0);

    /// `AppKit.NSPrintInfo.PaperOrientation.landscape`.
    pub const LANDSCAPE: NsPrintInfoPaperOrientation = NsPrintInfoPaperOrientation(1);
}

/// `AppKit.NSPrintOperation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSPrintOperation", main_actor)
)]
pub struct NsPrintOperation {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsPrintOperation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsPrintOperation {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSPrintOperation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPrintOperation> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPrintOperation) -> bool {
        let _ = other;
        match self.absent {}
    }
}
