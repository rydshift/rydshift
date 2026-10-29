// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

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

impl NsWindowController {
    /// `AppKit.NSWindowController.loadWindow()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "loadWindow()"))]
    pub fn load_window(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindowController.close()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "close()"))]
    pub fn close(&self) {
        match self.absent {}
    }

    /// `AppKit.NSWindowController.showWindow(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "showWindow(_:)"))]
    pub fn show_window(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSWindowController.storyboard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "storyboard"))]
    pub fn storyboard(&self) -> Option<NsStoryboard> {
        match self.absent {}
    }

    /// `AppKit.NSWindowController.dismissController(_:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "dismissController(_:)"))]
    pub fn dismiss_controller(&self, sender: Option<&NsObject>) {
        let _ = sender;
        match self.absent {}
    }

    /// `AppKit.NSWindowController.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsWindowController {
        main.never()
    }

    /// `AppKit.NSWindowController.prepare(for:sender:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "prepare(for:sender:)"))]
    pub fn prepare(&self, segue: &NsStoryboardSegue, sender: Option<&NsObject>) {
        let _ = (segue, sender);
        match self.absent {}
    }
}

/// `AppKit.NSWindowController.WindowLoading`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSWindowController.WindowLoading")
)]
pub struct NsWindowControllerWindowLoading<Value> {
    pub(crate) absent: Absent,
    value: PhantomData<Value>,
}

impl<Value> Clone for NsWindowControllerWindowLoading<Value> {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.value;
        match self.absent {}
    }
}

impl<Value> NsWindowControllerWindowLoading<Value> {
    /// `AppKit.NSWindowController.WindowLoading.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()", main_actor))]
    pub fn new(main: MainThread) -> NsWindowControllerWindowLoading<Value> {
        main.never()
    }

    /// `AppKit.NSWindowController.WindowLoading.init(wrappedValue:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(wrappedValue:)", main_actor)
    )]
    pub fn with_wrapped_value(
        main: MainThread,
        wrapped_value: Value,
    ) -> NsWindowControllerWindowLoading<Value>
    where
        Value: Copy,
    {
        let _ = wrapped_value;
        main.never()
    }
}

/// `any AppKit.NSWindowDelegate`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSWindowDelegate"))]
pub struct AnyNsWindowDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsWindowDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsWindowDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsWindowDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsWindowDelegate {
    /// An object that conforms to `AppKit.NSWindowDelegate` by `value`'s impl of `NsWindowDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsWindowDelegate>(main: MainThread, value: T) -> AnyNsWindowDelegate {
        let _ = value;
        main.never()
    }
}
