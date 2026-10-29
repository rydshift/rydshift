// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSView`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSView", main_actor))]
pub struct NsView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsView {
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

    /// The value, where `object` is a `AppKit.NSView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsView {
    /// `AppKit.NSView.pressureConfiguration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "pressureConfiguration"))]
    pub fn pressure_configuration(&self) -> Option<NsPressureConfiguration> {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.pressureConfiguration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "pressureConfiguration", set)
    )]
    pub fn set_pressure_configuration(&self, value: Option<&NsPressureConfiguration>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.enclosingMenuItem`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "enclosingMenuItem"))]
    pub fn enclosing_menu_item(&self) -> Option<NsMenuItem> {
        match self.absent {}
    }

    /// `AppKit.NSView.addLayoutGuide(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addLayoutGuide(_:)"))]
    pub fn add_layout_guide(&self, guide: &NsLayoutGuide) {
        let _ = guide;
        match self.absent {}
    }

    /// `AppKit.NSView.removeLayoutGuide(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeLayoutGuide(_:)"))]
    pub fn remove_layout_guide(&self, guide: &NsLayoutGuide) {
        let _ = guide;
        match self.absent {}
    }

    /// `AppKit.NSView.layoutGuides`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "layoutGuides"))]
    pub fn layout_guides(&self) -> Vec<NsLayoutGuide> {
        match self.absent {}
    }

    /// `AppKit.NSView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsView {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsView> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSView.window`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "window"))]
    pub fn window(&self) -> Option<NsWindow> {
        match self.absent {}
    }

    /// `AppKit.NSView.superview`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "superview"))]
    pub fn superview(&self) -> Option<NsView> {
        match self.absent {}
    }
}

impl NsView {
    /// `AppKit.NSView.subviews`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subviews"))]
    pub fn subviews(&self) -> Vec<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.subviews`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "subviews", set))]
    pub fn set_subviews(&self, value: &[&NsView]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.isDescendant(of:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "isDescendant(of:)"))]
    pub fn is_descendant(&self, view: &NsView) -> bool {
        let _ = view;
        match self.absent {}
    }

    /// `AppKit.NSView.ancestorShared(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "ancestorShared(with:)"))]
    pub fn ancestor_shared(&self, view: &NsView) -> Option<NsView> {
        let _ = view;
        match self.absent {}
    }

    /// `AppKit.NSView.opaqueAncestor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "opaqueAncestor"))]
    pub fn opaque_ancestor(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// `AppKit.NSView.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden"))]
    pub fn is_hidden(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.isHidden`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isHidden", set))]
    pub fn set_is_hidden(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSView.isHiddenOrHasHiddenAncestor`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "isHiddenOrHasHiddenAncestor")
    )]
    pub fn is_hidden_or_has_hidden_ancestor(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSView.needsToDraw(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "needsToDraw(_:)"))]
    pub fn needs_to_draw(&self, rect: CgRect) -> bool {
        let _ = rect;
        match self.absent {}
    }

    /// `AppKit.NSView.wantsDefaultClipping`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "wantsDefaultClipping"))]
    pub fn wants_default_clipping(&self) -> bool {
        match self.absent {}
    }
}
