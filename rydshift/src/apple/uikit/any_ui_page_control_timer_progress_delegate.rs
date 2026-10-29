// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.UIPageControlTimerProgressDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIPageControlTimerProgressDelegate")
)]
pub struct AnyUiPageControlTimerProgressDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyUiPageControlTimerProgressDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyUiPageControlTimerProgressDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiPageControlTimerProgressDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiPageControlTimerProgressDelegate {
    /// An object that conforms to `UIKit.UIPageControlTimerProgressDelegate` by `value`'s impl of `UiPageControlTimerProgressDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiPageControlTimerProgressDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiPageControlTimerProgressDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIPageControlTimerProgressDelegate`, which a type conforms to through an adapter: `AnyUiPageControlTimerProgressDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIPageControlTimerProgressDelegate")
)]
pub trait UiPageControlTimerProgressDelegate: Sized + 'static {}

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

    /// `UIKit.UIPageViewController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate"))]
    pub fn delegate(&self) -> Option<AnyUiPageViewControllerDelegate> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPageViewController.delegate`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "delegate", set))]
    pub fn set_delegate(&self, value: Option<&AnyUiPageViewControllerDelegate>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIPageViewController.dataSource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dataSource"))]
    pub fn data_source(&self) -> Option<AnyUiPageViewControllerDataSource> {
        match self.absent {}
    }

    /// Sets `UIKit.UIPageViewController.dataSource`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "dataSource", set))]
    pub fn set_data_source(&self, value: Option<&AnyUiPageViewControllerDataSource>) {
        let _ = value;
        match self.absent {}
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
}

impl UiPageViewController {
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
