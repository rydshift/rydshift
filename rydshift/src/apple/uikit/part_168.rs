// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiDocumentBrowserViewController {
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
}

impl UiDocumentBrowserViewController {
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
    rydshift_tool::apple(raw = "UIKit.UIDocumentBrowserViewController.BrowserUserInterfaceStyle")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiDocumentBrowserViewControllerBrowserUserInterfaceStyle(pub usize);

impl UiDocumentBrowserViewControllerBrowserUserInterfaceStyle {
    /// `UIKit.UIDocumentBrowserViewController.BrowserUserInterfaceStyle.white`.
    pub const WHITE: UiDocumentBrowserViewControllerBrowserUserInterfaceStyle =
        UiDocumentBrowserViewControllerBrowserUserInterfaceStyle(0);

    /// `UIKit.UIDocumentBrowserViewController.BrowserUserInterfaceStyle.light`.
    pub const LIGHT: UiDocumentBrowserViewControllerBrowserUserInterfaceStyle =
        UiDocumentBrowserViewControllerBrowserUserInterfaceStyle(1);

    /// `UIKit.UIDocumentBrowserViewController.BrowserUserInterfaceStyle.dark`.
    pub const DARK: UiDocumentBrowserViewControllerBrowserUserInterfaceStyle =
        UiDocumentBrowserViewControllerBrowserUserInterfaceStyle(2);
}

/// `any UIKit.UIDocumentBrowserViewControllerDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIDocumentBrowserViewControllerDelegate")
)]
pub struct AnyUiDocumentBrowserViewControllerDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyUiDocumentBrowserViewControllerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyUiDocumentBrowserViewControllerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiDocumentBrowserViewControllerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiDocumentBrowserViewControllerDelegate {
    /// An object that conforms to `UIKit.UIDocumentBrowserViewControllerDelegate` by `value`'s impl of `UiDocumentBrowserViewControllerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiDocumentBrowserViewControllerDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiDocumentBrowserViewControllerDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UIDocumentBrowserViewControllerDelegate`, which a type conforms to through an adapter: `AnyUiDocumentBrowserViewControllerDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UIDocumentBrowserViewControllerDelegate")
)]
pub trait UiDocumentBrowserViewControllerDelegate: Sized + 'static {}

/// `UIKit.UIDocumentBrowserViewController.ImportMode`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "UIKit.UIDocumentBrowserViewController.ImportMode")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct UiDocumentBrowserViewControllerImportMode(pub usize);

impl UiDocumentBrowserViewControllerImportMode {
    /// `UIKit.UIDocumentBrowserViewController.ImportMode.none`.
    pub const NONE: UiDocumentBrowserViewControllerImportMode =
        UiDocumentBrowserViewControllerImportMode(0);

    /// `UIKit.UIDocumentBrowserViewController.ImportMode.copy`.
    pub const COPY: UiDocumentBrowserViewControllerImportMode =
        UiDocumentBrowserViewControllerImportMode(1);

    /// `UIKit.UIDocumentBrowserViewController.ImportMode.move`.
    pub const MOVE: UiDocumentBrowserViewControllerImportMode =
        UiDocumentBrowserViewControllerImportMode(2);
}
