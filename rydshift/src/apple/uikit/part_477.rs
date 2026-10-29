// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiView {
    /// `UIKit.UIView.setAnimationsEnabled(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "setAnimationsEnabled(_:)")
    )]
    pub fn set_animations_enabled(main: MainThread, enabled: bool) {
        let _ = enabled;
        main.never()
    }

    /// `UIKit.UIView.areAnimationsEnabled`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "areAnimationsEnabled")
    )]
    pub fn are_animations_enabled(main: MainThread) -> bool {
        main.never()
    }

    /// `UIKit.UIView.performWithoutAnimation(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "performWithoutAnimation(_:)", callback = "during")
    )]
    pub fn perform_without_animation(
        main: MainThread,
        actions_without_animation: Box<dyn FnMut()>,
    ) {
        let _ = actions_without_animation;
        main.never()
    }

    /// `UIKit.UIView.inheritedAnimationDuration`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "inheritedAnimationDuration")
    )]
    pub fn inherited_animation_duration(main: MainThread) -> f64 {
        main.never()
    }

    /// `UIKit.UIView.animate(withDuration:animations:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "animate(withDuration:animations:)",
            callback = "main"
        )
    )]
    pub fn animate(main: MainThread, duration: f64, animations: Box<dyn FnMut()>) {
        let _ = (duration, animations);
        main.never()
    }

    /// `UIKit.UIView.modifyAnimations(withRepeatCount:autoreverses:animations:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "modifyAnimations(withRepeatCount:autoreverses:animations:)",
            callback = "during"
        )
    )]
    pub fn modify_animations(
        main: MainThread,
        count: f64,
        autoreverses: bool,
        animations: Box<dyn FnMut()>,
    ) {
        let _ = (count, autoreverses, animations);
        main.never()
    }

    /// `UIKit.UIView.addKeyframe(withRelativeStartTime:relativeDuration:animations:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            static_method = "addKeyframe(withRelativeStartTime:relativeDuration:animations:)",
            callback = "main"
        )
    )]
    pub fn add_keyframe(
        main: MainThread,
        frame_start_time: f64,
        frame_duration: f64,
        animations: Box<dyn FnMut()>,
    ) {
        let _ = (frame_start_time, frame_duration, animations);
        main.never()
    }

    /// `UIKit.UIView.gestureRecognizers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "gestureRecognizers"))]
    pub fn gesture_recognizers(&self) -> Option<Vec<UiGestureRecognizer>> {
        match self.absent {}
    }

    /// Sets `UIKit.UIView.gestureRecognizers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "gestureRecognizers", set))]
    pub fn set_gesture_recognizers(&self, value: Option<&[&UiGestureRecognizer]>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIView.addGestureRecognizer(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addGestureRecognizer(_:)"))]
    pub fn add_gesture_recognizer(&self, gesture_recognizer: &UiGestureRecognizer) {
        let _ = gesture_recognizer;
        match self.absent {}
    }
}

impl UiView {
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

    /// `UIKit.UIView.removeConstraint(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeConstraint(_:)"))]
    pub fn remove_constraint(&self, constraint: &NsLayoutConstraint) {
        let _ = constraint;
        match self.absent {}
    }
}
