// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSMediaLibraryBrowserController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSMediaLibraryBrowserController")
)]
pub struct NsMediaLibraryBrowserController {
    pub(crate) absent: Absent,
}

impl Clone for NsMediaLibraryBrowserController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMediaLibraryBrowserController {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSMediaLibraryBrowserController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMediaLibraryBrowserController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMediaLibraryBrowserController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsMediaLibraryBrowserController {
    /// `AppKit.NSMediaLibraryBrowserController.shared`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "shared"))]
    pub fn shared(platform: Platform) -> NsMediaLibraryBrowserController {
        platform.never()
    }

    /// `AppKit.NSMediaLibraryBrowserController.isVisible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isVisible"))]
    pub fn is_visible(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSMediaLibraryBrowserController.isVisible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isVisible", set))]
    pub fn set_is_visible(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMediaLibraryBrowserController.frame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frame"))]
    pub fn frame(&self) -> CgRect {
        match self.absent {}
    }

    /// Sets `AppKit.NSMediaLibraryBrowserController.frame`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frame", set))]
    pub fn set_frame(&self, value: CgRect) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMediaLibraryBrowserController.mediaLibraries`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mediaLibraries"))]
    pub fn media_libraries(&self) -> NsMediaLibraryBrowserControllerLibrary {
        match self.absent {}
    }

    /// Sets `AppKit.NSMediaLibraryBrowserController.mediaLibraries`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "mediaLibraries", set))]
    pub fn set_media_libraries(&self, value: &NsMediaLibraryBrowserControllerLibrary) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMediaLibraryBrowserController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsMediaLibraryBrowserController {
        platform.never()
    }
}

/// `AppKit.NSMediaLibraryBrowserController.Library`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSMediaLibraryBrowserController.Library")
)]
pub struct NsMediaLibraryBrowserControllerLibrary {
    pub(crate) absent: Absent,
}

impl Clone for NsMediaLibraryBrowserControllerLibrary {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMediaLibraryBrowserControllerLibrary {
    /// `AppKit.NSMediaLibraryBrowserController.Library.audio`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "audio"))]
    pub fn audio(platform: Platform) -> NsMediaLibraryBrowserControllerLibrary {
        platform.never()
    }

    /// `AppKit.NSMediaLibraryBrowserController.Library.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "image"))]
    pub fn image(platform: Platform) -> NsMediaLibraryBrowserControllerLibrary {
        platform.never()
    }

    /// `AppKit.NSMediaLibraryBrowserController.Library.movie`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "movie"))]
    pub fn movie(platform: Platform) -> NsMediaLibraryBrowserControllerLibrary {
        platform.never()
    }
}

/// `AppKit.NSMenu`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSMenu"))]
pub struct NsMenu {
    pub(crate) absent: Absent,
}

impl Clone for NsMenu {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsMenu {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSMenu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsMenu> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsMenu) -> bool {
        let _ = other;
        match self.absent {}
    }
}
