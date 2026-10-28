// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiDocumentViewController {
    /// `UIKit.UIDocumentViewController.init(document:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(document:)"))]
    pub fn with_document(
        main: MainThread,
        document: Option<&UiDocument>,
    ) -> UiDocumentViewController {
        let _ = document;
        main.never()
    }

    /// `UIKit.UIDocumentViewController.document`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "document"))]
    pub fn document(&self) -> Option<UiDocument> {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentViewController.document`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "document", set))]
    pub fn set_document(&self, value: Option<&UiDocument>) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentViewController.launchOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "launchOptions"))]
    pub fn launch_options(&self) -> UiDocumentViewControllerLaunchOptions {
        match self.absent {}
    }

    /// Sets `UIKit.UIDocumentViewController.launchOptions`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "launchOptions", set))]
    pub fn set_launch_options(&self, value: &UiDocumentViewControllerLaunchOptions) {
        let _ = value;
        match self.absent {}
    }

    /// `UIKit.UIDocumentViewController.navigationItemDidUpdate()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "navigationItemDidUpdate()"))]
    pub fn navigation_item_did_update(&self) {
        match self.absent {}
    }

    /// `UIKit.UIDocumentViewController.openDocument(completionHandler:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "openDocument(completionHandler:)", callback = "main")
    )]
    pub fn open_document(&self, completion_handler: Box<dyn FnMut(bool)>) {
        let _ = completion_handler;
        match self.absent {}
    }

    /// `UIKit.UIDocumentViewController.documentDidOpen()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "documentDidOpen()"))]
    pub fn document_did_open(&self) {
        match self.absent {}
    }

    /// `UIKit.UIDocumentViewController.undoRedoItemGroup`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "undoRedoItemGroup"))]
    pub fn undo_redo_item_group(&self) -> UiBarButtonItemGroup {
        match self.absent {}
    }

    /// `UIKit.UIDocumentViewController.init(nibName:bundle:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(nibName:bundle:)"))]
    pub fn with_nib_name_bundle(
        main: MainThread,
        nib_name_or_nil: Option<&str>,
        nib_bundle_or_nil: Option<&Bundle>,
    ) -> UiDocumentViewController {
        let _ = (nib_name_or_nil, nib_bundle_or_nil);
        main.never()
    }
}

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
