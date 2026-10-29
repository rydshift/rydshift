// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsStackView {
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

    /// `AppKit.NSStackView.setVisibilityPriority(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setVisibilityPriority(_:for:)")
    )]
    pub fn set_visibility_priority(&self, priority: &NsStackViewVisibilityPriority, view: &NsView) {
        let _ = (priority, view);
        match self.absent {}
    }

    /// `AppKit.NSStackView.visibilityPriority(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "visibilityPriority(for:)"))]
    pub fn visibility_priority(&self, view: &NsView) -> NsStackViewVisibilityPriority {
        let _ = view;
        match self.absent {}
    }

    /// `AppKit.NSStackView.clippingResistancePriority(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "clippingResistancePriority(for:)")
    )]
    pub fn clipping_resistance_priority(
        &self,
        orientation: NsLayoutConstraintOrientation,
    ) -> NsLayoutConstraintPriority {
        let _ = orientation;
        match self.absent {}
    }

    /// `AppKit.NSStackView.setClippingResistancePriority(_:for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setClippingResistancePriority(_:for:)")
    )]
    pub fn set_clipping_resistance_priority(
        &self,
        clipping_resistance_priority: &NsLayoutConstraintPriority,
        orientation: NsLayoutConstraintOrientation,
    ) {
        let _ = (clipping_resistance_priority, orientation);
        match self.absent {}
    }

    /// `AppKit.NSStackView.huggingPriority(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "huggingPriority(for:)"))]
    pub fn hugging_priority(
        &self,
        orientation: NsLayoutConstraintOrientation,
    ) -> NsLayoutConstraintPriority {
        let _ = orientation;
        match self.absent {}
    }

    /// `AppKit.NSStackView.setHuggingPriority(_:for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setHuggingPriority(_:for:)"))]
    pub fn set_hugging_priority(
        &self,
        hugging_priority: &NsLayoutConstraintPriority,
        orientation: NsLayoutConstraintOrientation,
    ) {
        let _ = (hugging_priority, orientation);
        match self.absent {}
    }

    /// `AppKit.NSStackView.addView(_:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addView(_:in:)"))]
    pub fn add_view(&self, view: &NsView, gravity: NsStackViewGravity) {
        let _ = (view, gravity);
        match self.absent {}
    }

    /// `AppKit.NSStackView.insertView(_:at:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertView(_:at:in:)"))]
    pub fn insert_view(&self, view: &NsView, index: isize, gravity: NsStackViewGravity) {
        let _ = (view, index, gravity);
        match self.absent {}
    }
}

impl NsStackView {
    /// `AppKit.NSStackView.removeView(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeView(_:)"))]
    pub fn remove_view(&self, view: &NsView) {
        let _ = view;
        match self.absent {}
    }

    /// `AppKit.NSStackView.views(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "views(in:)"))]
    pub fn views_in(&self, gravity: NsStackViewGravity) -> Vec<NsView> {
        let _ = gravity;
        match self.absent {}
    }

    /// `AppKit.NSStackView.setViews(_:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setViews(_:in:)"))]
    pub fn set_views(&self, views: &[&NsView], gravity: NsStackViewGravity) {
        let _ = (views, gravity);
        match self.absent {}
    }

    /// `AppKit.NSStackView.views`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "views"))]
    pub fn views(&self) -> Vec<NsView> {
        match self.absent {}
    }

    /// `AppKit.NSStackView.useDefaultSpacing`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "useDefaultSpacing"))]
    pub fn use_default_spacing(main: MainThread) -> f64 {
        main.never()
    }

    /// `AppKit.NSStackView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsStackView {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSStackView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsStackView> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSStackView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsStackView {
        main.never()
    }
}

/// `any AppKit.NSStackViewDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSStackViewDelegate")
)]
pub struct AnyNsStackViewDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsStackViewDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsStackViewDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsStackViewDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsStackViewDelegate {
    /// An object that conforms to `AppKit.NSStackViewDelegate` by `value`'s impl of `NsStackViewDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsStackViewDelegate>(main: MainThread, value: T) -> AnyNsStackViewDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSStackViewDelegate`, which a type conforms to through an adapter: `AnyNsStackViewDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSStackViewDelegate"))]
pub trait NsStackViewDelegate: Sized + 'static {
    /// `AppKit.NSStackViewDelegate.stackView(_:didReattach:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "stackView(_:didReattach:)")
    )]
    fn stack_view_did_reattach(
        &self,
        main: MainThread,
        stack_view: NsStackView,
        views: Vec<NsView>,
    ) {
        let _ = (stack_view, views);
        main.never()
    }

    /// `AppKit.NSStackViewDelegate.stackView(_:willDetach:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "stackView(_:willDetach:)")
    )]
    fn stack_view_will_detach(
        &self,
        main: MainThread,
        stack_view: NsStackView,
        views: Vec<NsView>,
    ) {
        let _ = (stack_view, views);
        main.never()
    }
}

/// `AppKit.NSStackView.Distribution`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSStackView.Distribution")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsStackViewDistribution(pub isize);
