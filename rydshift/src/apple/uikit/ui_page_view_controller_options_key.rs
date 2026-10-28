// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIPageViewController.OptionsKey`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIPageViewController.OptionsKey")
)]
pub struct UiPageViewControllerOptionsKey {
    pub(crate) absent: Absent,
}

impl Clone for UiPageViewControllerOptionsKey {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiPageViewControllerOptionsKey {
    /// `UIKit.UIPageViewController.OptionsKey.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)", main_actor))]
    pub fn with_raw_value(main: MainThread, raw_value: &str) -> UiPageViewControllerOptionsKey {
        let _ = raw_value;
        main.never()
    }

    /// `UIKit.UIPageViewController.OptionsKey.spineLocation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "spineLocation", main_actor)
    )]
    pub fn spine_location(main: MainThread) -> UiPageViewControllerOptionsKey {
        main.never()
    }

    /// `UIKit.UIPageViewController.OptionsKey.interPageSpacing`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "interPageSpacing", main_actor)
    )]
    pub fn inter_page_spacing(main: MainThread) -> UiPageViewControllerOptionsKey {
        main.never()
    }
}

/// `UIKit.UIPageViewController.SpineLocation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIPageViewController.SpineLocation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiPageViewControllerSpineLocation {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "min"))]
    Min,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "mid"))]
    Mid,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "max"))]
    Max,
}

/// `UIKit.UIPageViewController.TransitionStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIPageViewController.TransitionStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiPageViewControllerTransitionStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "pageCurl"))]
    PageCurl,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "scroll"))]
    Scroll,
}

/// `UIKit.UIPanGestureRecognizer`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIPanGestureRecognizer", main_actor)
)]
pub struct UiPanGestureRecognizer {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiPanGestureRecognizer {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiPanGestureRecognizer {
    /// The value as a `UIKit.UIGestureRecognizer`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_gesture_recognizer(&self) -> UiGestureRecognizer {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIPanGestureRecognizer`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiPanGestureRecognizer> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiPanGestureRecognizer) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiPanGestureRecognizer {
    /// `UIKit.UIPanGestureRecognizer.minimumNumberOfTouches`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "minimumNumberOfTouches"))]
    pub fn minimum_number_of_touches(&self) -> isize {
        match self.absent {}
    }

    /// Sets `UIKit.UIPanGestureRecognizer.minimumNumberOfTouches`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "minimumNumberOfTouches", set)
    )]
    pub fn set_minimum_number_of_touches(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPanGestureRecognizer.maximumNumberOfTouches`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "maximumNumberOfTouches"))]
    pub fn maximum_number_of_touches(&self) -> isize {
        match self.absent {}
    }

    /// Sets `UIKit.UIPanGestureRecognizer.maximumNumberOfTouches`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "maximumNumberOfTouches", set)
    )]
    pub fn set_maximum_number_of_touches(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPanGestureRecognizer.translation(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "translation(in:)"))]
    pub fn translation(&self, view: Option<&UiView>) -> CgPoint {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIPanGestureRecognizer.setTranslation(_:in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setTranslation(_:in:)"))]
    pub fn set_translation(&self, translation: CgPoint, view: Option<&UiView>) {
        let _ = (translation, view);
        match self.absent {}
    }

    /// `UIKit.UIPanGestureRecognizer.velocity(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "velocity(in:)"))]
    pub fn velocity(&self, view: Option<&UiView>) -> CgPoint {
        let _ = view;
        match self.absent {}
    }

    /// `UIKit.UIPanGestureRecognizer.allowedScrollTypesMask`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowedScrollTypesMask"))]
    pub fn allowed_scroll_types_mask(&self) -> UiScrollTypeMask {
        match self.absent {}
    }

    /// Sets `UIKit.UIPanGestureRecognizer.allowedScrollTypesMask`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowedScrollTypesMask", set)
    )]
    pub fn set_allowed_scroll_types_mask(&self, value: &UiScrollTypeMask) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPanGestureRecognizer.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiPanGestureRecognizer {
        main.never()
    }
}

impl UiPanGestureRecognizer {
    /// `UIKit.UIPanGestureRecognizer.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiPanGestureRecognizer> {
        let _ = coder;
        main.never()
    }
}
