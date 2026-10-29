// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsViewController {
    /// `AppKit.NSViewController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsViewController> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSViewController.nibBundle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nibBundle"))]
    pub fn nib_bundle(&self) -> Option<Bundle> {
        match self.absent {}
    }

    /// `AppKit.NSViewController.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `AppKit.NSViewController.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSViewController.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> NsView {
        match self.absent {}
    }

    /// Sets `AppKit.NSViewController.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view", set))]
    pub fn set_view(&self, value: &NsView) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSViewController.viewIfLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "viewIfLoaded"))]
    pub fn view_if_loaded(&self) -> Option<NsView> {
        match self.absent {}
    }

    /// `AppKit.NSViewController.loadView()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "loadView()"))]
    pub fn load_view(&self) {
        match self.absent {}
    }

    /// `AppKit.NSViewController.loadViewIfNeeded()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "loadViewIfNeeded()"))]
    pub fn load_view_if_needed(&self) {
        match self.absent {}
    }

    /// `AppKit.NSViewController.commitEditing()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "commitEditing()"))]
    pub fn commit_editing(&self) -> bool {
        match self.absent {}
    }
}

impl NsViewController {
    /// `AppKit.NSViewController.discardEditing()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "discardEditing()"))]
    pub fn discard_editing(&self) {
        match self.absent {}
    }

    /// `AppKit.NSViewController.viewDidLoad()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewDidLoad()"))]
    pub fn view_did_load(&self) {
        match self.absent {}
    }

    /// `AppKit.NSViewController.isViewLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isViewLoaded"))]
    pub fn is_view_loaded(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSViewController.viewWillAppear()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewWillAppear()"))]
    pub fn view_will_appear(&self) {
        match self.absent {}
    }

    /// `AppKit.NSViewController.viewDidAppear()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewDidAppear()"))]
    pub fn view_did_appear(&self) {
        match self.absent {}
    }

    /// `AppKit.NSViewController.viewWillDisappear()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewWillDisappear()"))]
    pub fn view_will_disappear(&self) {
        match self.absent {}
    }

    /// `AppKit.NSViewController.viewDidDisappear()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewDidDisappear()"))]
    pub fn view_did_disappear(&self) {
        match self.absent {}
    }

    /// `AppKit.NSViewController.preferredContentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredContentSize"))]
    pub fn preferred_content_size(&self) -> CgSize {
        match self.absent {}
    }

    /// Sets `AppKit.NSViewController.preferredContentSize`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "preferredContentSize", set))]
    pub fn set_preferred_content_size(&self, value: CgSize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSViewController.updateViewConstraints()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "updateViewConstraints()"))]
    pub fn update_view_constraints(&self) {
        match self.absent {}
    }
}

impl NsViewController {
    /// `AppKit.NSViewController.viewWillLayout()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewWillLayout()"))]
    pub fn view_will_layout(&self) {
        match self.absent {}
    }

    /// `AppKit.NSViewController.viewDidLayout()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewDidLayout()"))]
    pub fn view_did_layout(&self) {
        match self.absent {}
    }

    /// `AppKit.NSViewController.present(_:animator:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "present(_:animator:)"))]
    pub fn present(
        &self,
        view_controller: &NsViewController,
        animator: &AnyNsViewControllerPresentationAnimator,
    ) {
        let _ = (view_controller, animator);
        match self.absent {}
    }

    /// `AppKit.NSViewController.dismiss(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dismiss(_:)"))]
    pub fn dismiss_ns_view_controller(&self, view_controller: &NsViewController) {
        let _ = view_controller;
        match self.absent {}
    }

    /// `AppKit.NSViewController.dismiss(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dismiss(_:)"))]
    pub fn dismiss_option_ns_object(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSViewController.presentedViewControllers`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "presentedViewControllers"))]
    pub fn presented_view_controllers(&self) -> Option<Vec<NsViewController>> {
        match self.absent {}
    }

    /// `AppKit.NSViewController.presentingViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "presentingViewController"))]
    pub fn presenting_view_controller(&self) -> Option<NsViewController> {
        match self.absent {}
    }

    /// `AppKit.NSViewController.presentAsSheet(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "presentAsSheet(_:)"))]
    pub fn present_as_sheet(&self, view_controller: &NsViewController) {
        let _ = view_controller;
        match self.absent {}
    }

    /// `AppKit.NSViewController.presentAsModalWindow(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "presentAsModalWindow(_:)"))]
    pub fn present_as_modal_window(&self, view_controller: &NsViewController) {
        let _ = view_controller;
        match self.absent {}
    }

    /// `AppKit.NSViewController.parent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "parent"))]
    pub fn parent(&self) -> Option<NsViewController> {
        match self.absent {}
    }
}
