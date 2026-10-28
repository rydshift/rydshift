// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSAnimation`.
#[cfg_attr(rydshift, rydshift_tool::apple(class = "AppKit.NSAnimation"))]
pub struct NsAnimation {
    pub(crate) absent: Absent,
}

impl Clone for NsAnimation {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsAnimation {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSAnimation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsAnimation> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsAnimation) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsAnimation {
    /// `AppKit.NSAnimation.init(duration:animationCurve:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(duration:animationCurve:)")
    )]
    pub fn with_duration_animation_curve(
        platform: Platform,
        duration: f64,
        animation_curve: NsAnimationCurve,
    ) -> NsAnimation {
        let _ = (duration, animation_curve);
        platform.never()
    }

    /// `AppKit.NSAnimation.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(platform: Platform, coder: &NsCoder) -> Option<NsAnimation> {
        let _ = coder;
        platform.never()
    }

    /// `AppKit.NSAnimation.start()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "start()"))]
    pub fn start(&self) {
        match self.absent {}
    }

    /// `AppKit.NSAnimation.stop()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "stop()"))]
    pub fn stop(&self) {
        match self.absent {}
    }

    /// `AppKit.NSAnimation.isAnimating`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isAnimating"))]
    pub fn is_animating(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSAnimation.duration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "duration"))]
    pub fn duration(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `AppKit.NSAnimation.duration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "duration", set))]
    pub fn set_duration(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSAnimation.animationBlockingMode`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animationBlockingMode"))]
    pub fn animation_blocking_mode(&self) -> NsAnimationBlockingMode {
        match self.absent {}
    }

    /// Sets `AppKit.NSAnimation.animationBlockingMode`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "animationBlockingMode", set)
    )]
    pub fn set_animation_blocking_mode(&self, value: NsAnimationBlockingMode) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSAnimation.frameRate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frameRate"))]
    pub fn frame_rate(&self) -> f32 {
        match self.absent {}
    }
}

impl NsAnimation {
    /// Sets `AppKit.NSAnimation.frameRate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "frameRate", set))]
    pub fn set_frame_rate(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSAnimation.animationCurve`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animationCurve"))]
    pub fn animation_curve(&self) -> NsAnimationCurve {
        match self.absent {}
    }

    /// Sets `AppKit.NSAnimation.animationCurve`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "animationCurve", set))]
    pub fn set_animation_curve(&self, value: NsAnimationCurve) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSAnimation.currentValue`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentValue"))]
    pub fn current_value(&self) -> f32 {
        match self.absent {}
    }

    /// `AppKit.NSAnimation.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyNsAnimationDelegate> {
        match self.absent {}
    }

    /// Sets `AppKit.NSAnimation.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyNsAnimationDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSAnimation.progressMarks`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "progressMarks"))]
    pub fn progress_marks(&self) -> Vec<NsNumber> {
        match self.absent {}
    }

    /// Sets `AppKit.NSAnimation.progressMarks`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "progressMarks", set))]
    pub fn set_progress_marks(&self, value: &[&NsNumber]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSAnimation.clearStart()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "clearStart()"))]
    pub fn clear_start(&self) {
        match self.absent {}
    }

    /// `AppKit.NSAnimation.clearStop()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "clearStop()"))]
    pub fn clear_stop(&self) {
        match self.absent {}
    }
}

impl NsAnimation {
    /// `AppKit.NSAnimation.runLoopModesForAnimating`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "runLoopModesForAnimating"))]
    pub fn run_loop_modes_for_animating(&self) -> Option<Vec<RunLoopMode>> {
        match self.absent {}
    }

    /// `AppKit.NSAnimation.progressMarkNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "progressMarkNotification")
    )]
    pub fn progress_mark_notification(platform: Platform) -> NsNotificationName {
        platform.never()
    }

    /// `AppKit.NSAnimation.progressMarkUserInfoKey`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "progressMarkUserInfoKey")
    )]
    pub fn progress_mark_user_info_key(platform: Platform) -> String {
        platform.never()
    }

    /// `AppKit.NSAnimation.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsAnimation {
        platform.never()
    }

    /// `AppKit.NSAnimation.encode(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "encode(with:)"))]
    pub fn encode(&self, coder: &NsCoder) {
        let _ = coder;
        match self.absent {}
    }
}

/// `AppKit.NSAnimation.BlockingMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSAnimation.BlockingMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsAnimationBlockingMode(pub usize);
