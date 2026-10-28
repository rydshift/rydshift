// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTabViewItem {
    /// `AppKit.NSTabViewItem.viewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "viewController"))]
    pub fn view_controller(&self) -> Option<NsViewController> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTabViewItem.viewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "viewController", set))]
    pub fn set_view_controller(&self, value: Option<&NsViewController>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTabViewItem.tabState`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabState"))]
    pub fn tab_state(&self) -> NsTabViewItemState {
        match self.absent {}
    }

    /// `AppKit.NSTabViewItem.tabView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tabView"))]
    pub fn tab_view(&self) -> Option<NsTabView> {
        match self.absent {}
    }

    /// `AppKit.NSTabViewItem.initialFirstResponder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "initialFirstResponder"))]
    pub fn initial_first_responder(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTabViewItem.initialFirstResponder`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "initialFirstResponder", set)
    )]
    pub fn set_initial_first_responder(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTabViewItem.toolTip`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "toolTip"))]
    pub fn tool_tip(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTabViewItem.toolTip`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "toolTip", set))]
    pub fn set_tool_tip(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTabViewItem.drawLabel(_:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "drawLabel(_:in:)"))]
    pub fn draw_label(&self, should_truncate_label: bool, label_rect: CgRect) {
        let _ = (should_truncate_label, label_rect);
        match self.absent {}
    }

    /// `AppKit.NSTabViewItem.sizeOfLabel(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sizeOfLabel(_:)"))]
    pub fn size_of_label(&self, compute_min: bool) -> CgSize {
        let _ = compute_min;
        match self.absent {}
    }
}

impl NsTabViewItem {
    /// `AppKit.NSTabViewItem.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsTabViewItem> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSTabViewItem.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsTabViewItem {
        platform.never()
    }

    /// `AppKit.NSTabViewItem.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `AppKit.NSTabViewItem.State`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSTabViewItem.State"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsTabViewItemState {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "selectedTab"))]
    SelectedTab,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "backgroundTab"))]
    BackgroundTab,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "pressedTab"))]
    PressedTab,
}

/// `AppKit.NSTabView.TabPosition`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSTabView.TabPosition"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsTabViewTabPosition {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "top"))]
    Top,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "left"))]
    Left,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bottom"))]
    Bottom,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "right"))]
    Right,
}

/// `AppKit.NSTabView.TabType`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSTabView.TabType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsTabViewTabType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "topTabsBezelBorder"))]
    TopTabsBezelBorder,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "leftTabsBezelBorder"))]
    LeftTabsBezelBorder,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bottomTabsBezelBorder"))]
    BottomTabsBezelBorder,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "rightTabsBezelBorder"))]
    RightTabsBezelBorder,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "noTabsBezelBorder"))]
    NoTabsBezelBorder,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "noTabsLineBorder"))]
    NoTabsLineBorder,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "noTabsNoBorder"))]
    NoTabsNoBorder,
}

/// `AppKit.NSTabView.TabViewBorderType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSTabView.TabViewBorderType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsTabViewTabViewBorderType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "line"))]
    Line,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bezel"))]
    Bezel,
}

/// `AppKit.NSTableCellView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSTableCellView", main_actor)
)]
pub struct NsTableCellView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsTableCellView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsTableCellView {
    /// The value as a `AppKit.NSView`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_view(&self) -> NsView {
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

    /// The value, where `object` is a `AppKit.NSTableCellView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTableCellView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTableCellView) -> bool {
        let _ = other;
        match self.absent {}
    }
}
