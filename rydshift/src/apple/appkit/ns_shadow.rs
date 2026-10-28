// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSShadow`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSShadow"))]
pub struct NsShadow {
    pub(crate) absent: Absent,
}

impl Clone for NsShadow {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsShadow {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSShadow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsShadow> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsShadow) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsShadow {
    /// `AppKit.NSShadow.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsShadow {
        platform.never()
    }

    /// `AppKit.NSShadow.shadowOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowOffset"))]
    pub fn shadow_offset(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSShadow.shadowOffset`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowOffset", set))]
    pub fn set_shadow_offset(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSShadow.shadowBlurRadius`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowBlurRadius"))]
    pub fn shadow_blur_radius(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSShadow.shadowBlurRadius`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowBlurRadius", set))]
    pub fn set_shadow_blur_radius(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSShadow.shadowColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowColor"))]
    pub fn shadow_color(&self) -> Option<NsColor> {
        match self.absent {}
    }

    /// Sets `AppKit.NSShadow.shadowColor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shadowColor", set))]
    pub fn set_shadow_color(&self, value: Option<&NsColor>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSShadow.set()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "set()"))]
    pub fn set(&self) {
        match self.absent {}
    }

    /// `AppKit.NSShadow.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsShadow> {
        let _ = coder;
        platform.never()
    }
}

/// `AppKit.NSSharingCollaborationMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSSharingCollaborationMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsSharingCollaborationMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "sendCopy"))]
    SendCopy,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "collaborate"))]
    Collaborate,
}

/// `AppKit.NSSharingService`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSSharingService"))]
pub struct NsSharingService {
    pub(crate) absent: Absent,
}

impl Clone for NsSharingService {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsSharingService {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSSharingService`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsSharingService> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsSharingService) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsSharingService {
    /// `AppKit.NSSharingService.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// `AppKit.NSSharingService.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> NsImage {
        match self.absent {}
    }

    /// `AppKit.NSSharingService.alternateImage`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alternateImage"))]
    pub fn alternate_image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// `AppKit.NSSharingService.menuItemTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menuItemTitle"))]
    pub fn menu_item_title(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSSharingService.menuItemTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "menuItemTitle", set))]
    pub fn set_menu_item_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSharingService.recipients`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "recipients"))]
    pub fn recipients(&self) -> Option<Vec<String>> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSharingService.recipients`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "recipients", set))]
    pub fn set_recipients(&self, value: Option<&[&str]>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSharingService.subject`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subject"))]
    pub fn subject(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSSharingService.subject`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subject", set))]
    pub fn set_subject(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSSharingService.messageBody`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "messageBody"))]
    pub fn message_body(&self) -> Option<String> {
        match self.absent {}
    }
}
