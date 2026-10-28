// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPasteboardReadingOptionKey {
    /// `AppKit.NSPasteboard.ReadingOptionKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> NsPasteboardReadingOptionKey {
        let _ = raw_value;
        platform.never()
    }

    /// `AppKit.NSPasteboard.ReadingOptionKey.urlReadingFileURLsOnly`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "urlReadingFileURLsOnly")
    )]
    pub fn url_reading_file_ur_ls_only(platform: Platform) -> NsPasteboardReadingOptionKey {
        platform.never()
    }

    /// `AppKit.NSPasteboard.ReadingOptionKey.urlReadingContentsConformToTypes`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "urlReadingContentsConformToTypes")
    )]
    pub fn url_reading_contents_conform_to_types(
        platform: Platform,
    ) -> NsPasteboardReadingOptionKey {
        platform.never()
    }
}

/// `AppKit.NSPasteboard.ReadingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSPasteboard.ReadingOptions")
)]
pub struct NsPasteboardReadingOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsPasteboardReadingOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPasteboardReadingOptions {
    /// `AppKit.NSPasteboard.ReadingOptions.asData`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "asData"))]
    pub fn as_data(platform: Platform) -> NsPasteboardReadingOptions {
        platform.never()
    }

    /// `AppKit.NSPasteboard.ReadingOptions.asString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "asString"))]
    pub fn as_string(platform: Platform) -> NsPasteboardReadingOptions {
        platform.never()
    }

    /// `AppKit.NSPasteboard.ReadingOptions.asPropertyList`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "asPropertyList"))]
    pub fn as_property_list(platform: Platform) -> NsPasteboardReadingOptions {
        platform.never()
    }

    /// `AppKit.NSPasteboard.ReadingOptions.asKeyedArchive`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "asKeyedArchive"))]
    pub fn as_keyed_archive(platform: Platform) -> NsPasteboardReadingOptions {
        platform.never()
    }
}

/// `AppKit.NSPasteboard.WritingOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSPasteboard.WritingOptions")
)]
pub struct NsPasteboardWritingOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsPasteboardWritingOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPasteboardWritingOptions {
    /// `AppKit.NSPasteboard.WritingOptions.promised`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "promised"))]
    pub fn promised(platform: Platform) -> NsPasteboardWritingOptions {
        platform.never()
    }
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

    /// `AppKit.NSPathCell.pathComponentCells`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pathComponentCells"))]
    pub fn path_component_cells(&self) -> Vec<NsPathComponentCell> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPathCell.pathComponentCells`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pathComponentCells", set))]
    pub fn set_path_component_cells(&self, value: &[&NsPathComponentCell]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPathCell.rect(of:withFrame:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "rect(of:withFrame:in:)"))]
    pub fn rect(&self, cell: &NsPathComponentCell, frame: CgRect, view: &NsView) -> CgRect {
        let _ = (cell, frame, view);
        match self.absent {}
    }

    /// `AppKit.NSPathCell.pathComponentCell(at:withFrame:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "pathComponentCell(at:withFrame:in:)")
    )]
    pub fn path_component_cell(
        &self,
        point: CgPoint,
        frame: CgRect,
        view: &NsView,
    ) -> Option<NsPathComponentCell> {
        let _ = (point, frame, view);
        match self.absent {}
    }
}
