// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPasteboardReadingOptions {
    /// `AppKit.NSPasteboard.ReadingOptions.asData`.
    pub const AS_DATA: NsPasteboardReadingOptions = NsPasteboardReadingOptions(0);

    /// `AppKit.NSPasteboard.ReadingOptions.asString`.
    pub const AS_STRING: NsPasteboardReadingOptions = NsPasteboardReadingOptions(1);

    /// `AppKit.NSPasteboard.ReadingOptions.asPropertyList`.
    pub const AS_PROPERTY_LIST: NsPasteboardReadingOptions = NsPasteboardReadingOptions(2);

    /// `AppKit.NSPasteboard.ReadingOptions.asKeyedArchive`.
    pub const AS_KEYED_ARCHIVE: NsPasteboardReadingOptions = NsPasteboardReadingOptions(4);
}

/// `any AppKit.NSPasteboardTypeOwner`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSPasteboardTypeOwner")
)]
pub struct AnyNsPasteboardTypeOwner {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsPasteboardTypeOwner {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsPasteboardTypeOwner {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsPasteboardTypeOwner) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any AppKit.NSPasteboardWriting`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSPasteboardWriting")
)]
pub struct AnyNsPasteboardWriting {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsPasteboardWriting {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsPasteboardWriting {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsPasteboardWriting) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `AppKit.NSPasteboard.WritingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSPasteboard.WritingOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsPasteboardWritingOptions(pub usize);

impl std::ops::BitOr for NsPasteboardWritingOptions {
    type Output = NsPasteboardWritingOptions;

    fn bitor(self, other: NsPasteboardWritingOptions) -> NsPasteboardWritingOptions {
        NsPasteboardWritingOptions(self.0 | other.0)
    }
}

impl NsPasteboardWritingOptions {
    /// `AppKit.NSPasteboard.WritingOptions.promised`.
    pub const PROMISED: NsPasteboardWritingOptions = NsPasteboardWritingOptions(512);
}

/// `AppKit.NSPathCell`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSPathCell", main_actor)
)]
pub struct NsPathCell {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsPathCell {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsPathCell {
    /// The value as a `AppKit.NSActionCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_action_cell(&self) -> NsActionCell {
        match self.absent {}
    }

    /// The value as a `AppKit.NSCell`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_cell(&self) -> NsCell {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSPathCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPathCell> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPathCell) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsPathCell {
    /// `AppKit.NSPathCell.pathStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pathStyle"))]
    pub fn path_style(&self) -> NsPathControlStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSPathCell.pathStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pathStyle", set))]
    pub fn set_path_style(&self, value: NsPathControlStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPathCell.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url"))]
    pub fn url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPathCell.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url", set))]
    pub fn set_url(&self, value: Option<&Url>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPathCell.setObjectValue(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setObjectValue(_:)"))]
    pub fn set_object_value(&self, obj: Option<&AnyNsCopying>) {
        let _ = obj;
        match self.absent {}
    }

    /// `AppKit.NSPathCell.allowedTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedTypes"))]
    pub fn allowed_types(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPathCell.allowedTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedTypes", set))]
    pub fn set_allowed_types(&self, value: Option<&[&str]>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPathCell.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsPathCellDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPathCell.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsPathCellDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPathCell.pathComponentCells`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pathComponentCells"))]
    pub fn path_component_cells(&self) -> Vec<NsPathComponentCell> {
        match self.absent {}
    }
}
