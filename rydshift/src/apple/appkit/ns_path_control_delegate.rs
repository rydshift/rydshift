// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSPathControlDelegate`, which a type conforms to through an adapter: `AnyNsPathControlDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSPathControlDelegate")
)]
pub trait NsPathControlDelegate: Sized + 'static {
    /// `AppKit.NSPathControlDelegate.pathControl(_:acceptDrop:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "pathControl(_:acceptDrop:)")
    )]
    fn path_control_accept_drop(
        &self,
        main: MainThread,
        path_control: NsPathControl,
        info: AnyNsDraggingInfo,
    ) -> bool {
        let _ = (path_control, info);
        main.never()
    }

    /// `AppKit.NSPathControlDelegate.pathControl(_:shouldDrag:with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "pathControl(_:shouldDrag:with:)")
    )]
    fn path_control_should_drag_with(
        &self,
        main: MainThread,
        path_control: NsPathControl,
        path_item: NsPathControlItem,
        pasteboard: NsPasteboard,
    ) -> bool {
        let _ = (path_control, path_item, pasteboard);
        main.never()
    }

    /// `AppKit.NSPathControlDelegate.pathControl(_:validateDrop:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "pathControl(_:validateDrop:)")
    )]
    fn path_control_validate_drop(
        &self,
        main: MainThread,
        path_control: NsPathControl,
        info: AnyNsDraggingInfo,
    ) -> NsDragOperation {
        let _ = (path_control, info);
        main.never()
    }

    /// `AppKit.NSPathControlDelegate.pathControl(_:willDisplay:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "pathControl(_:willDisplay:)")
    )]
    fn path_control_will_display(
        &self,
        main: MainThread,
        path_control: NsPathControl,
        open_panel: NsOpenPanel,
    ) {
        let _ = (path_control, open_panel);
        main.never()
    }

    /// `AppKit.NSPathControlDelegate.pathControl(_:willPopUp:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "pathControl(_:willPopUp:)")
    )]
    fn path_control_will_pop_up(
        &self,
        main: MainThread,
        path_control: NsPathControl,
        menu: NsMenu,
    ) {
        let _ = (path_control, menu);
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
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSPathControl.Style"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsPathControlStyle(pub isize);

impl NsPathControlStyle {
    /// `AppKit.NSPathControl.Style.standard`.
    pub const STANDARD: NsPathControlStyle = NsPathControlStyle(0);

    /// `AppKit.NSPathControl.Style.popUp`.
    pub const POP_UP: NsPathControlStyle = NsPathControlStyle(2);
}

/// `AppKit.NSPersistentDocument`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSPersistentDocument", main_actor)
)]
pub struct NsPersistentDocument {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsPersistentDocument {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsPersistentDocument {
    /// The value as a `AppKit.NSDocument`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_document(&self) -> NsDocument {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSPersistentDocument`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsPersistentDocument> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsPersistentDocument) -> bool {
        let _ = other;
        match self.absent {}
    }
}
