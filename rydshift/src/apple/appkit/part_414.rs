// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NspdfImageRep {
    /// `AppKit.NSPDFImageRep.init(data:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(data:)"))]
    pub fn with_data(platform: Platform, pdf_data: &[u8]) -> Option<NspdfImageRep> {
        let _ = pdf_data;
        platform.never()
    }

    /// `AppKit.NSPDFImageRep.pdfRepresentation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pdfRepresentation"))]
    pub fn pdf_representation(&self) -> Vec<u8> {
        match self.absent {}
    }

    /// `AppKit.NSPDFImageRep.bounds`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bounds"))]
    pub fn bounds(&self) -> CgRect {
        match self.absent {}
    }

    /// `AppKit.NSPDFImageRep.currentPage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentPage"))]
    pub fn current_page(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSPDFImageRep.currentPage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentPage", set))]
    pub fn set_current_page(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPDFImageRep.pageCount`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pageCount"))]
    pub fn page_count(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSPDFImageRep.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NspdfImageRep {
        platform.never()
    }

    /// `AppKit.NSPDFImageRep.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NspdfImageRep> {
        let _ = coder;
        platform.never()
    }
}

/// `AppKit.NSPDFInfo`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSPDFInfo"))]
pub struct NspdfInfo {
    pub(crate) absent: Absent,
}

impl Clone for NspdfInfo {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NspdfInfo {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSPDFInfo`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NspdfInfo> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NspdfInfo) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NspdfInfo {
    /// `AppKit.NSPDFInfo.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url"))]
    pub fn url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPDFInfo.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url", set))]
    pub fn set_url(&self, value: Option<&Url>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPDFInfo.isFileExtensionHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFileExtensionHidden"))]
    pub fn is_file_extension_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSPDFInfo.isFileExtensionHidden`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isFileExtensionHidden", set)
    )]
    pub fn set_is_file_extension_hidden(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPDFInfo.tagNames`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tagNames"))]
    pub fn tag_names(&self) -> Vec<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPDFInfo.tagNames`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tagNames", set))]
    pub fn set_tag_names(&self, value: &[&str]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPDFInfo.orientation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "orientation"))]
    pub fn orientation(&self) -> NsPrintInfoPaperOrientation {
        match self.absent {}
    }

    /// Sets `AppKit.NSPDFInfo.orientation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "orientation", set))]
    pub fn set_orientation(&self, value: NsPrintInfoPaperOrientation) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPDFInfo.paperSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paperSize"))]
    pub fn paper_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSPDFInfo.paperSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "paperSize", set))]
    pub fn set_paper_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }
}

impl NspdfInfo {
    /// `AppKit.NSPDFInfo.attributes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributes"))]
    pub fn attributes(&self) -> NsMutableDictionary {
        match self.absent {}
    }

    /// `AppKit.NSPDFInfo.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NspdfInfo> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSPDFInfo.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NspdfInfo {
        platform.never()
    }
}

/// `AppKit.NSPDFPanel`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSPDFPanel", main_actor)
)]
pub struct NspdfPanel {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NspdfPanel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NspdfPanel {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSPDFPanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NspdfPanel> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NspdfPanel) -> bool {
        let _ = other;
        match self.absent {}
    }
}
