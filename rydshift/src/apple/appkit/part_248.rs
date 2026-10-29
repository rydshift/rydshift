// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
    pub fn set_media_libraries(&self, value: NsMediaLibraryBrowserControllerLibrary) {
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
    rydshift_tool::apple(raw = "AppKit.NSMediaLibraryBrowserController.Library", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsMediaLibraryBrowserControllerLibrary(pub usize);

impl std::ops::BitOr for NsMediaLibraryBrowserControllerLibrary {
    type Output = NsMediaLibraryBrowserControllerLibrary;

    fn bitor(
        self,
        other: NsMediaLibraryBrowserControllerLibrary,
    ) -> NsMediaLibraryBrowserControllerLibrary {
        NsMediaLibraryBrowserControllerLibrary(self.0 | other.0)
    }
}

impl NsMediaLibraryBrowserControllerLibrary {
    /// `AppKit.NSMediaLibraryBrowserController.Library.audio`.
    pub const AUDIO: NsMediaLibraryBrowserControllerLibrary =
        NsMediaLibraryBrowserControllerLibrary(1);

    /// `AppKit.NSMediaLibraryBrowserController.Library.image`.
    pub const IMAGE: NsMediaLibraryBrowserControllerLibrary =
        NsMediaLibraryBrowserControllerLibrary(2);

    /// `AppKit.NSMediaLibraryBrowserController.Library.movie`.
    pub const MOVIE: NsMediaLibraryBrowserControllerLibrary =
        NsMediaLibraryBrowserControllerLibrary(4);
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

impl NsMenu {
    /// `AppKit.NSMenu.init(title:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(title:)"))]
    pub fn with_title(platform: Platform, title: &str) -> NsMenu {
        let _ = title;
        platform.never()
    }

    /// `AppKit.NSMenu.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> NsMenu {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSMenu.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSMenu.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSMenu.popUpContextMenu(_:with:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "popUpContextMenu(_:with:for:)")
    )]
    pub fn pop_up_context_menu_with_for(
        platform: Platform,
        menu: &NsMenu,
        event: &NsEvent,
        view: &NsView,
    ) {
        let _ = (menu, event, view);
        platform.never()
    }

    /// `AppKit.NSMenu.popUpContextMenu(_:with:for:with:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "popUpContextMenu(_:with:for:with:)")
    )]
    pub fn pop_up_context_menu_with_for_with(
        platform: Platform,
        menu: &NsMenu,
        event: &NsEvent,
        view: &NsView,
        font: Option<&NsFont>,
    ) {
        let _ = (menu, event, view, font);
        platform.never()
    }

    /// `AppKit.NSMenu.popUp(positioning:at:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "popUp(positioning:at:in:)"))]
    pub fn pop_up(
        &self,
        item: Option<&NsMenuItem>,
        location: CgPoint,
        view: Option<&NsView>,
    ) -> bool {
        let _ = (item, location, view);
        match self.absent {}
    }

    /// `AppKit.NSMenu.setMenuBarVisible(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "setMenuBarVisible(_:)")
    )]
    pub fn set_menu_bar_visible(platform: Platform, visible: bool) {
        let _ = visible;
        platform.never()
    }

    /// `AppKit.NSMenu.menuBarVisible()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_method = "menuBarVisible()"))]
    pub fn menu_bar_visible(platform: Platform) -> bool {
        platform.never()
    }

    /// `AppKit.NSMenu.supermenu`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "supermenu"))]
    pub fn supermenu(&self) -> Option<NsMenu> {
        match self.absent {}
    }
}
