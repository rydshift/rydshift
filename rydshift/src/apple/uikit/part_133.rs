// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

/// `UIKit.UIDocument.ChangeKind`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "UIKit.UIDocument.ChangeKind"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UiDocumentChangeKind {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "done"))]
    Done,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "undone"))]
    Undone,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "redone"))]
    Redone,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "cleared"))]
    Cleared,
}

/// `UIKit.UIDocument.CreationIntent`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "UIKit.UIDocument.CreationIntent")
)]
pub struct UiDocumentCreationIntent {
    pub(crate) absent: Absent,
}

impl Clone for UiDocumentCreationIntent {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiDocumentCreationIntent {
    /// `UIKit.UIDocument.CreationIntent.init(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(_:)"))]
    pub fn new(platform: Platform, raw_value: &str) -> UiDocumentCreationIntent {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIDocument.CreationIntent.init(rawValue:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(rawValue:)"))]
    pub fn with_raw_value(platform: Platform, raw_value: &str) -> UiDocumentCreationIntent {
        let _ = raw_value;
        platform.never()
    }

    /// `UIKit.UIDocument.CreationIntent.default`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "default"))]
    pub fn default(platform: Platform) -> UiDocumentCreationIntent {
        platform.never()
    }
}
