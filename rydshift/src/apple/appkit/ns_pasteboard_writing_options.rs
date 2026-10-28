// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsPathCell {
    /// `AppKit.NSPathCell.clickedPathComponentCell`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "clickedPathComponentCell"))]
    pub fn clicked_path_component_cell(&self) -> Option<NsPathComponentCell> {
        match self.absent {}
    }

    /// `AppKit.NSPathCell.mouseEntered(with:frame:in:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "mouseEntered(with:frame:in:)")
    )]
    pub fn mouse_entered(&self, event: &NsEvent, frame: CgRect, view: &NsView) {
        let _ = (event, frame, view);
        match self.absent {}
    }

    /// `AppKit.NSPathCell.mouseExited(with:frame:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "mouseExited(with:frame:in:)"))]
    pub fn mouse_exited(&self, event: &NsEvent, frame: CgRect, view: &NsView) {
        let _ = (event, frame, view);
        match self.absent {}
    }

    /// `AppKit.NSPathCell.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPathCell.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&self, value: Option<&NsColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPathCell.placeholderString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "placeholderString"))]
    pub fn placeholder_string(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPathCell.placeholderString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "placeholderString", set))]
    pub fn set_placeholder_string(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPathCell.placeholderAttributedString`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "placeholderAttributedString")
    )]
    pub fn placeholder_attributed_string(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPathCell.placeholderAttributedString`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "placeholderAttributedString", set)
    )]
    pub fn set_placeholder_attributed_string(&self, value: Option<&NsAttributedString>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPathCell.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsPathCell {
        main.never()
    }
}
