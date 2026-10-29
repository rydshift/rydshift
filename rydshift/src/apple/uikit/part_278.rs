// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiPageViewControllerNavigationDirection {
    /// `UIKit.UIPageViewController.NavigationDirection.forward`.
    pub const FORWARD: UiPageViewControllerNavigationDirection =
        UiPageViewControllerNavigationDirection(0);

    /// `UIKit.UIPageViewController.NavigationDirection.reverse`.
    pub const REVERSE: UiPageViewControllerNavigationDirection =
        UiPageViewControllerNavigationDirection(1);
}

/// `UIKit.UIPageViewController.NavigationOrientation`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIPageViewController.NavigationOrientation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiPageViewControllerNavigationOrientation(pub isize);

impl UiPageViewControllerNavigationOrientation {
    /// `UIKit.UIPageViewController.NavigationOrientation.horizontal`.
    pub const HORIZONTAL: UiPageViewControllerNavigationOrientation =
        UiPageViewControllerNavigationOrientation(0);

    /// `UIKit.UIPageViewController.NavigationOrientation.vertical`.
    pub const VERTICAL: UiPageViewControllerNavigationOrientation =
        UiPageViewControllerNavigationOrientation(1);
}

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
    rydshift_tool::apple(raw = "UIKit.UIPageViewController.SpineLocation")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiPageViewControllerSpineLocation(pub isize);

impl UiPageViewControllerSpineLocation {
    /// `UIKit.UIPageViewController.SpineLocation.none`.
    pub const NONE: UiPageViewControllerSpineLocation = UiPageViewControllerSpineLocation(0);

    /// `UIKit.UIPageViewController.SpineLocation.min`.
    pub const MIN: UiPageViewControllerSpineLocation = UiPageViewControllerSpineLocation(1);

    /// `UIKit.UIPageViewController.SpineLocation.mid`.
    pub const MID: UiPageViewControllerSpineLocation = UiPageViewControllerSpineLocation(2);

    /// `UIKit.UIPageViewController.SpineLocation.max`.
    pub const MAX: UiPageViewControllerSpineLocation = UiPageViewControllerSpineLocation(3);
}

/// `UIKit.UIPageViewController.TransitionStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIPageViewController.TransitionStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiPageViewControllerTransitionStyle(pub isize);

impl UiPageViewControllerTransitionStyle {
    /// `UIKit.UIPageViewController.TransitionStyle.pageCurl`.
    pub const PAGE_CURL: UiPageViewControllerTransitionStyle =
        UiPageViewControllerTransitionStyle(0);

    /// `UIKit.UIPageViewController.TransitionStyle.scroll`.
    pub const SCROLL: UiPageViewControllerTransitionStyle = UiPageViewControllerTransitionStyle(1);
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
