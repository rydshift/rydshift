// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiView {
    /// `UIKit.UIView.motionEffects`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "motionEffects"))]
    pub fn motion_effects(&self) -> Vec<UiMotionEffect> {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.motionEffects`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "motionEffects", set))]
    pub fn set_motion_effects(&self, value: &[&UiMotionEffect]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.constraints`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "constraints"))]
    pub fn constraints(&self) -> Vec<NsLayoutConstraint> {
        match self.absent {}
    }

    /// `UIKit.UIView.addConstraint(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addConstraint(_:)"))]
    pub fn add_constraint(&self, constraint: &NsLayoutConstraint) {
        let _ = constraint;
        match self.absent {}
    }

    /// `UIKit.UIView.addConstraints(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addConstraints(_:)"))]
    pub fn add_constraints(&self, constraints: &[&NsLayoutConstraint]) {
        let _ = constraints;
        match self.absent {}
    }

    /// `UIKit.UIView.removeConstraint(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeConstraint(_:)"))]
    pub fn remove_constraint(&self, constraint: &NsLayoutConstraint) {
        let _ = constraint;
        match self.absent {}
    }

    /// `UIKit.UIView.removeConstraints(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeConstraints(_:)"))]
    pub fn remove_constraints(&self, constraints: &[&NsLayoutConstraint]) {
        let _ = constraints;
        match self.absent {}
    }

    /// `UIKit.UIView.updateConstraintsIfNeeded()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateConstraintsIfNeeded()"))]
    pub fn update_constraints_if_needed(&self) {
        match self.absent {}
    }

    /// `UIKit.UIView.updateConstraints()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateConstraints()"))]
    pub fn update_constraints(&self) {
        match self.absent {}
    }

    /// `UIKit.UIView.needsUpdateConstraints()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "needsUpdateConstraints()"))]
    pub fn needs_update_constraints(&self) -> bool {
        match self.absent {}
    }
}

impl UiView {
    /// `UIKit.UIView.setNeedsUpdateConstraints()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setNeedsUpdateConstraints()"))]
    pub fn set_needs_update_constraints(&self) {
        match self.absent {}
    }

    /// `UIKit.UIView.translatesAutoresizingMaskIntoConstraints`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "translatesAutoresizingMaskIntoConstraints")
    )]
    pub fn translates_autoresizing_mask_into_constraints(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.translatesAutoresizingMaskIntoConstraints`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "translatesAutoresizingMaskIntoConstraints", set)
    )]
    pub fn set_translates_autoresizing_mask_into_constraints(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.requiresConstraintBasedLayout`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "requiresConstraintBasedLayout")
    )]
    pub fn requires_constraint_based_layout(main: MainThread) -> bool {
        main.never()
    }

    /// `UIKit.UIView.alignmentRect(forFrame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "alignmentRect(forFrame:)"))]
    pub fn alignment_rect(&self, frame: CgRect) -> CgRect {
        let _ = frame;
        match self.absent {}
    }

    /// `UIKit.UIView.frame(forAlignmentRect:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "frame(forAlignmentRect:)"))]
    pub fn frame_for_alignment_rect(&self, alignment_rect: CgRect) -> CgRect {
        let _ = alignment_rect;
        match self.absent {}
    }

    /// `UIKit.UIView.alignmentRectInsets`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "alignmentRectInsets"))]
    pub fn alignment_rect_insets(&self) -> UiEdgeInsets {
        match self.absent {}
    }

    /// `UIKit.UIView.forFirstBaselineLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "forFirstBaselineLayout"))]
    pub fn for_first_baseline_layout(&self) -> UiView {
        match self.absent {}
    }

    /// `UIKit.UIView.forLastBaselineLayout`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "forLastBaselineLayout"))]
    pub fn for_last_baseline_layout(&self) -> UiView {
        match self.absent {}
    }

    /// `UIKit.UIView.intrinsicContentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "intrinsicContentSize"))]
    pub fn intrinsic_content_size(&self) -> CgSize {
        match self.absent {}
    }
}
