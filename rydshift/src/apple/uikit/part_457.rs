// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiView {
    /// `UIKit.UIView.addGestureRecognizer(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addGestureRecognizer(_:)"))]
    pub fn add_gesture_recognizer(&self, gesture_recognizer: &UiGestureRecognizer) {
        let _ = gesture_recognizer;
        match self.absent {}
    }

    /// `UIKit.UIView.removeGestureRecognizer(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeGestureRecognizer(_:)"))]
    pub fn remove_gesture_recognizer(&self, gesture_recognizer: &UiGestureRecognizer) {
        let _ = gesture_recognizer;
        match self.absent {}
    }

    /// `UIKit.UIView.gestureRecognizerShouldBegin(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "gestureRecognizerShouldBegin(_:)")
    )]
    pub fn gesture_recognizer_should_begin(
        &self,
        gesture_recognizer: &UiGestureRecognizer,
    ) -> bool {
        let _ = gesture_recognizer;
        match self.absent {}
    }

    /// `UIKit.UIView.addMotionEffect(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addMotionEffect(_:)"))]
    pub fn add_motion_effect(&self, effect: &UiMotionEffect) {
        let _ = effect;
        match self.absent {}
    }

    /// `UIKit.UIView.removeMotionEffect(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeMotionEffect(_:)"))]
    pub fn remove_motion_effect(&self, effect: &UiMotionEffect) {
        let _ = effect;
        match self.absent {}
    }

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
}

impl UiView {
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
}
