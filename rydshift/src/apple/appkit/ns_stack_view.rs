// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSStackView`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSStackView", main_actor)
)]
pub struct NsStackView {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsStackView {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsStackView {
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

    /// The value, where `object` is a `AppKit.NSStackView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsStackView> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsStackView) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsStackView {
    /// `AppKit.NSStackView.init(views:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(views:)"))]
    pub fn with_views(main: MainThread, views: &[&NsView]) -> NsStackView {
        let _ = views;
        main.never()
    }

    /// `AppKit.NSStackView.orientation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "orientation"))]
    pub fn orientation(&self) -> NsUserInterfaceLayoutOrientation {
        match self.absent {}
    }

    /// Sets `AppKit.NSStackView.orientation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "orientation", set))]
    pub fn set_orientation(&self, value: NsUserInterfaceLayoutOrientation) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSStackView.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment"))]
    pub fn alignment(&self) -> NsLayoutConstraintAttribute {
        match self.absent {}
    }

    /// Sets `AppKit.NSStackView.alignment`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignment", set))]
    pub fn set_alignment(&self, value: NsLayoutConstraintAttribute) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSStackView.edgeInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "edgeInsets"))]
    pub fn edge_insets(&self) -> NsEdgeInsets {
        match self.absent {}
    }

    /// Sets `AppKit.NSStackView.edgeInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "edgeInsets", set))]
    pub fn set_edge_insets(&self, value: NsEdgeInsets) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSStackView.distribution`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "distribution"))]
    pub fn distribution(&self) -> NsStackViewDistribution {
        match self.absent {}
    }

    /// Sets `AppKit.NSStackView.distribution`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "distribution", set))]
    pub fn set_distribution(&self, value: NsStackViewDistribution) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSStackView.spacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "spacing"))]
    pub fn spacing(&self) -> f64 {
        match self.absent {}
    }
}

impl NsStackView {
    /// Sets `AppKit.NSStackView.spacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "spacing", set))]
    pub fn set_spacing(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSStackView.setCustomSpacing(_:after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setCustomSpacing(_:after:)"))]
    pub fn set_custom_spacing(&self, spacing: f64, view: &NsView) {
        let _ = (spacing, view);
        match self.absent {}
    }

    /// `AppKit.NSStackView.customSpacing(after:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "customSpacing(after:)"))]
    pub fn custom_spacing(&self, view: &NsView) -> f64 {
        let _ = view;
        match self.absent {}
    }

    /// `AppKit.NSStackView.detachesHiddenViews`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "detachesHiddenViews"))]
    pub fn detaches_hidden_views(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSStackView.detachesHiddenViews`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "detachesHiddenViews", set))]
    pub fn set_detaches_hidden_views(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSStackView.arrangedSubviews`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "arrangedSubviews"))]
    pub fn arranged_subviews(&self) -> Vec<NsView> {
        match self.absent {}
    }

    /// `AppKit.NSStackView.addArrangedSubview(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addArrangedSubview(_:)"))]
    pub fn add_arranged_subview(&self, view: &NsView) {
        let _ = view;
        match self.absent {}
    }

    /// `AppKit.NSStackView.insertArrangedSubview(_:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insertArrangedSubview(_:at:)")
    )]
    pub fn insert_arranged_subview(&self, view: &NsView, index: isize) {
        let _ = (view, index);
        match self.absent {}
    }

    /// `AppKit.NSStackView.removeArrangedSubview(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeArrangedSubview(_:)"))]
    pub fn remove_arranged_subview(&self, view: &NsView) {
        let _ = view;
        match self.absent {}
    }

    /// `AppKit.NSStackView.detachedViews`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "detachedViews"))]
    pub fn detached_views(&self) -> Vec<NsView> {
        match self.absent {}
    }
}
