// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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
