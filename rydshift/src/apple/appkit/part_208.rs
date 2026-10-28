// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsOutlineView {
    /// Sets `AppKit.NSOutlineView.autoresizesOutlineColumn`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "autoresizesOutlineColumn", set)
    )]
    pub fn set_autoresizes_outline_column(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSOutlineView.frameOfOutlineCell(atRow:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "frameOfOutlineCell(atRow:)"))]
    pub fn frame_of_outline_cell(&self, row: isize) -> CgRect {
        let _ = row;
        match self.absent {}
    }

    /// `AppKit.NSOutlineView.setDropItem(_:dropChildIndex:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "setDropItem(_:dropChildIndex:)")
    )]
    pub fn set_drop_item(&self, item: Option<&NsObject>, index: isize) {
        let _ = (item, index);
        match self.absent {}
    }

    /// `AppKit.NSOutlineView.shouldCollapseAutoExpandedItems(forDeposited:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "shouldCollapseAutoExpandedItems(forDeposited:)")
    )]
    pub fn should_collapse_auto_expanded_items(&self, deposited: bool) -> bool {
        let _ = deposited;
        match self.absent {}
    }

    /// `AppKit.NSOutlineView.autosaveExpandedItems`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "autosaveExpandedItems"))]
    pub fn autosave_expanded_items(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSOutlineView.autosaveExpandedItems`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "autosaveExpandedItems", set)
    )]
    pub fn set_autosave_expanded_items(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSOutlineView.insertItems(at:inParent:withAnimation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insertItems(at:inParent:withAnimation:)")
    )]
    pub fn insert_items(
        &self,
        indexes: &IndexSet,
        parent: Option<&NsObject>,
        animation_options: &NsTableViewAnimationOptions,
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
        animation_options: &NsTableViewAnimationOptions,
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
}

impl NsOutlineView {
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
}

impl NsOutlineView {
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
