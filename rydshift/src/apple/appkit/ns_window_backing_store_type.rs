// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSWindow.BackingStoreType`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(cases = "AppKit.NSWindow.BackingStoreType")
)]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsWindowBackingStoreType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "buffered"))]
    Buffered,
}

/// `AppKit.NSWindow.ButtonType`.
#[cfg_attr(rydshift, rydshift_tool::apple(cases = "AppKit.NSWindow.ButtonType"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum NsWindowButtonType {
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "closeButton"))]
    CloseButton,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "miniaturizeButton"))]
    MiniaturizeButton,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "zoomButton"))]
    ZoomButton,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "toolbarButton"))]
    ToolbarButton,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "documentIconButton"))]
    DocumentIconButton,
    #[cfg_attr(rydshift, rydshift_tool::apple(case = "documentVersionsButton"))]
    DocumentVersionsButton,
}

/// `AppKit.NSWindow.CollectionBehavior`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSWindow.CollectionBehavior")
)]
pub struct NsWindowCollectionBehavior {
    pub(crate) absent: Absent,
}

impl Clone for NsWindowCollectionBehavior {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl NsWindowCollectionBehavior {
    /// `AppKit.NSWindow.CollectionBehavior.canJoinAllSpaces`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "canJoinAllSpaces", main_actor)
    )]
    pub fn can_join_all_spaces(main: MainThread) -> NsWindowCollectionBehavior {
        main.never()
    }

    /// `AppKit.NSWindow.CollectionBehavior.moveToActiveSpace`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "moveToActiveSpace", main_actor)
    )]
    pub fn move_to_active_space(main: MainThread) -> NsWindowCollectionBehavior {
        main.never()
    }

    /// `AppKit.NSWindow.CollectionBehavior.managed`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "managed", main_actor)
    )]
    pub fn managed(main: MainThread) -> NsWindowCollectionBehavior {
        main.never()
    }

    /// `AppKit.NSWindow.CollectionBehavior.transient`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "transient", main_actor)
    )]
    pub fn transient(main: MainThread) -> NsWindowCollectionBehavior {
        main.never()
    }

    /// `AppKit.NSWindow.CollectionBehavior.stationary`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "stationary", main_actor)
    )]
    pub fn stationary(main: MainThread) -> NsWindowCollectionBehavior {
        main.never()
    }

    /// `AppKit.NSWindow.CollectionBehavior.participatesInCycle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "participatesInCycle", main_actor)
    )]
    pub fn participates_in_cycle(main: MainThread) -> NsWindowCollectionBehavior {
        main.never()
    }

    /// `AppKit.NSWindow.CollectionBehavior.ignoresCycle`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "ignoresCycle", main_actor)
    )]
    pub fn ignores_cycle(main: MainThread) -> NsWindowCollectionBehavior {
        main.never()
    }

    /// `AppKit.NSWindow.CollectionBehavior.fullScreenPrimary`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fullScreenPrimary", main_actor)
    )]
    pub fn full_screen_primary(main: MainThread) -> NsWindowCollectionBehavior {
        main.never()
    }

    /// `AppKit.NSWindow.CollectionBehavior.fullScreenAuxiliary`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fullScreenAuxiliary", main_actor)
    )]
    pub fn full_screen_auxiliary(main: MainThread) -> NsWindowCollectionBehavior {
        main.never()
    }

    /// `AppKit.NSWindow.CollectionBehavior.fullScreenNone`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fullScreenNone", main_actor)
    )]
    pub fn full_screen_none(main: MainThread) -> NsWindowCollectionBehavior {
        main.never()
    }
}

impl NsWindowCollectionBehavior {
    /// `AppKit.NSWindow.CollectionBehavior.fullScreenAllowsTiling`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fullScreenAllowsTiling", main_actor)
    )]
    pub fn full_screen_allows_tiling(main: MainThread) -> NsWindowCollectionBehavior {
        main.never()
    }

    /// `AppKit.NSWindow.CollectionBehavior.fullScreenDisallowsTiling`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "fullScreenDisallowsTiling", main_actor)
    )]
    pub fn full_screen_disallows_tiling(main: MainThread) -> NsWindowCollectionBehavior {
        main.never()
    }

    /// `AppKit.NSWindow.CollectionBehavior.primary`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "primary", main_actor)
    )]
    pub fn primary(main: MainThread) -> NsWindowCollectionBehavior {
        main.never()
    }

    /// `AppKit.NSWindow.CollectionBehavior.auxiliary`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "auxiliary", main_actor)
    )]
    pub fn auxiliary(main: MainThread) -> NsWindowCollectionBehavior {
        main.never()
    }

    /// `AppKit.NSWindow.CollectionBehavior.canJoinAllApplications`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "canJoinAllApplications", main_actor)
    )]
    pub fn can_join_all_applications(main: MainThread) -> NsWindowCollectionBehavior {
        main.never()
    }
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
