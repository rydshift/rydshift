// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsOutlineView {
    /// `AppKit.NSOutlineView.insertItems(at:inParent:withAnimation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insertItems(at:inParent:withAnimation:)")
    )]
    pub fn insert_items(
        &self,
        indexes: &IndexSet,
        parent: Option<&NsObject>,
        animation_options: NsTableViewAnimationOptions,
    ) {
        let _ = (indexes, parent, animation_options);
        match self.absent {}
    }

    /// `AppKit.NSOutlineView.removeItems(at:inParent:withAnimation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeItems(at:inParent:withAnimation:)")
    )]
    pub fn remove_items(
        &self,
        indexes: &IndexSet,
        parent: Option<&NsObject>,
        animation_options: NsTableViewAnimationOptions,
    ) {
        let _ = (indexes, parent, animation_options);
        match self.absent {}
    }

    /// `AppKit.NSOutlineView.moveItem(at:inParent:to:inParent:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "moveItem(at:inParent:to:inParent:)")
    )]
    pub fn move_item(
        &self,
        from_index: isize,
        old_parent: Option<&NsObject>,
        to_index: isize,
        new_parent: Option<&NsObject>,
    ) {
        let _ = (from_index, old_parent, to_index, new_parent);
        match self.absent {}
    }

    /// `AppKit.NSOutlineView.userInterfaceLayoutDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "userInterfaceLayoutDirection")
    )]
    pub fn user_interface_layout_direction(&self) -> NsUserInterfaceLayoutDirection {
        match self.absent {}
    }

    /// Sets `AppKit.NSOutlineView.userInterfaceLayoutDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "userInterfaceLayoutDirection", set)
    )]
    pub fn set_user_interface_layout_direction(&self, value: NsUserInterfaceLayoutDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSOutlineView.stronglyReferencesItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "stronglyReferencesItems"))]
    pub fn strongly_references_items(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSOutlineView.stronglyReferencesItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "stronglyReferencesItems", set)
    )]
    pub fn set_strongly_references_items(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSOutlineView.disclosureButtonIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "disclosureButtonIdentifier")
    )]
    pub fn disclosure_button_identifier(main: MainThread) -> NsUserInterfaceItemIdentifier {
        main.never()
    }

    /// `AppKit.NSOutlineView.showHideButtonIdentifier`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "showHideButtonIdentifier")
    )]
    pub fn show_hide_button_identifier(main: MainThread) -> NsUserInterfaceItemIdentifier {
        main.never()
    }

    /// `AppKit.NSOutlineView.selectionDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "selectionDidChangeNotification")
    )]
    pub fn selection_did_change_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }
}

impl NsOutlineView {
    /// `AppKit.NSOutlineView.columnDidMoveNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "columnDidMoveNotification")
    )]
    pub fn column_did_move_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSOutlineView.columnDidResizeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "columnDidResizeNotification")
    )]
    pub fn column_did_resize_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSOutlineView.selectionIsChangingNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "selectionIsChangingNotification")
    )]
    pub fn selection_is_changing_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSOutlineView.itemWillExpandNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "itemWillExpandNotification")
    )]
    pub fn item_will_expand_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSOutlineView.itemDidExpandNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "itemDidExpandNotification")
    )]
    pub fn item_did_expand_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSOutlineView.itemWillCollapseNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "itemWillCollapseNotification")
    )]
    pub fn item_will_collapse_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSOutlineView.itemDidCollapseNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "itemDidCollapseNotification")
    )]
    pub fn item_did_collapse_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSOutlineView.init(frame:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(frame:)"))]
    pub fn with_frame(main: MainThread, frame_rect: CgRect) -> NsOutlineView {
        let _ = frame_rect;
        main.never()
    }

    /// `AppKit.NSOutlineView.init(coder:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init(coder:)"))]
    pub fn with_coder(main: MainThread, coder: &NsCoder) -> Option<NsOutlineView> {
        let _ = coder;
        main.never()
    }

    /// `AppKit.NSOutlineView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsOutlineView {
        main.never()
    }
}

/// `any AppKit.NSOutlineViewDataSource`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "AppKit.NSOutlineViewDataSource")
)]
pub struct AnyNsOutlineViewDataSource {
    pub(crate) absent: Absent,
}

impl Clone for AnyNsOutlineViewDataSource {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}

impl AnyNsOutlineViewDataSource {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyNsOutlineViewDataSource) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyNsOutlineViewDataSource {
    /// An object that conforms to `AppKit.NSOutlineViewDataSource` by `value`'s impl of `NsOutlineViewDataSource`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: NsOutlineViewDataSource>(
        main: MainThread,
        value: T,
    ) -> AnyNsOutlineViewDataSource {
        let _ = value;
        main.never()
    }
}

/// `AppKit.NSOutlineViewDataSource`, which a type conforms to through an adapter: `AnyNsOutlineViewDataSource::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "AppKit.NSOutlineViewDataSource")
)]
pub trait NsOutlineViewDataSource: Sized + 'static {
    optional_requirement!("outlineView(_:draggingSession:endedAt:operation:)" fn outline_view_dragging_session_ended_at_operation(&self, main: MainThread, outline_view: NsOutlineView, session: NsDraggingSession, screen_point: CgPoint, operation: NsDragOperation));
    optional_requirement!("outlineView(_:sortDescriptorsDidChange:)" fn outline_view_sort_descriptors_did_change(&self, main: MainThread, outline_view: NsOutlineView, old_descriptors: Vec<NsSortDescriptor>));
    optional_requirement!("outlineView(_:updateDraggingItemsForDrag:)" fn outline_view_update_dragging_items_for_drag(&self, main: MainThread, outline_view: NsOutlineView, dragging_info: AnyNsDraggingInfo));
}
