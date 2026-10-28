// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsWindowStyleMask {
    /// `AppKit.NSWindow.StyleMask.borderless`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "borderless", main_actor)
    )]
    pub fn borderless(main: MainThread) -> NsWindowStyleMask {
        main.never()
    }

    /// `AppKit.NSWindow.StyleMask.titled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "titled", main_actor))]
    pub fn titled(main: MainThread) -> NsWindowStyleMask {
        main.never()
    }

    /// `AppKit.NSWindow.StyleMask.closable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "closable", main_actor)
    )]
    pub fn closable(main: MainThread) -> NsWindowStyleMask {
        main.never()
    }

    /// `AppKit.NSWindow.StyleMask.miniaturizable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "miniaturizable", main_actor)
    )]
    pub fn miniaturizable(main: MainThread) -> NsWindowStyleMask {
        main.never()
    }

    /// `AppKit.NSWindow.StyleMask.resizable`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "resizable", main_actor)
    )]
    pub fn resizable(main: MainThread) -> NsWindowStyleMask {
        main.never()
    }

    /// `AppKit.NSWindow.StyleMask.unifiedTitleAndToolbar`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "unifiedTitleAndToolbar", main_actor)
    )]
    pub fn unified_title_and_toolbar(main: MainThread) -> NsWindowStyleMask {
        main.never()
    }

    /// `AppKit.NSWindow.StyleMask.fullScreen`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fullScreen", main_actor)
    )]
    pub fn full_screen(main: MainThread) -> NsWindowStyleMask {
        main.never()
    }

    /// `AppKit.NSWindow.StyleMask.fullSizeContentView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fullSizeContentView", main_actor)
    )]
    pub fn full_size_content_view(main: MainThread) -> NsWindowStyleMask {
        main.never()
    }

    /// `AppKit.NSWindow.StyleMask.utilityWindow`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "utilityWindow", main_actor)
    )]
    pub fn utility_window(main: MainThread) -> NsWindowStyleMask {
        main.never()
    }

    /// `AppKit.NSWindow.StyleMask.docModalWindow`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "docModalWindow", main_actor)
    )]
    pub fn doc_modal_window(main: MainThread) -> NsWindowStyleMask {
        main.never()
    }
}

impl NsWindowStyleMask {
    /// `AppKit.NSWindow.StyleMask.nonactivatingPanel`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "nonactivatingPanel", main_actor)
    )]
    pub fn nonactivating_panel(main: MainThread) -> NsWindowStyleMask {
        main.never()
    }

    /// `AppKit.NSWindow.StyleMask.hudWindow`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "hudWindow", main_actor)
    )]
    pub fn hud_window(main: MainThread) -> NsWindowStyleMask {
        main.never()
    }
}

/// `AppKit.NSWindowTab`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSWindowTab"))]
pub struct NsWindowTab {
    pub(crate) absent: Absent,
}

impl Clone for NsWindowTab {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsWindowTab {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSWindowTab`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsWindowTab> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsWindowTab) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsWindowTab {
    /// `AppKit.NSWindowTab.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindowTab.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindowTab.attributedTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedTitle"))]
    pub fn attributed_title(&self) -> Option<NsAttributedString> {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindowTab.attributedTitle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "attributedTitle", set))]
    pub fn set_attributed_title(&self, value: Option<&NsAttributedString>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindowTab.toolTip`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "toolTip"))]
    pub fn tool_tip(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindowTab.toolTip`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "toolTip", set))]
    pub fn set_tool_tip(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindowTab.accessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessoryView"))]
    pub fn accessory_view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindowTab.accessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "accessoryView", set))]
    pub fn set_accessory_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindowTab.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsWindowTab {
        platform.never()
    }
}

/// `AppKit.NSWindowTabGroup`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSWindowTabGroup"))]
pub struct NsWindowTabGroup {
    pub(crate) absent: Absent,
}

impl Clone for NsWindowTabGroup {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsWindowTabGroup {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSWindowTabGroup`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsWindowTabGroup> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsWindowTabGroup) -> bool {
        let _ = other;
        match self.absent {}
    }
}
