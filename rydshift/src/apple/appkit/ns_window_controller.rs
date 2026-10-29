// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSWindowController`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "AppKit.NSWindowController", main_actor)
)]
pub struct NsWindowController {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for NsWindowController {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl NsWindowController {
    /// The value as a `AppKit.NSResponder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_responder(&self) -> NsResponder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `AppKit.NSWindowController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<NsWindowController> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &NsWindowController) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl NsWindowController {
    /// `AppKit.NSWindowController.init(window:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(window:)"))]
    pub fn with_window(main: MainThread, window: Option<&NsWindow>) -> NsWindowController {
        let _ = window;
        main.never()
    }

    /// `AppKit.NSWindowController.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsWindowController> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSWindowController.init(windowNibPath:owner:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(windowNibPath:owner:)"))]
    pub fn with_window_nib_path_owner(
        main: MainThread,
        window_nib_path: &str,
        owner: &NsObject,
    ) -> NsWindowController {
        let _ = (window_nib_path, owner);
        main.never()
    }

    /// `AppKit.NSWindowController.windowNibPath`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "windowNibPath"))]
    pub fn window_nib_path(&self) -> Option<String> {
        match self.absent {}
    }

    /// `AppKit.NSWindowController.shouldCascadeWindows`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shouldCascadeWindows"))]
    pub fn should_cascade_windows(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindowController.shouldCascadeWindows`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shouldCascadeWindows", set))]
    pub fn set_should_cascade_windows(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindowController.previewRepresentableActivityItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "previewRepresentableActivityItems")
    )]
    pub fn preview_representable_activity_items(
        &self,
    ) -> Option<Vec<AnyNsPreviewRepresentableActivityItem>> {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindowController.previewRepresentableActivityItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "previewRepresentableActivityItems", set)
    )]
    pub fn set_preview_representable_activity_items(
        &self,
        value: Option<&[&AnyNsPreviewRepresentableActivityItem]>,
    ) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindowController.setDocumentEdited(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "setDocumentEdited(_:)"))]
    pub fn set_document_edited(&self, dirty_flag: bool) {
        let _ = dirty_flag;
        match self.absent {}
    }

    /// `AppKit.NSWindowController.shouldCloseDocument`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shouldCloseDocument"))]
    pub fn should_close_document(&self) -> bool {
        match self.absent {}
    }
}

impl NsWindowController {
    /// Sets `AppKit.NSWindowController.shouldCloseDocument`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "shouldCloseDocument", set))]
    pub fn set_should_close_document(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindowController.synchronizeWindowTitleWithDocumentName()`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "synchronizeWindowTitleWithDocumentName()")
    )]
    pub fn synchronize_window_title_with_document_name(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindowController.windowTitle(forDocumentDisplayName:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "windowTitle(forDocumentDisplayName:)")
    )]
    pub fn window_title(&self, display_name: &str) -> String {
        let _ = display_name;
        match self.absent {}
    }

    /// `AppKit.NSWindowController.contentViewController`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "contentViewController"))]
    pub fn content_view_controller(&self) -> Option<NsViewController> {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindowController.contentViewController`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "contentViewController", set)
    )]
    pub fn set_content_view_controller(&self, value: Option<&NsViewController>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindowController.window`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "window"))]
    pub fn window(&self) -> Option<NsWindow> {
        match self.absent {}
    }

    /// Sets `AppKit.NSWindowController.window`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "window", set))]
    pub fn set_window(&self, value: Option<&NsWindow>) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSWindowController.isWindowLoaded`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "isWindowLoaded"))]
    pub fn is_window_loaded(&self) -> bool {
        match self.absent {}
    }

    /// `AppKit.NSWindowController.windowWillLoad()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "windowWillLoad()"))]
    pub fn window_will_load(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindowController.windowDidLoad()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "windowDidLoad()"))]
    pub fn window_did_load(&self) {
        match self.absent {}
    }
}
