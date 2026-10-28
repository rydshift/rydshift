// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsColor {
    /// `AppKit.NSColor.linearExposure`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "linearExposure", available = "macOS 26.0")
    )]
    pub fn linear_exposure(&self, since: SinceMacos26_0) -> f64 {
        let _ = since;
        match self.absent {}
    }

    /// `AppKit.NSColor.init(from:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(from:)"))]
    pub fn with_from(platform: Platform, paste_board: &NsPasteboard) -> Option<NsColor> {
        let _ = paste_board;
        platform.never()
    }

    /// `AppKit.NSColor.write(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "write(to:)"))]
    pub fn write(&self, paste_board: &NsPasteboard) {
        let _ = paste_board;
        match self.absent {}
    }

    /// `AppKit.NSColor.drawSwatch(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawSwatch(in:)"))]
    pub fn draw_swatch(&self, rect: CgRect) {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSColor.init(cgColor:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(cgColor:)"))]
    pub fn with_cg_color(platform: Platform, cg_color: &CgColor) -> Option<NsColor> {
        let _ = cg_color;
        platform.never()
    }

    /// `AppKit.NSColor.cgColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "cgColor"))]
    pub fn cg_color(&self) -> CgColor {
        match self.absent {}
    }

    /// `AppKit.NSColor.init(pasteboardPropertyList:ofType:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(pasteboardPropertyList:ofType:)")
    )]
    pub fn with_pasteboard_property_list_of_type(
        platform: Platform,
        property_list: &NsObject,
        type_: &NsPasteboardPasteboardType,
    ) -> Option<NsColor> {
        let _ = (property_list, type_);
        platform.never()
    }

    /// `AppKit.NSColor.systemColorsDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "systemColorsDidChangeNotification")
    )]
    pub fn system_colors_did_change_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSColor.accessibilityName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessibilityName"))]
    pub fn accessibility_name(&self) -> String {
        match self.absent {}
    }

    /// `AppKit.NSColor.readableTypes(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "readableTypes(for:)"))]
    pub fn readable_types(
        platform: Platform,
        pasteboard: &NsPasteboard,
    ) -> Vec<NsPasteboardPasteboardType> {
        let _ = pasteboard;
        platform.never()
    }
}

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
