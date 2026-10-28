// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiViewController {
    /// `UIKit.UIViewController.traitOverrides`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "traitOverrides"))]
    pub fn trait_overrides(&self) -> UiTraitOverrides {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.traitOverrides`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "traitOverrides", set))]
    pub fn set_trait_overrides(&self, value: &UiTraitOverrides) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIViewController.setContentScrollView(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setContentScrollView(_:)"))]
    pub fn set_content_scroll_view(&self, scroll_view: Option<&UiScrollView>) {
        let _ = scroll_view;
        match self.absent {}
    }

    /// `UIKit.UIViewController.contentUnavailableConfigurationState`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentUnavailableConfigurationState")
    )]
    pub fn content_unavailable_configuration_state(
        &self,
    ) -> UiContentUnavailableConfigurationState {
        match self.absent {}
    }

    /// `UIKit.UIViewController.updateContentUnavailableConfiguration(using:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "updateContentUnavailableConfiguration(using:)")
    )]
    pub fn update_content_unavailable_configuration(
        &self,
        state: &UiContentUnavailableConfigurationState,
    ) {
        let _ = state;
        match self.absent {}
    }

    /// `UIKit.UIViewController.tab`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "tab"))]
    pub fn tab(&self) -> Option<UiTab> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.init(nibName:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nibName:bundle:)"))]
    pub fn with_nib_name_bundle(
        main: MainThread,
        nib_name_or_nil: Option<&str>,
        nib_bundle_or_nil: Option<&Bundle>,
    ) -> UiViewController {
        let _ = (nib_name_or_nil, nib_bundle_or_nil);
        main.never()
    }

    /// `UIKit.UIViewController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiViewController> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIViewController.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view"))]
    pub fn view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UIViewController.view`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "view", set))]
    pub fn set_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }
}

impl UiViewController {
    /// `UIKit.UIViewController.loadView()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "loadView()"))]
    pub fn load_view(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.loadViewIfNeeded()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "loadViewIfNeeded()"))]
    pub fn load_view_if_needed(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.viewIfLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "viewIfLoaded"))]
    pub fn view_if_loaded(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// `UIKit.UIViewController.viewDidLoad()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "viewDidLoad()"))]
    pub fn view_did_load(&self) {
        match self.absent {}
    }

    /// `UIKit.UIViewController.isViewLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isViewLoaded"))]
    pub fn is_view_loaded(&self) -> bool {
        match self.absent {}
    }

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
}
