// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiDocumentBrowserViewController {
    /// `UIKit.UIDocumentBrowserViewController.allowsDocumentCreation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "allowsDocumentCreation"))]
    pub fn allows_document_creation(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentBrowserViewController.allowsDocumentCreation`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsDocumentCreation", set)
    )]
    pub fn set_allows_document_creation(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentBrowserViewController.activeDocumentCreationIntent`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "activeDocumentCreationIntent")
    )]
    pub fn active_document_creation_intent(&self) -> Option<UiDocumentCreationIntent> {
        match self.absent {}
    }

    /// `UIKit.UIDocumentBrowserViewController.allowsPickingMultipleItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsPickingMultipleItems")
    )]
    pub fn allows_picking_multiple_items(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentBrowserViewController.allowsPickingMultipleItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "allowsPickingMultipleItems", set)
    )]
    pub fn set_allows_picking_multiple_items(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentBrowserViewController.shouldShowFileExtensions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shouldShowFileExtensions"))]
    pub fn should_show_file_extensions(&self) -> bool {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentBrowserViewController.shouldShowFileExtensions`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "shouldShowFileExtensions", set)
    )]
    pub fn set_should_show_file_extensions(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentBrowserViewController.additionalLeadingNavigationBarButtonItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "additionalLeadingNavigationBarButtonItems")
    )]
    pub fn additional_leading_navigation_bar_button_items(&self) -> Vec<UiBarButtonItem> {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentBrowserViewController.additionalLeadingNavigationBarButtonItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "additionalLeadingNavigationBarButtonItems", set)
    )]
    pub fn set_additional_leading_navigation_bar_button_items(&self, value: &[&UiBarButtonItem]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentBrowserViewController.additionalTrailingNavigationBarButtonItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "additionalTrailingNavigationBarButtonItems")
    )]
    pub fn additional_trailing_navigation_bar_button_items(&self) -> Vec<UiBarButtonItem> {
        match self.absent {}
    }
}

impl UiDocumentBrowserViewController {
    /// Sets `UIKit.UIDocumentBrowserViewController.additionalTrailingNavigationBarButtonItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "additionalTrailingNavigationBarButtonItems", set)
    )]
    pub fn set_additional_trailing_navigation_bar_button_items(&self, value: &[&UiBarButtonItem]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentBrowserViewController.transitionController(forDocumentAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "transitionController(forDocumentAt:)")
    )]
    pub fn transition_controller(
        &self,
        document_url: &Url,
    ) -> UiDocumentBrowserTransitionController {
        let _ = document_url;
        match self.absent {}
    }

    /// `UIKit.UIDocumentBrowserViewController.customActions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customActions"))]
    pub fn custom_actions(&self) -> Vec<UiDocumentBrowserAction> {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentBrowserViewController.customActions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "customActions", set))]
    pub fn set_custom_actions(&self, value: &[&UiDocumentBrowserAction]) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentBrowserViewController.browserUserInterfaceStyle`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "browserUserInterfaceStyle"))]
    pub fn browser_user_interface_style(
        &self,
    ) -> UiDocumentBrowserViewControllerBrowserUserInterfaceStyle {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentBrowserViewController.browserUserInterfaceStyle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "browserUserInterfaceStyle", set)
    )]
    pub fn set_browser_user_interface_style(
        &self,
        value: UiDocumentBrowserViewControllerBrowserUserInterfaceStyle,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentBrowserViewController.localizedCreateDocumentActionTitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "localizedCreateDocumentActionTitle")
    )]
    pub fn localized_create_document_action_title(&self) -> String {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentBrowserViewController.localizedCreateDocumentActionTitle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "localizedCreateDocumentActionTitle", set)
    )]
    pub fn set_localized_create_document_action_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentBrowserViewController.defaultDocumentAspectRatio`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "defaultDocumentAspectRatio")
    )]
    pub fn default_document_aspect_ratio(&self) -> f64 {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentBrowserViewController.defaultDocumentAspectRatio`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "defaultDocumentAspectRatio", set)
    )]
    pub fn set_default_document_aspect_ratio(&self, value: f64) {
        let _ = value;
        match self.absent {}
    }
}

impl UiDocumentBrowserViewController {
    /// `UIKit.UIDocumentBrowserViewController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(
        main: MainThread,
        coder: &NsCoder,
    ) -> Option<UiDocumentBrowserViewController> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIDocumentBrowserViewController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiDocumentBrowserViewController {
        main.never()
    }
}

/// `UIKit.UIDocumentBrowserViewController.BrowserUserInterfaceStyle`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(
        cases = "UIKit.UIDocumentBrowserViewController.BrowserUserInterfaceStyle"
    )
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiDocumentBrowserViewControllerBrowserUserInterfaceStyle {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "white"))]
    White,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "light"))]
    Light,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "dark"))]
    Dark,
}

/// `UIKit.UIDocumentBrowserViewController.ImportMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "UIKit.UIDocumentBrowserViewController.ImportMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiDocumentBrowserViewControllerImportMode {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "none"))]
    None,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "copy"))]
    Copy,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "move"))]
    Move,
}
