// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UIDocument.State`.
#[cfg_attr(rydshift, rydshift_tool::apple(structure = "UIKit.UIDocument.State"))]
pub struct UiDocumentState {
    pub(crate) absent: Absent,
}

impl Clone for UiDocumentState {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl UiDocumentState {
    /// `UIKit.UIDocument.State.normal`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "normal"))]
    pub fn normal(platform: Platform) -> UiDocumentState {
        platform.never()
    }

    /// `UIKit.UIDocument.State.closed`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "closed"))]
    pub fn closed(platform: Platform) -> UiDocumentState {
        platform.never()
    }

    /// `UIKit.UIDocument.State.inConflict`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "inConflict"))]
    pub fn in_conflict(platform: Platform) -> UiDocumentState {
        platform.never()
    }

    /// `UIKit.UIDocument.State.savingError`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "savingError"))]
    pub fn saving_error(platform: Platform) -> UiDocumentState {
        platform.never()
    }

    /// `UIKit.UIDocument.State.editingDisabled`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "editingDisabled"))]
    pub fn editing_disabled(platform: Platform) -> UiDocumentState {
        platform.never()
    }

    /// `UIKit.UIDocument.State.progressAvailable`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "progressAvailable"))]
    pub fn progress_available(platform: Platform) -> UiDocumentState {
        platform.never()
    }
}

/// `UIKit.UIDocumentViewController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UIDocumentViewController", main_actor)
)]
pub struct UiDocumentViewController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiDocumentViewController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiDocumentViewController {
    /// The value as a `UIKit.UIViewController`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_view_controller(&self) -> UiViewController {
        match self.absent {}
    }

    /// The value as a `UIKit.UIResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_responder(&self) -> UiResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UIDocumentViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiDocumentViewController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiDocumentViewController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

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
