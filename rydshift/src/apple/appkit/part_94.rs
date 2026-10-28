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
}

/// `AppKit.NSColor.ColorType`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSColor.ColorType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsColorColorType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "componentBased"))]
    ComponentBased,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "pattern"))]
    Pattern,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "catalog"))]
    Catalog,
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
}

/// `AppKit.NSColorPanel`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSColorPanel", main_actor)
)]
pub struct NsColorPanel {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsColorPanel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsColorPanel {
    /// The value as a `AppKit.NSPanel`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_panel(&self) -> NsPanel {
        match self.absent {}
    }

    /// The value as a `AppKit.NSWindow`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_window(&self) -> NsWindow {
        match self.absent {}
    }

    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSColorPanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsColorPanel> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsColorPanel) -> bool {
        let _ = other;
        match self.absent {}
    }
}
