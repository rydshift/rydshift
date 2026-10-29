// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsWindowCollectionBehavior {
    /// `AppKit.NSWindow.CollectionBehavior.canJoinAllSpaces`.
    pub const CAN_JOIN_ALL_SPACES: NsWindowCollectionBehavior = NsWindowCollectionBehavior(1);

    /// `AppKit.NSWindow.CollectionBehavior.moveToActiveSpace`.
    pub const MOVE_TO_ACTIVE_SPACE: NsWindowCollectionBehavior = NsWindowCollectionBehavior(2);

    /// `AppKit.NSWindow.CollectionBehavior.managed`.
    pub const MANAGED: NsWindowCollectionBehavior = NsWindowCollectionBehavior(4);

    /// `AppKit.NSWindow.CollectionBehavior.transient`.
    pub const TRANSIENT: NsWindowCollectionBehavior = NsWindowCollectionBehavior(8);

    /// `AppKit.NSWindow.CollectionBehavior.stationary`.
    pub const STATIONARY: NsWindowCollectionBehavior = NsWindowCollectionBehavior(16);

    /// `AppKit.NSWindow.CollectionBehavior.participatesInCycle`.
    pub const PARTICIPATES_IN_CYCLE: NsWindowCollectionBehavior = NsWindowCollectionBehavior(32);

    /// `AppKit.NSWindow.CollectionBehavior.ignoresCycle`.
    pub const IGNORES_CYCLE: NsWindowCollectionBehavior = NsWindowCollectionBehavior(64);

    /// `AppKit.NSWindow.CollectionBehavior.fullScreenPrimary`.
    pub const FULL_SCREEN_PRIMARY: NsWindowCollectionBehavior = NsWindowCollectionBehavior(128);

    /// `AppKit.NSWindow.CollectionBehavior.fullScreenAuxiliary`.
    pub const FULL_SCREEN_AUXILIARY: NsWindowCollectionBehavior = NsWindowCollectionBehavior(256);

    /// `AppKit.NSWindow.CollectionBehavior.fullScreenNone`.
    pub const FULL_SCREEN_NONE: NsWindowCollectionBehavior = NsWindowCollectionBehavior(512);

    /// `AppKit.NSWindow.CollectionBehavior.fullScreenAllowsTiling`.
    pub const FULL_SCREEN_ALLOWS_TILING: NsWindowCollectionBehavior =
        NsWindowCollectionBehavior(2048);

    /// `AppKit.NSWindow.CollectionBehavior.fullScreenDisallowsTiling`.
    pub const FULL_SCREEN_DISALLOWS_TILING: NsWindowCollectionBehavior =
        NsWindowCollectionBehavior(4096);

    /// `AppKit.NSWindow.CollectionBehavior.primary`.
    pub const PRIMARY: NsWindowCollectionBehavior = NsWindowCollectionBehavior(65536);

    /// `AppKit.NSWindow.CollectionBehavior.auxiliary`.
    pub const AUXILIARY: NsWindowCollectionBehavior = NsWindowCollectionBehavior(131072);

    /// `AppKit.NSWindow.CollectionBehavior.canJoinAllApplications`.
    pub const CAN_JOIN_ALL_APPLICATIONS: NsWindowCollectionBehavior =
        NsWindowCollectionBehavior(262144);
}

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
