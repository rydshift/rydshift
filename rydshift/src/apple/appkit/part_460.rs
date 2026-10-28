// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsView {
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
}

impl NsView {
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

    /// `AppKit.NSView.viewDidHide()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewDidHide()"))]
    pub fn view_did_hide(&self) {
        match self.absent {}
    }

    /// `AppKit.NSView.viewDidUnhide()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewDidUnhide()"))]
    pub fn view_did_unhide(&self) {
        match self.absent {}
    }

    /// `AppKit.NSView.addSubview(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addSubview(_:)"))]
    pub fn add_subview(&self, view: &NsView) {
        let _ = view;
        match self.absent {}
    }

    /// `AppKit.NSView.addSubview(_:positioned:relativeTo:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "addSubview(_:positioned:relativeTo:)")
    )]
    pub fn add_subview_positioned_relative_to(
        &self,
        view: &NsView,
        place: NsWindowOrderingMode,
        other_view: Option<&NsView>,
    ) {
        let _ = (view, place, other_view);
        match self.absent {}
    }

    /// `AppKit.NSView.viewWillMove(toWindow:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewWillMove(toWindow:)"))]
    pub fn view_will_move_to_window(&self, new_window: Option<&NsWindow>) {
        let _ = new_window;
        match self.absent {}
    }

    /// `AppKit.NSView.viewDidMoveToWindow()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewDidMoveToWindow()"))]
    pub fn view_did_move_to_window(&self) {
        match self.absent {}
    }
}

impl NsView {
    /// `AppKit.NSView.viewWillMove(toSuperview:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewWillMove(toSuperview:)"))]
    pub fn view_will_move_to_superview(&self, new_superview: Option<&NsView>) {
        let _ = new_superview;
        match self.absent {}
    }

    /// `AppKit.NSView.viewDidMoveToSuperview()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewDidMoveToSuperview()"))]
    pub fn view_did_move_to_superview(&self) {
        match self.absent {}
    }

    /// `AppKit.NSView.didAddSubview(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didAddSubview(_:)"))]
    pub fn did_add_subview(&self, subview: &NsView) {
        let _ = subview;
        match self.absent {}
    }

    /// `AppKit.NSView.willRemoveSubview(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "willRemoveSubview(_:)"))]
    pub fn will_remove_subview(&self, subview: &NsView) {
        let _ = subview;
        match self.absent {}
    }

    /// `AppKit.NSView.removeFromSuperview()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeFromSuperview()"))]
    pub fn remove_from_superview(&self) {
        match self.absent {}
    }

    /// `AppKit.NSView.replaceSubview(_:with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "replaceSubview(_:with:)"))]
    pub fn replace_subview(&self, old_view: &NsView, new_view: &NsView) {
        let _ = (old_view, new_view);
        match self.absent {}
    }

    /// `AppKit.NSView.removeFromSuperviewWithoutNeedingDisplay()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeFromSuperviewWithoutNeedingDisplay()")
    )]
    pub fn remove_from_superview_without_needing_display(&self) {
        match self.absent {}
    }

    /// `AppKit.NSView.viewDidChangeBackingProperties()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "viewDidChangeBackingProperties()")
    )]
    pub fn view_did_change_backing_properties(&self) {
        match self.absent {}
    }

    /// `AppKit.NSView.postsFrameChangedNotifications`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "postsFrameChangedNotifications")
    )]
    pub fn posts_frame_changed_notifications(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSView.postsFrameChangedNotifications`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "postsFrameChangedNotifications", set)
    )]
    pub fn set_posts_frame_changed_notifications(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }
}
