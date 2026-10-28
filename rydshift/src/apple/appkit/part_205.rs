// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsObjectController {
    /// `AppKit.NSObjectController.init(content:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(content:)"))]
    pub fn with_content(platform: Platform, content: Option<&NsObject>) -> NsObjectController {
        let _ = content;
        platform.never()
    }

    /// `AppKit.NSObjectController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsObjectController> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSObjectController.automaticallyPreparesContent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyPreparesContent")
    )]
    pub fn automatically_prepares_content(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSObjectController.automaticallyPreparesContent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "automaticallyPreparesContent", set)
    )]
    pub fn set_automatically_prepares_content(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSObjectController.prepareContent()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "prepareContent()"))]
    pub fn prepare_content(&self) {
        match self.absent {}
    }

    /// `AppKit.NSObjectController.addObject(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addObject(_:)"))]
    pub fn add_object(&self, object: &NsObject) {
        let _ = object;
        match self.absent {}
    }

    /// `AppKit.NSObjectController.removeObject(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeObject(_:)"))]
    pub fn remove_object(&self, object: &NsObject) {
        let _ = object;
        match self.absent {}
    }

    /// `AppKit.NSObjectController.isEditable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditable"))]
    pub fn is_editable(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSObjectController.isEditable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isEditable", set))]
    pub fn set_is_editable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSObjectController.canAdd`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canAdd"))]
    pub fn can_add(&self) -> bool {
        match self.absent {}
    }
}

impl NsObjectController {
    /// `AppKit.NSObjectController.canRemove`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "canRemove"))]
    pub fn can_remove(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSObjectController.entityName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "entityName"))]
    pub fn entity_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSObjectController.entityName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "entityName", set))]
    pub fn set_entity_name(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSObjectController.fetchPredicate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fetchPredicate"))]
    pub fn fetch_predicate(&self) -> Option<NsPredicate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSObjectController.fetchPredicate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "fetchPredicate", set))]
    pub fn set_fetch_predicate(&self, value: Option<&NsPredicate>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSObjectController.usesLazyFetching`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesLazyFetching"))]
    pub fn uses_lazy_fetching(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSObjectController.usesLazyFetching`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesLazyFetching", set))]
    pub fn set_uses_lazy_fetching(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSObjectController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsObjectController {
        platform.never()
    }
}

/// `AppKit.NSOpenPanel`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSOpenPanel", main_actor)
)]
pub struct NsOpenPanel {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsOpenPanel {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsOpenPanel {
    /// The value as a `AppKit.NSSavePanel`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_save_panel(&self) -> NsSavePanel {
        match self.absent {}
    }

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

    /// The value, where `object` is a `AppKit.NSOpenPanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsOpenPanel> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsOpenPanel) -> bool {
        let _ = other;
        match self.absent {}
    }
}
