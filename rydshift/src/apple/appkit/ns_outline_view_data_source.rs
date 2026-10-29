// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `AppKit.NSOutlineViewDataSource`, which a type conforms to through an adapter: `AnyNsOutlineViewDataSource::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSOutlineViewDataSource")
)]
pub trait NsOutlineViewDataSource: Sized + 'static {
    /// `AppKit.NSOutlineViewDataSource.outlineView(_:draggingSession:endedAt:operation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "outlineView(_:draggingSession:endedAt:operation:)")
    )]
    fn outline_view_dragging_session_ended_at_operation(
        &self,
        main: MainThread,
        outline_view: NsOutlineView,
        session: NsDraggingSession,
        screen_point: CgPoint,
        operation: NsDragOperation,
    ) {
        let _ = (outline_view, session, screen_point, operation);
        main.never()
    }

    /// `AppKit.NSOutlineViewDataSource.outlineView(_:sortDescriptorsDidChange:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "outlineView(_:sortDescriptorsDidChange:)")
    )]
    fn outline_view_sort_descriptors_did_change(
        &self,
        main: MainThread,
        outline_view: NsOutlineView,
        old_descriptors: Vec<NsSortDescriptor>,
    ) {
        let _ = (outline_view, old_descriptors);
        main.never()
    }

    /// `AppKit.NSOutlineViewDataSource.outlineView(_:updateDraggingItemsForDrag:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "outlineView(_:updateDraggingItemsForDrag:)")
    )]
    fn outline_view_update_dragging_items_for_drag(
        &self,
        main: MainThread,
        outline_view: NsOutlineView,
        dragging_info: AnyNsDraggingInfo,
    ) {
        let _ = (outline_view, dragging_info);
        main.never()
    }
}

/// `any AppKit.NSOutlineViewDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSOutlineViewDelegate")
)]
pub struct AnyNsOutlineViewDelegate {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsOutlineViewDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsOutlineViewDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsOutlineViewDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsOutlineViewDelegate {
    /// An object that conforms to `AppKit.NSOutlineViewDelegate` by `value`'s impl of `NsOutlineViewDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsOutlineViewDelegate>(main: MainThread, value: T) -> AnyNsOutlineViewDelegate {
        let _ = value;
        main.never()
    }
}
