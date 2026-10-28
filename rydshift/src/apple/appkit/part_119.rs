// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDockTile {
    /// `AppKit.NSDockTile.size`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "size"))]
    pub fn size(&self) -> CgSize {
        match self.absent {}
    }

    /// `AppKit.NSDockTile.contentView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentView"))]
    pub fn content_view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDockTile.contentView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentView", set))]
    pub fn set_content_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDockTile.display()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "display()"))]
    pub fn display(&self) {
        match self.absent {}
    }

    /// `AppKit.NSDockTile.showsApplicationBadge`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "showsApplicationBadge"))]
    pub fn shows_application_badge(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSDockTile.showsApplicationBadge`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "showsApplicationBadge", set)
    )]
    pub fn set_shows_application_badge(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDockTile.badgeLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "badgeLabel"))]
    pub fn badge_label(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDockTile.badgeLabel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "badgeLabel", set))]
    pub fn set_badge_label(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDockTile.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsDockTile {
        platform.never()
    }
}

/// `AppKit.NSDocument`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSDocument", main_actor)
)]
pub struct NsDocument {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsDocument {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsDocument {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSDocument`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDocument> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDocument) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsDocument {
    /// `AppKit.NSDocument.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsDocument {
        main.never()
    }

    /// `AppKit.NSDocument.init(type:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(type:)", throws))]
    pub fn with_type(main: MainThread, type_name: &str) -> Result<NsDocument, Error> {
        let _ = type_name;
        main.never()
    }

    /// `AppKit.NSDocument.canConcurrentlyReadDocuments(ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "canConcurrentlyReadDocuments(ofType:)")
    )]
    pub fn can_concurrently_read_documents(main: MainThread, type_name: &str) -> bool {
        let _ = type_name;
        main.never()
    }

    /// `AppKit.NSDocument.init(contentsOf:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(contentsOf:ofType:)", throws)
    )]
    pub fn with_contents_of_of_type(
        main: MainThread,
        url: &Url,
        type_name: &str,
    ) -> Result<NsDocument, Error> {
        let _ = (url, type_name);
        main.never()
    }

    /// `AppKit.NSDocument.init(for:withContentsOf:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(for:withContentsOf:ofType:)", throws)
    )]
    pub fn with_for_with_contents_of_of_type(
        main: MainThread,
        url_or_nil: Option<&Url>,
        contents_url: &Url,
        type_name: &str,
    ) -> Result<NsDocument, Error> {
        let _ = (url_or_nil, contents_url, type_name);
        main.never()
    }

    /// `AppKit.NSDocument.fileType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileType"))]
    pub fn file_type(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDocument.fileType`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileType", set))]
    pub fn set_file_type(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDocument.fileURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileURL"))]
    pub fn file_url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// Sets `AppKit.NSDocument.fileURL`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileURL", set))]
    pub fn set_file_url(&self, value: Option<&Url>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDocument.fileModificationDate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fileModificationDate"))]
    pub fn file_modification_date(&self) -> Option<Date> {
        match self.absent {}
    }
}
