// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPasteboard {
    /// `AppKit.NSPasteboard.types(filterableTo:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "types(filterableTo:)"))]
    pub fn types_filterable_to(
        platform: Platform,
        type_: &NsPasteboardPasteboardType,
    ) -> Vec<NsPasteboardPasteboardType> {
        let _ = type_;
        platform.never()
    }

    /// `AppKit.NSPasteboard.init(byFilteringFile:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(byFilteringFile:)"))]
    pub fn with_by_filtering_file(platform: Platform, filename: &str) -> NsPasteboard {
        let _ = filename;
        platform.never()
    }

    /// `AppKit.NSPasteboard.init(byFilteringData:ofType:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(byFilteringData:ofType:)"))]
    pub fn with_by_filtering_data_of_type(
        platform: Platform,
        data: &[u8],
        type_: &NsPasteboardPasteboardType,
    ) -> NsPasteboard {
        let _ = (data, type_);
        platform.never()
    }

    /// `AppKit.NSPasteboard.init(byFilteringTypesIn:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(byFilteringTypesIn:)"))]
    pub fn with_by_filtering_types_in(platform: Platform, pboard: &NsPasteboard) -> NsPasteboard {
        let _ = pboard;
        platform.never()
    }

    /// `AppKit.NSPasteboard.writeFileContents(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "writeFileContents(_:)"))]
    pub fn write_file_contents(&self, filename: &str) -> bool {
        let _ = filename;
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.readFileContentsType(_:toFile:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "readFileContentsType(_:toFile:)")
    )]
    pub fn read_file_contents_type(
        &self,
        type_: Option<&NsPasteboardPasteboardType>,
        filename: &str,
    ) -> Option<String> {
        let _ = (type_, filename);
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.write(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "write(_:)"))]
    pub fn write(&self, wrapper: &FileWrapper) -> bool {
        let _ = wrapper;
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.readFileWrapper()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "readFileWrapper()"))]
    pub fn read_file_wrapper(&self) -> Option<FileWrapper> {
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsPasteboard {
        platform.never()
    }
}

/// `AppKit.NSPasteboard.ContentsOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSPasteboard.ContentsOptions")
)]
pub struct NsPasteboardContentsOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsPasteboardContentsOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPasteboardContentsOptions {
    /// `AppKit.NSPasteboard.ContentsOptions.currentHostOnly`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "currentHostOnly"))]
    pub fn current_host_only(platform: Platform) -> NsPasteboardContentsOptions {
        platform.never()
    }
}

/// `AppKit.NSPasteboardItem`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSPasteboardItem"))]
pub struct NsPasteboardItem {
    pub(crate) absent: Absent,
}

impl Clone for NsPasteboardItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPasteboardItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSPasteboardItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPasteboardItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPasteboardItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsPasteboardItem {
    /// `AppKit.NSPasteboardItem.types`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "types"))]
    pub fn types(&self) -> Vec<NsPasteboardPasteboardType> {
        match self.absent {}
    }

    /// `AppKit.NSPasteboardItem.availableType(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "availableType(from:)"))]
    pub fn available_type(
        &self,
        types: &[&NsPasteboardPasteboardType],
    ) -> Option<NsPasteboardPasteboardType> {
        let _ = types;
        match self.absent {}
    }

    /// `AppKit.NSPasteboardItem.setData(_:forType:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setData(_:forType:)"))]
    pub fn set_data(&self, data: &[u8], type_: &NsPasteboardPasteboardType) -> bool {
        let _ = (data, type_);
        match self.absent {}
    }

    /// `AppKit.NSPasteboardItem.setString(_:forType:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setString(_:forType:)"))]
    pub fn set_string(&self, string: &str, type_: &NsPasteboardPasteboardType) -> bool {
        let _ = (string, type_);
        match self.absent {}
    }

    /// `AppKit.NSPasteboardItem.setPropertyList(_:forType:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setPropertyList(_:forType:)"))]
    pub fn set_property_list(
        &self,
        property_list: &NsObject,
        type_: &NsPasteboardPasteboardType,
    ) -> bool {
        let _ = (property_list, type_);
        match self.absent {}
    }

    /// `AppKit.NSPasteboardItem.data(forType:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "data(forType:)"))]
    pub fn data(&self, type_: &NsPasteboardPasteboardType) -> Option<Vec<u8>> {
        let _ = type_;
        match self.absent {}
    }

    /// `AppKit.NSPasteboardItem.string(forType:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(forType:)"))]
    pub fn string(&self, type_: &NsPasteboardPasteboardType) -> Option<String> {
        let _ = type_;
        match self.absent {}
    }

    /// `AppKit.NSPasteboardItem.init(pasteboardPropertyList:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(pasteboardPropertyList:ofType:)")
    )]
    pub fn with_pasteboard_property_list_of_type(
        platform: Platform,
        property_list: &NsObject,
        type_: &NsPasteboardPasteboardType,
    ) -> Option<NsPasteboardItem> {
        let _ = (property_list, type_);
        platform.never()
    }

    /// `AppKit.NSPasteboardItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsPasteboardItem {
        platform.never()
    }
}

/// `AppKit.NSPasteboard.Name`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "AppKit.NSPasteboard.Name"))]
pub struct NsPasteboardName {
    pub(crate) absent: Absent,
}

impl Clone for NsPasteboardName {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
