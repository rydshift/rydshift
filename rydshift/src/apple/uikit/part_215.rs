// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `UIKit.UIPageViewController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPageViewController", main_actor)
)]
pub struct UiPageViewController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPageViewController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPageViewController {
    /// The value as a `UIKit.UIViewController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view_controller(&self) -> UiViewController {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPageViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPageViewController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPageViewController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPageViewController {
    /// `UIKit.UIPageViewController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiPageViewController> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIPageViewController.transitionStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "transitionStyle"))]
    pub fn transition_style(&self) -> UiPageViewControllerTransitionStyle {
        match self.absent {}
    }

    /// `UIKit.UIPageViewController.navigationOrientation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "navigationOrientation"))]
    pub fn navigation_orientation(&self) -> UiPageViewControllerNavigationOrientation {
        match self.absent {}
    }

    /// `UIKit.UIPageViewController.spineLocation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "spineLocation"))]
    pub fn spine_location(&self) -> UiPageViewControllerSpineLocation {
        match self.absent {}
    }

    /// `UIKit.UIPageViewController.isDoubleSided`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDoubleSided"))]
    pub fn is_double_sided(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIPageViewController.isDoubleSided`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isDoubleSided", set))]
    pub fn set_is_double_sided(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPageViewController.gestureRecognizers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "gestureRecognizers"))]
    pub fn gesture_recognizers(&self) -> Vec<UiGestureRecognizer> {
        match self.absent {}
    }

    /// `UIKit.UIPageViewController.viewControllers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "viewControllers"))]
    pub fn view_controllers(&self) -> Option<Vec<UiViewController>> {
        match self.absent {}
    }

    /// `UIKit.UIPageViewController.init(nibName:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nibName:bundle:)"))]
    pub fn with_nib_name_bundle(
        main: MainThread,
        nib_name_or_nil: Option<&str>,
        nib_bundle_or_nil: Option<&Bundle>,
    ) -> UiPageViewController {
        let _ = (nib_name_or_nil, nib_bundle_or_nil);
        main.never()
    }

    /// `UIKit.UIPageViewController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPageViewController {
        main.never()
    }
}

/// `UIKit.UIPageViewController.NavigationDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIPageViewController.NavigationDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiPageViewControllerNavigationDirection {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "forward"))]
    Forward,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "reverse"))]
    Reverse,
}

/// `UIKit.UIPageViewController.NavigationOrientation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIPageViewController.NavigationOrientation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiPageViewControllerNavigationOrientation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "horizontal"))]
    Horizontal,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "vertical"))]
    Vertical,
}
