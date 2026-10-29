// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsWindowTabGroup {
    /// `AppKit.NSWindowTabGroup.windows`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "windows"))]
    pub fn windows(&self) -> Vec<NsWindow> {
        match self.absent {}
    }

    /// `AppKit.NSWindowTabGroup.isOverviewVisible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isOverviewVisible"))]
    pub fn is_overview_visible(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindowTabGroup.isOverviewVisible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isOverviewVisible", set))]
    pub fn set_is_overview_visible(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindowTabGroup.isTabBarVisible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isTabBarVisible"))]
    pub fn is_tab_bar_visible(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWindowTabGroup.selectedWindow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedWindow"))]
    pub fn selected_window(&self) -> Option<NsWindow> {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindowTabGroup.selectedWindow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "selectedWindow", set))]
    pub fn set_selected_window(&self, value: Option<&NsWindow>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindowTabGroup.addWindow(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addWindow(_:)"))]
    pub fn add_window(&self, window: &NsWindow) {
        let _ = window;
        match self.absent {}
    }

    /// `AppKit.NSWindowTabGroup.insertWindow(_:at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertWindow(_:at:)"))]
    pub fn insert_window(&self, window: &NsWindow, index: isize) {
        let _ = (window, index);
        match self.absent {}
    }

    /// `AppKit.NSWindowTabGroup.removeWindow(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeWindow(_:)"))]
    pub fn remove_window(&self, window: &NsWindow) {
        let _ = window;
        match self.absent {}
    }

    /// `AppKit.NSWindowTabGroup.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsWindowTabGroup {
        platform.never()
    }
}

/// `AppKit.NSWindow.TabbingMode`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSWindow.TabbingMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsWindowTabbingMode(pub isize);

impl NsWindowTabbingMode {
    /// `AppKit.NSWindow.TabbingMode.automatic`.
    pub const AUTOMATIC: NsWindowTabbingMode = NsWindowTabbingMode(0);

    /// `AppKit.NSWindow.TabbingMode.preferred`.
    pub const PREFERRED: NsWindowTabbingMode = NsWindowTabbingMode(1);

    /// `AppKit.NSWindow.TabbingMode.disallowed`.
    pub const DISALLOWED: NsWindowTabbingMode = NsWindowTabbingMode(2);
}

/// `AppKit.NSWindow.TitleVisibility`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSWindow.TitleVisibility")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsWindowTitleVisibility(pub isize);

impl NsWindowTitleVisibility {
    /// `AppKit.NSWindow.TitleVisibility.visible`.
    pub const VISIBLE: NsWindowTitleVisibility = NsWindowTitleVisibility(0);

    /// `AppKit.NSWindow.TitleVisibility.hidden`.
    pub const HIDDEN: NsWindowTitleVisibility = NsWindowTitleVisibility(1);
}

/// `AppKit.NSWindow.ToolbarStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSWindow.ToolbarStyle"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsWindowToolbarStyle(pub isize);

impl NsWindowToolbarStyle {
    /// `AppKit.NSWindow.ToolbarStyle.automatic`.
    pub const AUTOMATIC: NsWindowToolbarStyle = NsWindowToolbarStyle(0);

    /// `AppKit.NSWindow.ToolbarStyle.expanded`.
    pub const EXPANDED: NsWindowToolbarStyle = NsWindowToolbarStyle(1);

    /// `AppKit.NSWindow.ToolbarStyle.preference`.
    pub const PREFERENCE: NsWindowToolbarStyle = NsWindowToolbarStyle(2);

    /// `AppKit.NSWindow.ToolbarStyle.unified`.
    pub const UNIFIED: NsWindowToolbarStyle = NsWindowToolbarStyle(3);

    /// `AppKit.NSWindow.ToolbarStyle.unifiedCompact`.
    pub const UNIFIED_COMPACT: NsWindowToolbarStyle = NsWindowToolbarStyle(4);
}

/// `AppKit.NSWindow.UserTabbingPreference`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSWindow.UserTabbingPreference")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsWindowUserTabbingPreference(pub isize);

impl NsWindowUserTabbingPreference {
    /// `AppKit.NSWindow.UserTabbingPreference.manual`.
    pub const MANUAL: NsWindowUserTabbingPreference = NsWindowUserTabbingPreference(0);

    /// `AppKit.NSWindow.UserTabbingPreference.always`.
    pub const ALWAYS: NsWindowUserTabbingPreference = NsWindowUserTabbingPreference(1);

    /// `AppKit.NSWindow.UserTabbingPreference.inFullScreen`.
    pub const IN_FULL_SCREEN: NsWindowUserTabbingPreference = NsWindowUserTabbingPreference(2);
}

/// `AppKit.NSWorkspace`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSWorkspace"))]
pub struct NsWorkspace {
    pub(crate) absent: Absent,
}

impl Clone for NsWorkspace {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsWorkspace {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSWorkspace`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsWorkspace> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsWorkspace) -> bool {
        let _ = other;
        match self.absent {}
    }
}
