// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsVisualEffectViewMaterial {
    /// `AppKit.NSVisualEffectView.Material.titlebar`.
    pub const TITLEBAR: NsVisualEffectViewMaterial = NsVisualEffectViewMaterial(3);

    /// `AppKit.NSVisualEffectView.Material.selection`.
    pub const SELECTION: NsVisualEffectViewMaterial = NsVisualEffectViewMaterial(4);

    /// `AppKit.NSVisualEffectView.Material.menu`.
    pub const MENU: NsVisualEffectViewMaterial = NsVisualEffectViewMaterial(5);

    /// `AppKit.NSVisualEffectView.Material.popover`.
    pub const POPOVER: NsVisualEffectViewMaterial = NsVisualEffectViewMaterial(6);

    /// `AppKit.NSVisualEffectView.Material.sidebar`.
    pub const SIDEBAR: NsVisualEffectViewMaterial = NsVisualEffectViewMaterial(7);

    /// `AppKit.NSVisualEffectView.Material.headerView`.
    pub const HEADER_VIEW: NsVisualEffectViewMaterial = NsVisualEffectViewMaterial(10);

    /// `AppKit.NSVisualEffectView.Material.sheet`.
    pub const SHEET: NsVisualEffectViewMaterial = NsVisualEffectViewMaterial(11);

    /// `AppKit.NSVisualEffectView.Material.windowBackground`.
    pub const WINDOW_BACKGROUND: NsVisualEffectViewMaterial = NsVisualEffectViewMaterial(12);

    /// `AppKit.NSVisualEffectView.Material.hudWindow`.
    pub const HUD_WINDOW: NsVisualEffectViewMaterial = NsVisualEffectViewMaterial(13);

    /// `AppKit.NSVisualEffectView.Material.fullScreenUI`.
    pub const FULL_SCREEN_UI: NsVisualEffectViewMaterial = NsVisualEffectViewMaterial(15);

    /// `AppKit.NSVisualEffectView.Material.toolTip`.
    pub const TOOL_TIP: NsVisualEffectViewMaterial = NsVisualEffectViewMaterial(17);

    /// `AppKit.NSVisualEffectView.Material.contentBackground`.
    pub const CONTENT_BACKGROUND: NsVisualEffectViewMaterial = NsVisualEffectViewMaterial(18);

    /// `AppKit.NSVisualEffectView.Material.underWindowBackground`.
    pub const UNDER_WINDOW_BACKGROUND: NsVisualEffectViewMaterial = NsVisualEffectViewMaterial(21);

    /// `AppKit.NSVisualEffectView.Material.underPageBackground`.
    pub const UNDER_PAGE_BACKGROUND: NsVisualEffectViewMaterial = NsVisualEffectViewMaterial(22);
}

/// `AppKit.NSVisualEffectView.State`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSVisualEffectView.State")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsVisualEffectViewState(pub isize);

impl NsVisualEffectViewState {
    /// `AppKit.NSVisualEffectView.State.followsWindowActiveState`.
    pub const FOLLOWS_WINDOW_ACTIVE_STATE: NsVisualEffectViewState = NsVisualEffectViewState(0);

    /// `AppKit.NSVisualEffectView.State.active`.
    pub const ACTIVE: NsVisualEffectViewState = NsVisualEffectViewState(1);

    /// `AppKit.NSVisualEffectView.State.inactive`.
    pub const INACTIVE: NsVisualEffectViewState = NsVisualEffectViewState(2);
}

/// `AppKit.NSWindow`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSWindow", main_actor))]
pub struct NsWindow {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsWindow {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsWindow {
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

    /// The value, where `object` is a `AppKit.NSWindow`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsWindow> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsWindow) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsWindow {
    /// `AppKit.NSWindow.updateConstraintsIfNeeded()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateConstraintsIfNeeded()"))]
    pub fn update_constraints_if_needed(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindow.layoutIfNeeded()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "layoutIfNeeded()"))]
    pub fn layout_if_needed(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindow.anchorAttribute(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "anchorAttribute(for:)"))]
    pub fn anchor_attribute(
        &self,
        orientation: NsLayoutConstraintOrientation,
    ) -> NsLayoutConstraintAttribute {
        let _ = orientation;
        match self.absent {}
    }

    /// `AppKit.NSWindow.setAnchorAttribute(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setAnchorAttribute(_:for:)"))]
    pub fn set_anchor_attribute(
        &self,
        attr: NsLayoutConstraintAttribute,
        orientation: NsLayoutConstraintOrientation,
    ) {
        let _ = (attr, orientation);
        match self.absent {}
    }

    /// `AppKit.NSWindow.visualizeConstraints(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "visualizeConstraints(_:)"))]
    pub fn visualize_constraints(&self, constraints: Option<&[&NsLayoutConstraint]>) {
        let _ = constraints;
        match self.absent {}
    }

    /// `AppKit.NSWindow.hasCloseBox`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasCloseBox"))]
    pub fn has_close_box(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWindow.hasTitleBar`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hasTitleBar"))]
    pub fn has_title_bar(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWindow.isFloatingPanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isFloatingPanel"))]
    pub fn is_floating_panel(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWindow.isMiniaturizable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isMiniaturizable"))]
    pub fn is_miniaturizable(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWindow.isModalPanel`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isModalPanel"))]
    pub fn is_modal_panel(&self) -> bool {
        match self.absent {}
    }
}
