// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPathControl {
    /// `AppKit.NSPathControl.pathStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pathStyle"))]
    pub fn path_style(&self) -> NsPathControlStyle {
        match self.absent {}
    }

    /// Sets `AppKit.NSPathControl.pathStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pathStyle", set))]
    pub fn set_path_style(&self, value: NsPathControlStyle) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPathControl.clickedPathItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "clickedPathItem"))]
    pub fn clicked_path_item(&self) -> Option<NsPathControlItem> {
        match self.absent {}
    }

    /// `AppKit.NSPathControl.pathItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pathItems"))]
    pub fn path_items(&self) -> Vec<NsPathControlItem> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPathControl.pathItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pathItems", set))]
    pub fn set_path_items(&self, value: &[&NsPathControlItem]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPathControl.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor"))]
    pub fn background_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPathControl.backgroundColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundColor", set))]
    pub fn set_background_color(&self, value: Option<&NsColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPathControl.setDraggingSourceOperationMask(_:forLocal:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setDraggingSourceOperationMask(_:forLocal:)")
    )]
    pub fn set_dragging_source_operation_mask(&self, mask: &NsDragOperation, is_local: bool) {
        let _ = (mask, is_local);
        match self.absent {}
    }

    /// `AppKit.NSPathControl.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menu"))]
    pub fn menu(&self) -> Option<NsMenu> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPathControl.menu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menu", set))]
    pub fn set_menu(&self, value: Option<&NsMenu>) {
        let _ = value;
        match self.absent {}
    }
}

impl NsPathControl {
    /// `AppKit.NSPathControl.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsPathControl {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSPathControl.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsPathControl> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSPathControl.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsPathControl {
        main.never()
    }
}

/// `AppKit.NSPathControlItem`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSPathControlItem"))]
pub struct NsPathControlItem {
    pub(crate) absent: Absent,
}

impl Clone for NsPathControlItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsPathControlItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSPathControlItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPathControlItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPathControlItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsPathControlItem {
    /// `AppKit.NSPathControlItem.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSPathControlItem.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPathControlItem.attributedTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedTitle"))]
    pub fn attributed_title(&self) -> NsAttributedString {
        match self.absent {}
    }

    /// Sets `AppKit.NSPathControlItem.attributedTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedTitle", set))]
    pub fn set_attributed_title(&self, value: &NsAttributedString) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPathControlItem.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPathControlItem.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPathControlItem.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url"))]
    pub fn url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// `AppKit.NSPathControlItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsPathControlItem {
        platform.never()
    }
}

/// `AppKit.NSPathControl.Style`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSPathControl.Style"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsPathControlStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "standard"))]
    Standard,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "popUp"))]
    PopUp,
}
