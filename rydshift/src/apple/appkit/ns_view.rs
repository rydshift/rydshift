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
    /// `AppKit.NSView.reflectScrolledClipView(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "reflectScrolledClipView(_:)"))]
    pub fn reflect_scrolled_clip_view(&self, clip_view: &NsClipView) {
        let _ = clip_view;
        match self.absent {}
    }

    /// `AppKit.NSView.scroll(_:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "scroll(_:to:)"))]
    pub fn scroll_to(&self, clip_view: &NsClipView, point: CgPoint) {
        let _ = (clip_view, point);
        match self.absent {}
    }

    /// `AppKit.NSView.leadingAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leadingAnchor"))]
    pub fn leading_anchor(&self) -> NsLayoutXAxisAnchor {
        match self.absent {}
    }

    /// `AppKit.NSView.trailingAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "trailingAnchor"))]
    pub fn trailing_anchor(&self) -> NsLayoutXAxisAnchor {
        match self.absent {}
    }

    /// `AppKit.NSView.leftAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "leftAnchor"))]
    pub fn left_anchor(&self) -> NsLayoutXAxisAnchor {
        match self.absent {}
    }

    /// `AppKit.NSView.rightAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rightAnchor"))]
    pub fn right_anchor(&self) -> NsLayoutXAxisAnchor {
        match self.absent {}
    }

    /// `AppKit.NSView.topAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "topAnchor"))]
    pub fn top_anchor(&self) -> NsLayoutYAxisAnchor {
        match self.absent {}
    }

    /// `AppKit.NSView.bottomAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "bottomAnchor"))]
    pub fn bottom_anchor(&self) -> NsLayoutYAxisAnchor {
        match self.absent {}
    }

    /// `AppKit.NSView.widthAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "widthAnchor"))]
    pub fn width_anchor(&self) -> NsLayoutDimension {
        match self.absent {}
    }

    /// `AppKit.NSView.heightAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "heightAnchor"))]
    pub fn height_anchor(&self) -> NsLayoutDimension {
        match self.absent {}
    }
}

impl NsView {
    /// `AppKit.NSView.centerXAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "centerXAnchor"))]
    pub fn center_x_anchor(&self) -> NsLayoutXAxisAnchor {
        match self.absent {}
    }

    /// `AppKit.NSView.centerYAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "centerYAnchor"))]
    pub fn center_y_anchor(&self) -> NsLayoutYAxisAnchor {
        match self.absent {}
    }

    /// `AppKit.NSView.firstBaselineAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "firstBaselineAnchor"))]
    pub fn first_baseline_anchor(&self) -> NsLayoutYAxisAnchor {
        match self.absent {}
    }

    /// `AppKit.NSView.lastBaselineAnchor`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "lastBaselineAnchor"))]
    pub fn last_baseline_anchor(&self) -> NsLayoutYAxisAnchor {
        match self.absent {}
    }

    /// `AppKit.NSView.constraints`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "constraints"))]
    pub fn constraints(&self) -> Vec<NsLayoutConstraint> {
        match self.absent {}
    }

    /// `AppKit.NSView.addConstraint(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addConstraint(_:)"))]
    pub fn add_constraint(&self, constraint: &NsLayoutConstraint) {
        let _ = constraint;
        match self.absent {}
    }

    /// `AppKit.NSView.addConstraints(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addConstraints(_:)"))]
    pub fn add_constraints(&self, constraints: &[&NsLayoutConstraint]) {
        let _ = constraints;
        match self.absent {}
    }

    /// `AppKit.NSView.removeConstraint(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeConstraint(_:)"))]
    pub fn remove_constraint(&self, constraint: &NsLayoutConstraint) {
        let _ = constraint;
        match self.absent {}
    }

    /// `AppKit.NSView.removeConstraints(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeConstraints(_:)"))]
    pub fn remove_constraints(&self, constraints: &[&NsLayoutConstraint]) {
        let _ = constraints;
        match self.absent {}
    }

    /// `AppKit.NSView.updateConstraintsForSubtreeIfNeeded()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "updateConstraintsForSubtreeIfNeeded()")
    )]
    pub fn update_constraints_for_subtree_if_needed(&self) {
        match self.absent {}
    }
}
