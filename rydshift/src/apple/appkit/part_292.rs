// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsPathControl {
    /// `AppKit.NSPathControl.isEditable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditable"))]
    pub fn is_editable(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSPathControl.isEditable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditable", set))]
    pub fn set_is_editable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPathControl.allowedTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedTypes"))]
    pub fn allowed_types(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPathControl.allowedTypes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedTypes", set))]
    pub fn set_allowed_types(&self, value: Option<&[&str]>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPathControl.placeholderString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "placeholderString"))]
    pub fn placeholder_string(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPathControl.placeholderString`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "placeholderString", set))]
    pub fn set_placeholder_string(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPathControl.placeholderAttributedString`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "placeholderAttributedString")
    )]
    pub fn placeholder_attributed_string(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPathControl.placeholderAttributedString`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "placeholderAttributedString", set)
    )]
    pub fn set_placeholder_attributed_string(&self, value: Option<&NsAttributedString>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPathControl.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url"))]
    pub fn url(&self) -> Option<Url> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPathControl.url`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "url", set))]
    pub fn set_url(&self, value: Option<&Url>) {
        let _ = value;
        match self.absent {}
    }
}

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

    /// `AppKit.NSPathControl.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsPathControlDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSPathControl.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsPathControlDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSPathControl.setDraggingSourceOperationMask(_:forLocal:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setDraggingSourceOperationMask(_:forLocal:)")
    )]
    pub fn set_dragging_source_operation_mask(&self, mask: NsDragOperation, is_local: bool) {
        let _ = (mask, is_local);
        match self.absent {}
    }
}

impl NsPathControl {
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

/// `any AppKit.NSPathControlDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSPathControlDelegate")
)]
pub struct AnyNsPathControlDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsPathControlDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsPathControlDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsPathControlDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsPathControlDelegate {
    /// An object that conforms to `AppKit.NSPathControlDelegate` by `value`'s impl of `NsPathControlDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsPathControlDelegate>(main: MainThread, value: T) -> AnyNsPathControlDelegate {
        let _ = value;
        main.never()
    }
}
