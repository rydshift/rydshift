// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsColor {
    /// `AppKit.NSColor.readingOptions(forType:pasteboard:)`.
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

    /// `AppKit.NSColor.writableTypes(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "writableTypes(for:)"))]
    pub fn writable_types(&self, pasteboard: &NsPasteboard) -> Vec<NsPasteboardPasteboardType> {
        let _ = pasteboard;
        match self.absent {}
    }

    /// `AppKit.NSColor.writingOptions(forType:pasteboard:)`.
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

    /// `AppKit.NSColor.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSColor.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}

/// `any AppKit.NSColorChanging`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSColorChanging"))]
pub struct AnyNsColorChanging {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsColorChanging {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsColorChanging {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsColorChanging) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSColor.ColorType`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSColor.ColorType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsColorColorType(pub isize);

impl NsColorColorType {
    /// `AppKit.NSColor.ColorType.componentBased`.
    pub const COMPONENT_BASED: NsColorColorType = NsColorColorType(0);

    /// `AppKit.NSColor.ColorType.pattern`.
    pub const PATTERN: NsColorColorType = NsColorColorType(1);

    /// `AppKit.NSColor.ColorType.catalog`.
    pub const CATALOG: NsColorColorType = NsColorColorType(2);
}

/// `AppKit.NSColorList`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSColorList"))]
pub struct NsColorList {
    pub(crate) absent: Absent,
}

impl Clone for NsColorList {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsColorList {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSColorList`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsColorList> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsColorList) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsColorList {
    /// `AppKit.NSColorList.availableColorLists`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "availableColorLists")
    )]
    pub fn available_color_lists(platform: Platform) -> Vec<NsColorList> {
        platform.never()
    }

    /// `AppKit.NSColorList.isEditable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditable"))]
    pub fn is_editable(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSColorList.write(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "write(to:)", throws))]
    pub fn write(&self, url: Option<&Url>) -> Result<(), Error> {
        let _ = url;
        match self.absent {}
    }

    /// `AppKit.NSColorList.removeFile()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeFile()"))]
    pub fn remove_file(&self) {
        match self.absent {}
    }

    /// `AppKit.NSColorList.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsColorList> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSColorList.didChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "didChangeNotification")
    )]
    pub fn did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSColorList.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsColorList {
        platform.never()
    }

    /// `AppKit.NSColorList.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }

    /// `AppKit.NSColorList.supportsSecureCoding`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "supportsSecureCoding")
    )]
    pub fn supports_secure_coding(platform: Platform) -> bool {
        platform.never()
    }
}
