// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiViewController {
    /// `UIKit.UIViewController.nibName`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nibName"))]
    pub fn nib_name(&self) -> Option<String> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.nibBundle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "nibBundle"))]
    pub fn nib_bundle(&self) -> Option<Bundle> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.storyboard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "storyboard"))]
    pub fn storyboard(&self) -> Option<UiStoryboard> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.performSegue(withIdentifier:sender:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "performSegue(withIdentifier:sender:)")
    )]
    pub fn perform_segue(&self, identifier: &str, sender: Option<&NsObject>) {
        let _ = (identifier, sender);
        match self.absent {}
    }

    /// `UIKit.UIViewController.shouldPerformSegue(withIdentifier:sender:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "shouldPerformSegue(withIdentifier:sender:)")
    )]
    pub fn should_perform_segue(&self, identifier: &str, sender: Option<&NsObject>) -> bool {
        let _ = (identifier, sender);
        match self.absent {}
    }

    /// `UIKit.UIViewController.prepare(for:sender:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "prepare(for:sender:)"))]
    pub fn prepare(&self, segue: &UiStoryboardSegue, sender: Option<&NsObject>) {
        let _ = (segue, sender);
        match self.absent {}
    }

    /// `UIKit.UIViewController.allowedChildrenForUnwinding(from:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "allowedChildrenForUnwinding(from:)")
    )]
    pub fn allowed_children_for_unwinding(
        &self,
        source: &UiStoryboardUnwindSegueSource,
    ) -> Vec<UiViewController> {
        let _ = source;
        match self.absent {}
    }

    /// `UIKit.UIViewController.childContaining(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "childContaining(_:)"))]
    pub fn child_containing(
        &self,
        source: &UiStoryboardUnwindSegueSource,
    ) -> Option<UiViewController> {
        let _ = source;
        match self.absent {}
    }

    /// `UIKit.UIViewController.unwind(for:towards:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "unwind(for:towards:)"))]
    pub fn unwind(&self, unwind_segue: &UiStoryboardSegue, subsequent_vc: &UiViewController) {
        let _ = (unwind_segue, subsequent_vc);
        match self.absent {}
    }

    /// `UIKit.UIViewController.viewWillAppear(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewWillAppear(_:)"))]
    pub fn view_will_appear(&self, animated: bool) {
        let _ = animated;
        match self.absent {}
    }
}

impl UiViewController {
    /// `UIKit.UIViewController.viewIsAppearing(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewIsAppearing(_:)"))]
    pub fn view_is_appearing(&self, animated: bool) {
        let _ = animated;
        match self.absent {}
    }

    /// `UIKit.UIViewController.viewDidAppear(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewDidAppear(_:)"))]
    pub fn view_did_appear(&self, animated: bool) {
        let _ = animated;
        match self.absent {}
    }

    /// `UIKit.UIViewController.viewWillDisappear(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewWillDisappear(_:)"))]
    pub fn view_will_disappear(&self, animated: bool) {
        let _ = animated;
        match self.absent {}
    }

    /// `UIKit.UIViewController.viewDidDisappear(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewDidDisappear(_:)"))]
    pub fn view_did_disappear(&self, animated: bool) {
        let _ = animated;
        match self.absent {}
    }

    /// `UIKit.UIViewController.setNeedsUpdateProperties()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "setNeedsUpdateProperties()",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn set_needs_update_properties(&self, since: SinceIos26_0Catalyst26_0) {
        let _ = since;
        match self.absent {}
    }

    /// `UIKit.UIViewController.updateProperties()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "updateProperties()",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn update_properties(&self, since: SinceIos26_0Catalyst26_0) {
        let _ = since;
        match self.absent {}
    }

    /// `UIKit.UIViewController.updatePropertiesIfNeeded()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            method = "updatePropertiesIfNeeded()",
            available = "iOS 26.0, macCatalyst 26.0"
        )
    )]
    pub fn update_properties_if_needed(&self, since: SinceIos26_0Catalyst26_0) {
        let _ = since;
        match self.absent {}
    }

    /// `UIKit.UIViewController.viewWillLayoutSubviews()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewWillLayoutSubviews()"))]
    pub fn view_will_layout_subviews(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.viewDidLayoutSubviews()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewDidLayoutSubviews()"))]
    pub fn view_did_layout_subviews(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> Option<String> {
        match self.absent {}
    }
}
