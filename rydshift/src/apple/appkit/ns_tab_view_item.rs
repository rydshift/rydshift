// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSTabViewItem`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSTabViewItem"))]
pub struct NsTabViewItem {
    pub(crate) absent: Absent,
}

impl Clone for NsTabViewItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsTabViewItem {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSTabViewItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsTabViewItem> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsTabViewItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsTabViewItem {
    /// `AppKit.NSTabViewItem.init(viewController:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(viewController:)"))]
    pub fn with_view_controller(
        platform: Platform,
        view_controller: &NsViewController,
    ) -> NsTabViewItem {
        let _ = view_controller;
        platform.never()
    }

    /// `AppKit.NSTabViewItem.init(identifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(identifier:)"))]
    pub fn with_identifier(platform: Platform, identifier: Option<&NsObject>) -> NsTabViewItem {
        let _ = identifier;
        platform.never()
    }

    /// `AppKit.NSTabViewItem.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color"))]
    pub fn color(&self) -> NsColor {
        match self.absent {}
    }

    /// Sets `AppKit.NSTabViewItem.color`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "color", set))]
    pub fn set_color(&self, value: &NsColor) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTabViewItem.label`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "label"))]
    pub fn label(&self) -> String {
        match self.absent {}
    }

    /// Sets `AppKit.NSTabViewItem.label`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "label", set))]
    pub fn set_label(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTabViewItem.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image"))]
    pub fn image(&self) -> Option<NsImage> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTabViewItem.image`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "image", set))]
    pub fn set_image(&self, value: Option<&NsImage>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTabViewItem.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSTabViewItem.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view", set))]
    pub fn set_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }
}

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
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSTabViewItem.State"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsTabViewItemState(pub usize);

impl NsTabViewItemState {
    /// `AppKit.NSTabViewItem.State.selectedTab`.
    pub const SELECTED_TAB: NsTabViewItemState = NsTabViewItemState(0);

    /// `AppKit.NSTabViewItem.State.backgroundTab`.
    pub const BACKGROUND_TAB: NsTabViewItemState = NsTabViewItemState(1);

    /// `AppKit.NSTabViewItem.State.pressedTab`.
    pub const PRESSED_TAB: NsTabViewItemState = NsTabViewItemState(2);
}
