// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsStackView {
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
}

impl NsStackView {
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

/// `AppKit.NSStackView.Distribution`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSStackView.Distribution")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsStackViewDistribution {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "gravityAreas"))]
    GravityAreas,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fill"))]
    Fill,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fillEqually"))]
    FillEqually,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "fillProportionally"))]
    FillProportionally,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "equalSpacing"))]
    EqualSpacing,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "equalCentering"))]
    EqualCentering,
}

/// `AppKit.NSStackView.Gravity`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSStackView.Gravity"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsStackViewGravity {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "top"))]
    Top,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "center"))]
    Center,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "bottom"))]
    Bottom,
}

/// `AppKit.NSStackView.VisibilityPriority`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSStackView.VisibilityPriority")
)]
pub struct NsStackViewVisibilityPriority {
    pub(crate) absent: Absent,
}

impl Clone for NsStackViewVisibilityPriority {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsStackViewVisibilityPriority {
    /// `AppKit.NSStackView.VisibilityPriority.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)", main_actor))]
    pub fn new(main: MainThread, raw_value: f32) -> NsStackViewVisibilityPriority {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSStackView.VisibilityPriority.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: f32) -> NsStackViewVisibilityPriority {
        let _ = raw_value;
        main.never()
    }

    /// `AppKit.NSStackView.VisibilityPriority.mustHold`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "mustHold", main_actor)
    )]
    pub fn must_hold(main: MainThread) -> NsStackViewVisibilityPriority {
        main.never()
    }

    /// `AppKit.NSStackView.VisibilityPriority.detachOnlyIfNecessary`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "detachOnlyIfNecessary", main_actor)
    )]
    pub fn detach_only_if_necessary(main: MainThread) -> NsStackViewVisibilityPriority {
        main.never()
    }

    /// `AppKit.NSStackView.VisibilityPriority.notVisible`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "notVisible", main_actor)
    )]
    pub fn not_visible(main: MainThread) -> NsStackViewVisibilityPriority {
        main.never()
    }
}
