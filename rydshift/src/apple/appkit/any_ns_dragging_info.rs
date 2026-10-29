// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any AppKit.NSDraggingInfo`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSDraggingInfo"))]
pub struct AnyNsDraggingInfo {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsDraggingInfo {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsDraggingInfo {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsDraggingInfo) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSDraggingItem`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSDraggingItem"))]
pub struct NsDraggingItem {
    pub(crate) absent: Absent,
}

impl Clone for NsDraggingItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDraggingItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSDraggingItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDraggingItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDraggingItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsDraggingItem {
    /// `AppKit.NSDraggingItem.init(pasteboardWriter:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(pasteboardWriter:)"))]
    pub fn with_pasteboard_writer(
        platform: Platform,
        pasteboard_writer: &AnyNsPasteboardWriting,
    ) -> NsDraggingItem {
        let _ = pasteboard_writer;
        platform.never()
    }

    /// `AppKit.NSDraggingItem.draggingFrame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "draggingFrame"))]
    pub fn dragging_frame(&self) -> CgRect {
        match self.absent {}
    }

    /// Sets `AppKit.NSDraggingItem.draggingFrame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "draggingFrame", set))]
    pub fn set_dragging_frame(&self, value: CgRect) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDraggingItem.setDraggingFrame(_:contents:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setDraggingFrame(_:contents:)")
    )]
    pub fn set_dragging_frame_contents(&self, frame: CgRect, contents: Option<&NsObject>) {
        let _ = (frame, contents);
        match self.absent {}
    }

    /// `AppKit.NSDraggingItem.imageComponents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "imageComponents"))]
    pub fn image_components(&self) -> Option<Vec<NsDraggingImageComponent>> {
        match self.absent {}
    }
}

/// `AppKit.NSDraggingItemEnumerationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSDraggingItemEnumerationOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsDraggingItemEnumerationOptions(pub usize);

impl std::ops::BitOr for NsDraggingItemEnumerationOptions {
    type Output = NsDraggingItemEnumerationOptions;

    fn bitor(self, other: NsDraggingItemEnumerationOptions) -> NsDraggingItemEnumerationOptions {
        NsDraggingItemEnumerationOptions(self.0 | other.0)
    }
}

impl NsDraggingItemEnumerationOptions {
    /// `AppKit.NSDraggingItemEnumerationOptions.concurrent`.
    pub const CONCURRENT: NsDraggingItemEnumerationOptions = NsDraggingItemEnumerationOptions(1);

    /// `AppKit.NSDraggingItemEnumerationOptions.clearNonenumeratedImages`.
    pub const CLEAR_NONENUMERATED_IMAGES: NsDraggingItemEnumerationOptions =
        NsDraggingItemEnumerationOptions(65536);
}

/// `AppKit.NSDraggingItem.ImageComponentKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSDraggingItem.ImageComponentKey")
)]
pub struct NsDraggingItemImageComponentKey {
    pub(crate) absent: Absent,
}

impl Clone for NsDraggingItemImageComponentKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDraggingItemImageComponentKey {
    /// `AppKit.NSDraggingItem.ImageComponentKey.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> NsDraggingItemImageComponentKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSDraggingItem.ImageComponentKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsDraggingItemImageComponentKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSDraggingItem.ImageComponentKey.icon`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "icon"))]
    pub fn icon(platform: Platform) -> NsDraggingItemImageComponentKey {
        platform.never()
    }

    /// `AppKit.NSDraggingItem.ImageComponentKey.label`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "label"))]
    pub fn label(platform: Platform) -> NsDraggingItemImageComponentKey {
        platform.never()
    }
}

/// `AppKit.NSDraggingSession`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSDraggingSession"))]
pub struct NsDraggingSession {
    pub(crate) absent: Absent,
}

impl Clone for NsDraggingSession {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsDraggingSession {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSDraggingSession`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsDraggingSession> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsDraggingSession) -> bool {
        let _ = other;
        match self.absent {}
    }
}
