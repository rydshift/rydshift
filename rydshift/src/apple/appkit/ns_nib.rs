// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSNib`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSNib"))]
pub struct NsNib {
    pub(crate) absent: Absent,
}

impl Clone for NsNib {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsNib {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSNib`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsNib> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsNib) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsNib {
    /// `AppKit.NSNib.init(nibData:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nibData:bundle:)"))]
    pub fn with_nib_data_bundle(
        platform: Platform,
        nib_data: &[u8],
        bundle: Option<&Bundle>,
    ) -> NsNib {
        let _ = (nib_data, bundle);
        platform.never()
    }

    /// `AppKit.NSNib.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsNib> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSNib.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsNib {
        platform.never()
    }

    /// `AppKit.NSNib.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `AppKit.NSObjectController`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSObjectController"))]
pub struct NsObjectController {
    pub(crate) absent: Absent,
}

impl Clone for NsObjectController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsObjectController {
    /// The value as a `AppKit.NSController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_controller(&self) -> NsController {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSObjectController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsObjectController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsObjectController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
