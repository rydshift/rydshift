// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl AnyUiPageViewControllerDelegate {
    /// An object that conforms to `UIKit.UIPageViewControllerDelegate` by `value`'s impl of `UiPageViewControllerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiPageViewControllerDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiPageViewControllerDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIPageViewControllerDelegate`, which a type conforms to through an adapter: `AnyUiPageViewControllerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIPageViewControllerDelegate")
)]
pub trait UiPageViewControllerDelegate: Sized + 'static {
    optional_requirement!("pageViewController(_:didFinishAnimating:previousViewControllers:transitionCompleted:)" fn page_view_controller_did_finish_animating_previous_view_controllers_transition_completed(&self, main: MainThread, page_view_controller: UiPageViewController, finished: bool, previous_view_controllers: Vec<UiViewController>, completed: bool));
    optional_requirement!("pageViewControllerPreferredInterfaceOrientationForPresentation(_:)" fn page_view_controller_preferred_interface_orientation_for_presentation(&self, main: MainThread, page_view_controller: UiPageViewController) -> UiInterfaceOrientation);
    optional_requirement!("pageViewController(_:spineLocationFor:)" fn page_view_controller_spine_location_for(&self, main: MainThread, page_view_controller: UiPageViewController, orientation: UiInterfaceOrientation) -> UiPageViewControllerSpineLocation);
    optional_requirement!("pageViewControllerSupportedInterfaceOrientations(_:)" fn page_view_controller_supported_interface_orientations(&self, main: MainThread, page_view_controller: UiPageViewController) -> UiInterfaceOrientationMask);
    optional_requirement!("pageViewController(_:willTransitionTo:)" fn page_view_controller_will_transition_to(&self, main: MainThread, page_view_controller: UiPageViewController, pending_view_controllers: Vec<UiViewController>));
}

/// `UIKit.UIPageViewController.NavigationDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIPageViewController.NavigationDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiPageViewControllerNavigationDirection(pub isize);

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
