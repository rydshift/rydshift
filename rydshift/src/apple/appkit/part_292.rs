// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPasteboard {
    /// `AppKit.NSPasteboard.index(of:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "index(of:)"))]
    pub fn index_(&self, pasteboard_item: &NsPasteboardItem) -> isize {
        let _ = pasteboard_item;
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.canReadItem(withDataConformingToTypes:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "canReadItem(withDataConformingToTypes:)")
    )]
    pub fn can_read_item(&self, types: &[&str]) -> bool {
        let _ = types;
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.declareTypes(_:owner:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "declareTypes(_:owner:)"))]
    pub fn declare_types(
        &self,
        new_types: &[&NsPasteboardPasteboardType],
        new_owner: Option<&NsObject>,
    ) -> isize {
        let _ = (new_types, new_owner);
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.addTypes(_:owner:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addTypes(_:owner:)"))]
    pub fn add_types(
        &self,
        new_types: &[&NsPasteboardPasteboardType],
        new_owner: Option<&NsObject>,
    ) -> isize {
        let _ = (new_types, new_owner);
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.types`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "types"))]
    pub fn types(&self) -> Option<Vec<NsPasteboardPasteboardType>> {
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.availableType(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "availableType(from:)"))]
    pub fn available_type(
        &self,
        types: &[&NsPasteboardPasteboardType],
    ) -> Option<NsPasteboardPasteboardType> {
        let _ = types;
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.setData(_:forType:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setData(_:forType:)"))]
    pub fn set_data(&self, data: Option<&[u8]>, data_type: &NsPasteboardPasteboardType) -> bool {
        let _ = (data, data_type);
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.setPropertyList(_:forType:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setPropertyList(_:forType:)"))]
    pub fn set_property_list(
        &self,
        plist: &NsObject,
        data_type: &NsPasteboardPasteboardType,
    ) -> bool {
        let _ = (plist, data_type);
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.setString(_:forType:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setString(_:forType:)"))]
    pub fn set_string(&self, string: &str, data_type: &NsPasteboardPasteboardType) -> bool {
        let _ = (string, data_type);
        match self.absent {}
    }

    /// `AppKit.NSPasteboard.data(forType:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "data(forType:)"))]
    pub fn data(&self, data_type: &NsPasteboardPasteboardType) -> Option<Vec<u8>> {
        let _ = data_type;
        match self.absent {}
    }
}

impl NsPasteboard {
    /// `AppKit.NSPasteboard.string(forType:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "string(forType:)"))]
    pub fn string(&self, data_type: &NsPasteboardPasteboardType) -> Option<String> {
        let _ = data_type;
        match self.absent {}
    }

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
    rydshift_tool::apple(raw = "AppKit.NSPasteboard.ContentsOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsPasteboardContentsOptions(pub usize);

impl std::ops::BitOr for NsPasteboardContentsOptions {
    type Output = NsPasteboardContentsOptions;

    fn bitor(self, other: NsPasteboardContentsOptions) -> NsPasteboardContentsOptions {
        NsPasteboardContentsOptions(self.0 | other.0)
    }
}

impl NsPasteboardContentsOptions {
    /// `AppKit.NSPasteboard.ContentsOptions.currentHostOnly`.
    pub const CURRENT_HOST_ONLY: NsPasteboardContentsOptions = NsPasteboardContentsOptions(1);
}
