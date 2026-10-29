// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsViewController {
    /// `AppKit.NSViewController.children`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "children"))]
    pub fn children(&self) -> Vec<NsViewController> {
        match self.absent {}
    }

    /// Sets `AppKit.NSViewController.children`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "children", set))]
    pub fn set_children(&self, value: &[&NsViewController]) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSViewController.addChild(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "addChild(_:)"))]
    pub fn add_child(&self, child_view_controller: &NsViewController) {
        let _ = child_view_controller;
        match self.absent {}
    }

    /// `AppKit.NSViewController.removeFromParent()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeFromParent()"))]
    pub fn remove_from_parent(&self) {
        match self.absent {}
    }

    /// `AppKit.NSViewController.insertChild(_:at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "insertChild(_:at:)"))]
    pub fn insert_child(&self, child_view_controller: &NsViewController, index: isize) {
        let _ = (child_view_controller, index);
        match self.absent {}
    }

    /// `AppKit.NSViewController.removeChild(at:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "removeChild(at:)"))]
    pub fn remove_child(&self, index: isize) {
        let _ = index;
        match self.absent {}
    }

    /// `AppKit.NSViewController.preferredContentSizeDidChange(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "preferredContentSizeDidChange(for:)")
    )]
    pub fn preferred_content_size_did_change(&self, view_controller: &NsViewController) {
        let _ = view_controller;
        match self.absent {}
    }

    /// `AppKit.NSViewController.viewWillTransition(to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewWillTransition(to:)"))]
    pub fn view_will_transition(&self, new_size: CgSize) {
        let _ = new_size;
        match self.absent {}
    }

    /// `AppKit.NSViewController.storyboard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "storyboard"))]
    pub fn storyboard(&self) -> Option<NsStoryboard> {
        match self.absent {}
    }

    /// `AppKit.NSViewController.extensionContext`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "extensionContext"))]
    pub fn extension_context(&self) -> Option<NsExtensionContext> {
        match self.absent {}
    }
}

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
