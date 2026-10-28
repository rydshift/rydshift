// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
    rydshift_tool::apple(cases = "AppKit.NSPrintInfo.PaginationMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsPrintInfoPaginationMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fit"))]
    Fit,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "clip"))]
    Clip,
}

/// `AppKit.NSPrintInfo.PaperOrientation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSPrintInfo.PaperOrientation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsPrintInfoPaperOrientation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "portrait"))]
    Portrait,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "landscape"))]
    Landscape,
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
