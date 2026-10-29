// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiDocumentViewController {
    /// `UIKit.UIDocumentViewController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<UiDocumentViewController> {
        let _ = coder;
        main.never()
    }

    /// `UIKit.UIDocumentViewController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiDocumentViewController {
        main.never()
    }
}

/// `UIKit.UIDocumentViewController.LaunchOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIDocumentViewController.LaunchOptions", main_actor)
)]
pub struct UiDocumentViewControllerLaunchOptions {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiDocumentViewControllerLaunchOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiDocumentViewControllerLaunchOptions {
    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIDocumentViewController.LaunchOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDocumentViewControllerLaunchOptions> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDocumentViewControllerLaunchOptions) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiDocumentViewControllerLaunchOptions {
    /// `UIKit.UIDocumentViewController.LaunchOptions.background`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "background"))]
    pub fn background(&self) -> UiBackgroundConfiguration {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentViewController.LaunchOptions.background`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "background", set))]
    pub fn set_background(&self, value: &UiBackgroundConfiguration) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentViewController.LaunchOptions.browserViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "browserViewController"))]
    pub fn browser_view_controller(&self) -> UiDocumentBrowserViewController {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentViewController.LaunchOptions.browserViewController`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "browserViewController", set)
    )]
    pub fn set_browser_view_controller(&self, value: &UiDocumentBrowserViewController) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentViewController.LaunchOptions.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title"))]
    pub fn title(&self) -> String {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentViewController.LaunchOptions.title`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "title", set))]
    pub fn set_title(&self, value: &str) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentViewController.LaunchOptions.primaryAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "primaryAction"))]
    pub fn primary_action(&self) -> Option<UiAction> {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentViewController.LaunchOptions.primaryAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "primaryAction", set))]
    pub fn set_primary_action(&self, value: Option<&UiAction>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentViewController.LaunchOptions.secondaryAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "secondaryAction"))]
    pub fn secondary_action(&self) -> Option<UiAction> {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentViewController.LaunchOptions.secondaryAction`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "secondaryAction", set))]
    pub fn set_secondary_action(&self, value: Option<&UiAction>) {
        let _ = value;
        match self.absent {}
    }
}

impl UiDocumentViewControllerLaunchOptions {
    /// `UIKit.UIDocumentViewController.LaunchOptions.documentTargetView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentTargetView"))]
    pub fn document_target_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentViewController.LaunchOptions.documentTargetView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "documentTargetView", set))]
    pub fn set_document_target_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentViewController.LaunchOptions.foregroundAccessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "foregroundAccessoryView"))]
    pub fn foreground_accessory_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentViewController.LaunchOptions.foregroundAccessoryView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "foregroundAccessoryView", set)
    )]
    pub fn set_foreground_accessory_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentViewController.LaunchOptions.backgroundAccessoryView`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "backgroundAccessoryView"))]
    pub fn background_accessory_view(&self) -> Option<UiView> {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentViewController.LaunchOptions.backgroundAccessoryView`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "backgroundAccessoryView", set)
    )]
    pub fn set_background_accessory_view(&self, value: Option<&UiView>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentViewController.LaunchOptions.createDocumentAction(withIntent:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_method = "createDocumentAction(withIntent:)")
    )]
    pub fn create_document_action(main: MainThread, intent: &UiDocumentCreationIntent) -> UiAction {
        let _ = intent;
        main.never()
    }

    /// `UIKit.UIDocumentViewController.LaunchOptions.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiDocumentViewControllerLaunchOptions {
        main.never()
    }
}

/// `any UIKit.UIDragAnimating`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UIDragAnimating", main_actor)
)]
pub struct AnyUiDragAnimating {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiDragAnimating {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiDragAnimating {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiDragAnimating) -> bool {
        let _ = other;
        match self.absent {}
    }
}
