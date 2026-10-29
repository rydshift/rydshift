// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.UIPageViewControllerDataSource`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIPageViewControllerDataSource", main_actor)
)]
pub struct AnyUiPageViewControllerDataSource {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiPageViewControllerDataSource {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiPageViewControllerDataSource {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiPageViewControllerDataSource) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiPageViewControllerDataSource {
    /// An object that conforms to `UIKit.UIPageViewControllerDataSource` by `value`'s impl of `UiPageViewControllerDataSource`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiPageViewControllerDataSource>(
        main: MainThread,
        value: T,
    ) -> AnyUiPageViewControllerDataSource {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIPageViewControllerDataSource`, which a type conforms to through an adapter: `AnyUiPageViewControllerDataSource::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIPageViewControllerDataSource")
)]
pub trait UiPageViewControllerDataSource: Sized + 'static {
    /// `UIKit.UIPageViewControllerDataSource.pageViewController(_:viewControllerAfter:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "pageViewController(_:viewControllerAfter:)")
    )]
    fn page_view_controller_view_controller_after(
        &self,
        main: MainThread,
        page_view_controller: UiPageViewController,
        view_controller: UiViewController,
    ) -> Option<UiViewController>;

    /// `UIKit.UIPageViewControllerDataSource.pageViewController(_:viewControllerBefore:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "pageViewController(_:viewControllerBefore:)")
    )]
    fn page_view_controller_view_controller_before(
        &self,
        main: MainThread,
        page_view_controller: UiPageViewController,
        view_controller: UiViewController,
    ) -> Option<UiViewController>;

    /// `UIKit.UIPageViewControllerDataSource.presentationCount(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "presentationCount(for:)")
    )]
    fn presentation_count(
        &self,
        main: MainThread,
        page_view_controller: UiPageViewController,
    ) -> isize {
        let _ = page_view_controller;
        main.never()
    }

    /// `UIKit.UIPageViewControllerDataSource.presentationIndex(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "presentationIndex(for:)")
    )]
    fn presentation_index(
        &self,
        main: MainThread,
        page_view_controller: UiPageViewController,
    ) -> isize {
        let _ = page_view_controller;
        main.never()
    }
}

/// `any UIKit.UIPageViewControllerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIPageViewControllerDelegate", main_actor)
)]
pub struct AnyUiPageViewControllerDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiPageViewControllerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiPageViewControllerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiPageViewControllerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
    /// `UIKit.UIPageViewControllerDelegate.pageViewController(_:didFinishAnimating:previousViewControllers:transitionCompleted:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "pageViewController(_:didFinishAnimating:previousViewControllers:transitionCompleted:)"
        )
    )]
    fn page_view_controller_did_finish_animating_previous_view_controllers_transition_completed(
        &self,
        main: MainThread,
        page_view_controller: UiPageViewController,
        finished: bool,
        previous_view_controllers: Vec<UiViewController>,
        completed: bool,
    ) {
        let _ = (
            page_view_controller,
            finished,
            previous_view_controllers,
            completed,
        );
        main.never()
    }

    /// `UIKit.UIPageViewControllerDelegate.pageViewControllerPreferredInterfaceOrientationForPresentation(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "pageViewControllerPreferredInterfaceOrientationForPresentation(_:)"
        )
    )]
    fn page_view_controller_preferred_interface_orientation_for_presentation(
        &self,
        main: MainThread,
        page_view_controller: UiPageViewController,
    ) -> UiInterfaceOrientation {
        let _ = page_view_controller;
        main.never()
    }

    /// `UIKit.UIPageViewControllerDelegate.pageViewController(_:spineLocationFor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "pageViewController(_:spineLocationFor:)")
    )]
    fn page_view_controller_spine_location_for(
        &self,
        main: MainThread,
        page_view_controller: UiPageViewController,
        orientation: UiInterfaceOrientation,
    ) -> UiPageViewControllerSpineLocation {
        let _ = (page_view_controller, orientation);
        main.never()
    }

    /// `UIKit.UIPageViewControllerDelegate.pageViewControllerSupportedInterfaceOrientations(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "pageViewControllerSupportedInterfaceOrientations(_:)")
    )]
    fn page_view_controller_supported_interface_orientations(
        &self,
        main: MainThread,
        page_view_controller: UiPageViewController,
    ) -> UiInterfaceOrientationMask {
        let _ = page_view_controller;
        main.never()
    }

    /// `UIKit.UIPageViewControllerDelegate.pageViewController(_:willTransitionTo:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "pageViewController(_:willTransitionTo:)")
    )]
    fn page_view_controller_will_transition_to(
        &self,
        main: MainThread,
        page_view_controller: UiPageViewController,
        pending_view_controllers: Vec<UiViewController>,
    ) {
        let _ = (page_view_controller, pending_view_controllers);
        main.never()
    }
}

/// `UIKit.UIPageViewController.NavigationDirection`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIPageViewController.NavigationDirection")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiPageViewControllerNavigationDirection(pub isize);
