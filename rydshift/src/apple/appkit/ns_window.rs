// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

    /// `AppKit.NSWindow.isResizable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isResizable"))]
    pub fn is_resizable(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWindow.isZoomable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isZoomable"))]
    pub fn is_zoomable(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWindow.orderedIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "orderedIndex"))]
    pub fn ordered_index(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.orderedIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "orderedIndex", set))]
    pub fn set_ordered_index(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.setIsMiniaturized(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setIsMiniaturized(_:)"))]
    pub fn set_is_miniaturized(&self, flag: bool) {
        let _ = flag;
        match self.absent {}
    }
}

impl NsWindow {
    /// `AppKit.NSWindow.setIsVisible(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setIsVisible(_:)"))]
    pub fn set_is_visible(&self, flag: bool) {
        let _ = flag;
        match self.absent {}
    }

    /// `AppKit.NSWindow.setIsZoomed(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setIsZoomed(_:)"))]
    pub fn set_is_zoomed(&self, flag: bool) {
        let _ = flag;
        match self.absent {}
    }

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

    /// `AppKit.NSWindow.isRestorable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isRestorable"))]
    pub fn is_restorable(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindow.isRestorable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isRestorable", set))]
    pub fn set_is_restorable(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindow.disableSnapshotRestoration()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "disableSnapshotRestoration()")
    )]
    pub fn disable_snapshot_restoration(&self) {
        match self.absent {}
    }
}
