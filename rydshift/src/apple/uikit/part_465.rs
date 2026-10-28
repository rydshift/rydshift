// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiViewController {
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

    /// Sets `UIKit.UIViewController.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.didReceiveMemoryWarning()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didReceiveMemoryWarning()"))]
    pub fn did_receive_memory_warning(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.parent`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "parent"))]
    pub fn parent(&self) -> Option<UiViewController> {
        match self.absent {}
    }
}

impl UiViewController {
    /// `UIKit.UIViewController.presentedViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "presentedViewController"))]
    pub fn presented_view_controller(&self) -> Option<UiViewController> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.presentingViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "presentingViewController"))]
    pub fn presenting_view_controller(&self) -> Option<UiViewController> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.definesPresentationContext`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "definesPresentationContext")
    )]
    pub fn defines_presentation_context(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.definesPresentationContext`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "definesPresentationContext", set)
    )]
    pub fn set_defines_presentation_context(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.providesPresentationContextTransitionStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "providesPresentationContextTransitionStyle")
    )]
    pub fn provides_presentation_context_transition_style(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.providesPresentationContextTransitionStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "providesPresentationContextTransitionStyle", set)
    )]
    pub fn set_provides_presentation_context_transition_style(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.restoresFocusAfterTransition`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "restoresFocusAfterTransition")
    )]
    pub fn restores_focus_after_transition(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.restoresFocusAfterTransition`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "restoresFocusAfterTransition", set)
    )]
    pub fn set_restores_focus_after_transition(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.focusGroupIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "focusGroupIdentifier"))]
    pub fn focus_group_identifier(&self) -> Option<String> {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.focusGroupIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "focusGroupIdentifier", set))]
    pub fn set_focus_group_identifier(&self, value: Option<&str>) {
        let _ = value;
        match self.absent {}
    }
}
