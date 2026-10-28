// AppKit, the Mac's interface.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl NsTableView {
    /// `AppKit.NSTableView.rowActionsVisible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rowActionsVisible"))]
    pub fn row_actions_visible(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.rowActionsVisible`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "rowActionsVisible", set))]
    pub fn set_row_actions_visible(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableView.beginUpdates()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "beginUpdates()"))]
    pub fn begin_updates(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTableView.endUpdates()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "endUpdates()"))]
    pub fn end_updates(&self) {
        match self.absent {}
    }

    /// `AppKit.NSTableView.insertRows(at:withAnimation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "insertRows(at:withAnimation:)")
    )]
    pub fn insert_rows(&self, indexes: &IndexSet, animation_options: &NsTableViewAnimationOptions) {
        let _ = (indexes, animation_options);
        match self.absent {}
    }

    /// `AppKit.NSTableView.removeRows(at:withAnimation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "removeRows(at:withAnimation:)")
    )]
    pub fn remove_rows(&self, indexes: &IndexSet, animation_options: &NsTableViewAnimationOptions) {
        let _ = (indexes, animation_options);
        match self.absent {}
    }

    /// `AppKit.NSTableView.moveRow(at:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "moveRow(at:to:)"))]
    pub fn move_row(&self, old_index: isize, new_index: isize) {
        let _ = (old_index, new_index);
        match self.absent {}
    }

    /// `AppKit.NSTableView.hideRows(at:withAnimation:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "hideRows(at:withAnimation:)"))]
    pub fn hide_rows(&self, indexes: &IndexSet, row_animation: &NsTableViewAnimationOptions) {
        let _ = (indexes, row_animation);
        match self.absent {}
    }

    /// `AppKit.NSTableView.unhideRows(at:withAnimation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "unhideRows(at:withAnimation:)")
    )]
    pub fn unhide_rows(&self, indexes: &IndexSet, row_animation: &NsTableViewAnimationOptions) {
        let _ = (indexes, row_animation);
        match self.absent {}
    }

    /// `AppKit.NSTableView.hiddenRowIndexes`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "hiddenRowIndexes"))]
    pub fn hidden_row_indexes(&self) -> IndexSet {
        match self.absent {}
    }
}

impl NsTableView {
    /// `AppKit.NSTableView.register(_:forIdentifier:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "register(_:forIdentifier:)"))]
    pub fn register(&self, nib: Option<&NsNib>, identifier: &NsUserInterfaceItemIdentifier) {
        let _ = (nib, identifier);
        match self.absent {}
    }

    /// `AppKit.NSTableView.didAdd(_:forRow:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didAdd(_:forRow:)"))]
    pub fn did_add(&self, row_view: &NsTableRowView, row: isize) {
        let _ = (row_view, row);
        match self.absent {}
    }

    /// `AppKit.NSTableView.didRemove(_:forRow:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "didRemove(_:forRow:)"))]
    pub fn did_remove(&self, row_view: &NsTableRowView, row: isize) {
        let _ = (row_view, row);
        match self.absent {}
    }

    /// `AppKit.NSTableView.usesStaticContents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesStaticContents"))]
    pub fn uses_static_contents(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.usesStaticContents`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesStaticContents", set))]
    pub fn set_uses_static_contents(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableView.userInterfaceLayoutDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "userInterfaceLayoutDirection")
    )]
    pub fn user_interface_layout_direction(&self) -> NsUserInterfaceLayoutDirection {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.userInterfaceLayoutDirection`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "userInterfaceLayoutDirection", set)
    )]
    pub fn set_user_interface_layout_direction(&self, value: NsUserInterfaceLayoutDirection) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableView.usesAutomaticRowHeights`.
    #[cfg_attr(rydshift, rydshift_tool::apple(property = "usesAutomaticRowHeights"))]
    pub fn uses_automatic_row_heights(&self) -> bool {
        match self.absent {}
    }

    /// Sets `AppKit.NSTableView.usesAutomaticRowHeights`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(property = "usesAutomaticRowHeights", set)
    )]
    pub fn set_uses_automatic_row_heights(&self, value: bool) {
        let _ = value;
        match self.absent {}
    }

    /// `AppKit.NSTableView.selectionDidChangeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "selectionDidChangeNotification")
    )]
    pub fn selection_did_change_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }
}

impl NsTableView {
    /// `AppKit.NSTableView.columnDidMoveNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "columnDidMoveNotification")
    )]
    pub fn column_did_move_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSTableView.columnDidResizeNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "columnDidResizeNotification")
    )]
    pub fn column_did_resize_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSTableView.selectionIsChangingNotification`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(static_property = "selectionIsChangingNotification")
    )]
    pub fn selection_is_changing_notification(main: MainThread) -> NsNotificationName {
        main.never()
    }

    /// `AppKit.NSTableView.rowViewIdentifier`.
    #[cfg_attr(rydshift, rydshift_tool::apple(static_property = "rowViewIdentifier"))]
    pub fn row_view_identifier(main: MainThread) -> NsUserInterfaceItemIdentifier {
        main.never()
    }

    /// `AppKit.NSTableView.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> NsTableView {
        main.never()
    }
}

/// `AppKit.NSTableView.AnimationOptions`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(structure = "AppKit.NSTableView.AnimationOptions")
)]
pub struct NsTableViewAnimationOptions {
    pub(crate) absent: Absent,
}

impl Clone for NsTableViewAnimationOptions {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        match self.absent {}
    }
}
