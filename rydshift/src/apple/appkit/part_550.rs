// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsWindowAnimationBehavior {
    /// `AppKit.NSWindow.AnimationBehavior.default`.
    pub const DEFAULT: NsWindowAnimationBehavior = NsWindowAnimationBehavior(0);

    /// `AppKit.NSWindow.AnimationBehavior.none`.
    pub const NONE: NsWindowAnimationBehavior = NsWindowAnimationBehavior(2);

    /// `AppKit.NSWindow.AnimationBehavior.documentWindow`.
    pub const DOCUMENT_WINDOW: NsWindowAnimationBehavior = NsWindowAnimationBehavior(3);

    /// `AppKit.NSWindow.AnimationBehavior.utilityWindow`.
    pub const UTILITY_WINDOW: NsWindowAnimationBehavior = NsWindowAnimationBehavior(4);

    /// `AppKit.NSWindow.AnimationBehavior.alertPanel`.
    pub const ALERT_PANEL: NsWindowAnimationBehavior = NsWindowAnimationBehavior(5);
}

/// `AppKit.NSWindow.BackingStoreType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSWindow.BackingStoreType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsWindowBackingStoreType(pub usize);

impl NsWindowBackingStoreType {
    /// `AppKit.NSWindow.BackingStoreType.buffered`.
    pub const BUFFERED: NsWindowBackingStoreType = NsWindowBackingStoreType(2);
}

/// `AppKit.NSWindow.ButtonType`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSWindow.ButtonType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsWindowButtonType(pub usize);

impl NsWindowButtonType {
    /// `AppKit.NSWindow.ButtonType.closeButton`.
    pub const CLOSE_BUTTON: NsWindowButtonType = NsWindowButtonType(0);

    /// `AppKit.NSWindow.ButtonType.miniaturizeButton`.
    pub const MINIATURIZE_BUTTON: NsWindowButtonType = NsWindowButtonType(1);

    /// `AppKit.NSWindow.ButtonType.zoomButton`.
    pub const ZOOM_BUTTON: NsWindowButtonType = NsWindowButtonType(2);

    /// `AppKit.NSWindow.ButtonType.toolbarButton`.
    pub const TOOLBAR_BUTTON: NsWindowButtonType = NsWindowButtonType(3);

    /// `AppKit.NSWindow.ButtonType.documentIconButton`.
    pub const DOCUMENT_ICON_BUTTON: NsWindowButtonType = NsWindowButtonType(4);

    /// `AppKit.NSWindow.ButtonType.documentVersionsButton`.
    pub const DOCUMENT_VERSIONS_BUTTON: NsWindowButtonType = NsWindowButtonType(6);
}

/// `AppKit.NSWindow.CollectionBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(raw = "AppKit.NSWindow.CollectionBehavior", options)
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsWindowCollectionBehavior(pub usize);

impl std::ops::BitOr for NsWindowCollectionBehavior {
    type Output = NsWindowCollectionBehavior;

    fn bitor(self, other: NsWindowCollectionBehavior) -> NsWindowCollectionBehavior {
        NsWindowCollectionBehavior(self.0 | other.0)
    }
}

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
