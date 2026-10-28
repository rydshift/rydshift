// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSWindow.TabbingMode"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsWindowTabbingMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "preferred"))]
    Preferred,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "disallowed"))]
    Disallowed,
}

/// `AppKit.NSWindow.TitleVisibility`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSWindow.TitleVisibility")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsWindowTitleVisibility {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "visible"))]
    Visible,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "hidden"))]
    Hidden,
}

/// `AppKit.NSWindow.ToolbarStyle`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSWindow.ToolbarStyle"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsWindowToolbarStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "automatic"))]
    Automatic,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "expanded"))]
    Expanded,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "preference"))]
    Preference,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unified"))]
    Unified,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "unifiedCompact"))]
    UnifiedCompact,
}

/// `AppKit.NSWindow.UserTabbingPreference`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSWindow.UserTabbingPreference")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsWindowUserTabbingPreference {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "manual"))]
    Manual,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "always"))]
    Always,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "inFullScreen"))]
    InFullScreen,
}
