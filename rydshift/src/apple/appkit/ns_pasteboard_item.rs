// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `AppKit.NSPasteboardItem.setDataProvider(_:forTypes:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setDataProvider(_:forTypes:)")
    )]
    pub fn set_data_provider(
        &self,
        data_provider: &AnyNsPasteboardItemDataProvider,
        types: &[&NsPasteboardPasteboardType],
    ) -> bool {
        let _ = (data_provider, types);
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

impl NsPasteboardItem {
    /// `AppKit.NSPasteboardItem.readableTypes(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "readableTypes(for:)"))]
    pub fn readable_types(
        platform: Platform,
        pasteboard: &NsPasteboard,
    ) -> Vec<NsPasteboardPasteboardType> {
        let _ = pasteboard;
        platform.never()
    }

    /// `AppKit.NSPasteboardItem.readingOptions(forType:pasteboard:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "readingOptions(forType:pasteboard:)")
    )]
    pub fn reading_options(
        platform: Platform,
        type_: &NsPasteboardPasteboardType,
        pasteboard: &NsPasteboard,
    ) -> NsPasteboardReadingOptions {
        let _ = (type_, pasteboard);
        platform.never()
    }

    /// `AppKit.NSPasteboardItem.writableTypes(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "writableTypes(for:)"))]
    pub fn writable_types(&self, pasteboard: &NsPasteboard) -> Vec<NsPasteboardPasteboardType> {
        let _ = pasteboard;
        match self.absent {}
    }

    /// `AppKit.NSPasteboardItem.writingOptions(forType:pasteboard:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "writingOptions(forType:pasteboard:)")
    )]
    pub fn writing_options(
        &self,
        type_: &NsPasteboardPasteboardType,
        pasteboard: &NsPasteboard,
    ) -> NsPasteboardWritingOptions {
        let _ = (type_, pasteboard);
        match self.absent {}
    }
}

/// `any AppKit.NSPasteboardItemDataProvider`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSPasteboardItemDataProvider")
)]
pub struct AnyNsPasteboardItemDataProvider {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsPasteboardItemDataProvider {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsPasteboardItemDataProvider {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsPasteboardItemDataProvider) -> bool {
        let _ = other;
        match self.absent {}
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
