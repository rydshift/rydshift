// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPathControlItem {
    /// `AppKit.NSPathControlItem.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSPathControlItem.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPathControlItem.attributedTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedTitle"))]
    pub fn attributed_title(&self) -> NsAttributedString {
        match self.absent {}
    }

    /// Sets `AppKit.NSPathControlItem.attributedTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedTitle", set))]
    pub fn set_attributed_title(&self, value: &NsAttributedString) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPathControlItem.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPathControlItem.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPathControlItem.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url"))]
    pub fn url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `AppKit.NSPathControlItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsPathControlItem {
        platform.never()
    }
}

/// `AppKit.NSPathControl.Style`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSPathControl.Style"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsPathControlStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "standard"))]
    Standard,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "popUp"))]
    PopUp,
}

/// `AppKit.NSPersistentDocument`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSPersistentDocument", main_actor)
)]
pub struct NsPersistentDocument {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsPersistentDocument {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsPersistentDocument {
    /// The value as a `AppKit.NSDocument`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_document(&self) -> NsDocument {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSPersistentDocument`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPersistentDocument> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPersistentDocument) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsPersistentDocument {
    /// `AppKit.NSPersistentDocument.persistentStoreType(forFileType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "persistentStoreType(forFileType:)")
    )]
    pub fn persistent_store_type(&self, file_type: &str) -> String {
        let _ = file_type;
        match self.absent {}
    }

    /// `AppKit.NSPersistentDocument.write(to:ofType:for:originalContentsURL:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "write(to:ofType:for:originalContentsURL:)", throws)
    )]
    pub fn write(
        &self,
        absolute_url: &Url,
        type_name: &str,
        save_operation: NsDocumentSaveOperationType,
        absolute_original_contents_url: Option<&Url>,
    ) -> Result<(), Error> {
        let _ = (
            absolute_url,
            type_name,
            save_operation,
            absolute_original_contents_url,
        );
        match self.absent {}
    }

    /// `AppKit.NSPersistentDocument.read(from:ofType:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "read(from:ofType:)", throws))]
    pub fn read(&self, absolute_url: &Url, type_name: &str) -> Result<(), Error> {
        let _ = (absolute_url, type_name);
        match self.absent {}
    }

    /// `AppKit.NSPersistentDocument.revert(toContentsOf:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "revert(toContentsOf:ofType:)", throws)
    )]
    pub fn revert(&self, in_absolute_url: &Url, in_type_name: &str) -> Result<(), Error> {
        let _ = (in_absolute_url, in_type_name);
        match self.absent {}
    }

    /// `AppKit.NSPersistentDocument.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsPersistentDocument {
        main.never()
    }

    /// `AppKit.NSPersistentDocument.init(type:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(type:)", throws))]
    pub fn with_type(main: MainThread, type_name: &str) -> Result<NsPersistentDocument, Error> {
        let _ = type_name;
        main.never()
    }

    /// `AppKit.NSPersistentDocument.init(contentsOf:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(contentsOf:ofType:)", throws)
    )]
    pub fn with_contents_of_of_type(
        main: MainThread,
        url: &Url,
        type_name: &str,
    ) -> Result<NsPersistentDocument, Error> {
        let _ = (url, type_name);
        main.never()
    }

    /// `AppKit.NSPersistentDocument.init(for:withContentsOf:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(for:withContentsOf:ofType:)", throws)
    )]
    pub fn with_for_with_contents_of_of_type(
        main: MainThread,
        url_or_nil: Option<&Url>,
        contents_url: &Url,
        type_name: &str,
    ) -> Result<NsPersistentDocument, Error> {
        let _ = (url_or_nil, contents_url, type_name);
        main.never()
    }
}
