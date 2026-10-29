// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsDraggingSession {
    /// `AppKit.NSDraggingSession.draggingFormation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "draggingFormation"))]
    pub fn dragging_formation(&self) -> NsDraggingFormation {
        match self.absent {}
    }

    /// Sets `AppKit.NSDraggingSession.draggingFormation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "draggingFormation", set))]
    pub fn set_dragging_formation(&self, value: NsDraggingFormation) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDraggingSession.animatesToStartingPositionsOnCancelOrFail`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "animatesToStartingPositionsOnCancelOrFail")
    )]
    pub fn animates_to_starting_positions_on_cancel_or_fail(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSDraggingSession.animatesToStartingPositionsOnCancelOrFail`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "animatesToStartingPositionsOnCancelOrFail", set)
    )]
    pub fn set_animates_to_starting_positions_on_cancel_or_fail(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDraggingSession.draggingLeaderIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "draggingLeaderIndex"))]
    pub fn dragging_leader_index(&self) -> isize {
        match self.absent {}
    }

    /// Sets `AppKit.NSDraggingSession.draggingLeaderIndex`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "draggingLeaderIndex", set))]
    pub fn set_dragging_leader_index(&self, value: isize) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSDraggingSession.draggingPasteboard`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "draggingPasteboard"))]
    pub fn dragging_pasteboard(&self) -> NsPasteboard {
        match self.absent {}
    }

    /// `AppKit.NSDraggingSession.draggingSequenceNumber`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "draggingSequenceNumber"))]
    pub fn dragging_sequence_number(&self) -> isize {
        match self.absent {}
    }

    /// `AppKit.NSDraggingSession.draggingLocation`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "draggingLocation"))]
    pub fn dragging_location(&self) -> CgPoint {
        match self.absent {}
    }

    /// `AppKit.NSDraggingSession.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(platform: Platform) -> NsDraggingSession {
        platform.never()
    }
}

/// `any AppKit.NSDraggingSource`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSDraggingSource"))]
pub struct AnyNsDraggingSource {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsDraggingSource {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsDraggingSource {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsDraggingSource) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsDraggingSource {
    /// An object that conforms to `AppKit.NSDraggingSource` by `value`'s impl of `NsDraggingSource`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsDraggingSource>(main: MainThread, value: T) -> AnyNsDraggingSource {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSDraggingSource`, which a type conforms to through an adapter: `AnyNsDraggingSource::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSDraggingSource"))]
pub trait NsDraggingSource: Sized + 'static {
    /// `AppKit.NSDraggingSource.draggingSession(_:endedAt:operation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "draggingSession(_:endedAt:operation:)")
    )]
    fn dragging_session_ended_at_operation(
        &self,
        main: MainThread,
        session: NsDraggingSession,
        screen_point: CgPoint,
        operation: NsDragOperation,
    ) {
        let _ = (session, screen_point, operation);
        main.never()
    }

    /// `AppKit.NSDraggingSource.draggingSession(_:movedTo:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "draggingSession(_:movedTo:)")
    )]
    fn dragging_session_moved_to(
        &self,
        main: MainThread,
        session: NsDraggingSession,
        screen_point: CgPoint,
    ) {
        let _ = (session, screen_point);
        main.never()
    }

    /// `AppKit.NSDraggingSource.draggingSession(_:sourceOperationMaskFor:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "draggingSession(_:sourceOperationMaskFor:)")
    )]
    fn dragging_session_source_operation_mask_for(
        &self,
        main: MainThread,
        session: NsDraggingSession,
        context: NsDraggingContext,
    ) -> NsDragOperation;

    /// `AppKit.NSDraggingSource.draggingSession(_:willBeginAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "draggingSession(_:willBeginAt:)")
    )]
    fn dragging_session_will_begin_at(
        &self,
        main: MainThread,
        session: NsDraggingSession,
        screen_point: CgPoint,
    ) {
        let _ = (session, screen_point);
        main.never()
    }

    /// `AppKit.NSDraggingSource.ignoreModifierKeys(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "ignoreModifierKeys(for:)")
    )]
    fn ignore_modifier_keys(&self, main: MainThread, session: NsDraggingSession) -> bool {
        let _ = session;
        main.never()
    }
}

/// `any AppKit.NSDrawerDelegate`.
#[cfg_attr(rydshift, rydshift_tool::apple(protocol = "AppKit.NSDrawerDelegate"))]
pub struct AnyNsDrawerDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsDrawerDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsDrawerDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsDrawerDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsDrawerDelegate {
    /// An object that conforms to `AppKit.NSDrawerDelegate` by `value`'s impl of `NsDrawerDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsDrawerDelegate>(main: MainThread, value: T) -> AnyNsDrawerDelegate {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSDrawerDelegate`, which a type conforms to through an adapter: `AnyNsDrawerDelegate::new`.
#[cfg_attr(rydshift, rydshift_tool::apple(adapter = "AppKit.NSDrawerDelegate"))]
pub trait NsDrawerDelegate: Sized + 'static {}

/// `AppKit.NSDrawer.State`.
#[cfg_attr(rydshift, rydshift_tool::apple(raw = "AppKit.NSDrawer.State"))]
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct NsDrawerState(pub usize);
