// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiPageControlProgress {
    /// `UIKit.UIPageControlProgress.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiPageControlProgressDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPageControlProgress.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiPageControlProgressDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPageControlProgress.currentProgress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentProgress"))]
    pub fn current_progress(&self) -> f32 {
        match self.absent {}
    }

    /// Sets `UIKit.UIPageControlProgress.currentProgress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "currentProgress", set))]
    pub fn set_current_progress(&self, value: f32) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPageControlProgress.isProgressVisible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isProgressVisible"))]
    pub fn is_progress_visible(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIPageControlProgress.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> UiPageControlProgress {
        platform.never()
    }
}

/// `any UIKit.UIPageControlProgressDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIPageControlProgressDelegate")
)]
pub struct AnyUiPageControlProgressDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyUiPageControlProgressDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyUiPageControlProgressDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiPageControlProgressDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiPageControlProgressDelegate {
    /// An object that conforms to `UIKit.UIPageControlProgressDelegate` by `value`'s impl of `UiPageControlProgressDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiPageControlProgressDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiPageControlProgressDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIPageControlProgressDelegate`, which a type conforms to through an adapter: `AnyUiPageControlProgressDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIPageControlProgressDelegate")
)]
pub trait UiPageControlProgressDelegate: Sized + 'static {}

/// `UIKit.UIPageControlTimerProgress`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPageControlTimerProgress")
)]
pub struct UiPageControlTimerProgress {
    pub(crate) absent: Absent,
}

impl Clone for UiPageControlTimerProgress {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiPageControlTimerProgress {
    /// The value as a `UIKit.UIPageControlProgress`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_page_control_progress(&self) -> UiPageControlProgress {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPageControlTimerProgress`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPageControlTimerProgress> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPageControlTimerProgress) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPageControlTimerProgress {
    /// `UIKit.UIPageControlTimerProgress.init(preferredDuration:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(preferredDuration:)"))]
    pub fn with_preferred_duration(
        platform: Platform,
        preferred_duration: f64,
    ) -> UiPageControlTimerProgress {
        let _ = preferred_duration;
        platform.never()
    }

    /// `UIKit.UIPageControlTimerProgress.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiPageControlTimerProgressDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPageControlTimerProgress.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiPageControlTimerProgressDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPageControlTimerProgress.resetsToInitialPageAfterEnd`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "resetsToInitialPageAfterEnd")
    )]
    pub fn resets_to_initial_page_after_end(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIPageControlTimerProgress.resetsToInitialPageAfterEnd`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "resetsToInitialPageAfterEnd", set)
    )]
    pub fn set_resets_to_initial_page_after_end(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPageControlTimerProgress.isRunning`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isRunning"))]
    pub fn is_running(&self) -> bool {
        match self.absent {}
    }

    /// `UIKit.UIPageControlTimerProgress.resumeTimer()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "resumeTimer()"))]
    pub fn resume_timer(&self) {
        match self.absent {}
    }

    /// `UIKit.UIPageControlTimerProgress.pauseTimer()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "pauseTimer()"))]
    pub fn pause_timer(&self) {
        match self.absent {}
    }

    /// `UIKit.UIPageControlTimerProgress.preferredDuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredDuration"))]
    pub fn preferred_duration(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIPageControlTimerProgress.preferredDuration`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredDuration", set))]
    pub fn set_preferred_duration(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

impl UiPageControlTimerProgress {
    /// `UIKit.UIPageControlTimerProgress.setDuration(_:forPage:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setDuration(_:forPage:)"))]
    pub fn set_duration(&self, duration: f64, page: isize) {
        let _ = (duration, page);
        match self.absent {}
    }

    /// `UIKit.UIPageControlTimerProgress.duration(forPage:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "duration(forPage:)"))]
    pub fn duration(&self, page: isize) -> f64 {
        let _ = page;
        match self.absent {}
    }
}
