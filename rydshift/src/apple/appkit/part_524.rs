// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsViewController {
    /// `AppKit.NSViewController.sourceItemView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sourceItemView"))]
    pub fn source_item_view(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// Sets `AppKit.NSViewController.sourceItemView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "sourceItemView", set))]
    pub fn set_source_item_view(&self, value: Option<&NsView>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSViewController.preferredScreenOrigin`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredScreenOrigin"))]
    pub fn preferred_screen_origin(&self) -> CgPoint {
        match self.absent {}
    }

    /// Sets `AppKit.NSViewController.preferredScreenOrigin`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "preferredScreenOrigin", set)
    )]
    pub fn set_preferred_screen_origin(&self, value: CgPoint) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSViewController.preferredMinimumSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredMinimumSize"))]
    pub fn preferred_minimum_size(&self) -> CgSize {
        match self.absent {}
    }

    /// `AppKit.NSViewController.preferredMaximumSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredMaximumSize"))]
    pub fn preferred_maximum_size(&self) -> CgSize {
        match self.absent {}
    }

    /// `AppKit.NSViewController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsViewController {
        main.never()
    }

    /// `AppKit.NSViewController.commitEditingWithoutPresentingError()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "commitEditingWithoutPresentingError()", throws)
    )]
    pub fn commit_editing_without_presenting_error(&self) -> Result<(), Error> {
        match self.absent {}
    }

    /// `AppKit.NSViewController.prepare(for:sender:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "prepare(for:sender:)"))]
    pub fn prepare(&self, segue: &NsStoryboardSegue, sender: Option<&NsObject>) {
        let _ = (segue, sender);
        match self.absent {}
    }

    /// `AppKit.NSViewController.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier"))]
    pub fn identifier(&self) -> Option<NsUserInterfaceItemIdentifier> {
        match self.absent {}
    }
}

impl NsViewController {
    /// Sets `AppKit.NSViewController.identifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "identifier", set))]
    pub fn set_identifier(&self, value: Option<&NsUserInterfaceItemIdentifier>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSViewController.beginRequest(with:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "beginRequest(with:)"))]
    pub fn begin_request(&self, context: &NsExtensionContext) {
        let _ = context;
        match self.absent {}
    }
}

/// `any AppKit.NSViewControllerPresentationAnimator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSViewControllerPresentationAnimator")
)]
pub struct AnyNsViewControllerPresentationAnimator {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsViewControllerPresentationAnimator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsViewControllerPresentationAnimator {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsViewControllerPresentationAnimator) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsViewControllerPresentationAnimator {
    /// An object that conforms to `AppKit.NSViewControllerPresentationAnimator` by `value`'s impl of `NsViewControllerPresentationAnimator`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsViewControllerPresentationAnimator>(
        main: MainThread,
        value: T,
    ) -> AnyNsViewControllerPresentationAnimator {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSViewControllerPresentationAnimator`, which a type conforms to through an adapter: `AnyNsViewControllerPresentationAnimator::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSViewControllerPresentationAnimator")
)]
pub trait NsViewControllerPresentationAnimator: Sized + 'static {
    /// `AppKit.NSViewControllerPresentationAnimator.animateDismissal(of:from:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "animateDismissal(of:from:)")
    )]
    fn animate_dismissal(
        &self,
        main: MainThread,
        view_controller: NsViewController,
        from_view_controller: NsViewController,
    );

    /// `AppKit.NSViewControllerPresentationAnimator.animatePresentation(of:from:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "animatePresentation(of:from:)")
    )]
    fn animate_presentation(
        &self,
        main: MainThread,
        view_controller: NsViewController,
        from_view_controller: NsViewController,
    );
}

/// `AppKit.NSViewController.TransitionOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSViewController.TransitionOptions", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsViewControllerTransitionOptions(pub usize);

impl std::ops::BitOr for NsViewControllerTransitionOptions {
    type Output = NsViewControllerTransitionOptions;

    fn bitor(self, other: NsViewControllerTransitionOptions) -> NsViewControllerTransitionOptions {
        NsViewControllerTransitionOptions(self.0 | other.0)
    }
}

impl NsViewControllerTransitionOptions {
    /// `AppKit.NSViewController.TransitionOptions.crossfade`.
    pub const CROSSFADE: NsViewControllerTransitionOptions = NsViewControllerTransitionOptions(1);

    /// `AppKit.NSViewController.TransitionOptions.slideUp`.
    pub const SLIDE_UP: NsViewControllerTransitionOptions = NsViewControllerTransitionOptions(16);

    /// `AppKit.NSViewController.TransitionOptions.slideDown`.
    pub const SLIDE_DOWN: NsViewControllerTransitionOptions = NsViewControllerTransitionOptions(32);

    /// `AppKit.NSViewController.TransitionOptions.slideLeft`.
    pub const SLIDE_LEFT: NsViewControllerTransitionOptions = NsViewControllerTransitionOptions(64);

    /// `AppKit.NSViewController.TransitionOptions.slideRight`.
    pub const SLIDE_RIGHT: NsViewControllerTransitionOptions =
        NsViewControllerTransitionOptions(128);

    /// `AppKit.NSViewController.TransitionOptions.slideForward`.
    pub const SLIDE_FORWARD: NsViewControllerTransitionOptions =
        NsViewControllerTransitionOptions(320);

    /// `AppKit.NSViewController.TransitionOptions.slideBackward`.
    pub const SLIDE_BACKWARD: NsViewControllerTransitionOptions =
        NsViewControllerTransitionOptions(384);

    /// `AppKit.NSViewController.TransitionOptions.allowUserInteraction`.
    pub const ALLOW_USER_INTERACTION: NsViewControllerTransitionOptions =
        NsViewControllerTransitionOptions(4096);
}
