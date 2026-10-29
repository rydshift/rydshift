// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `any UIKit.UITableViewDragDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITableViewDragDelegate", main_actor)
)]
pub struct AnyUiTableViewDragDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTableViewDragDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTableViewDragDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTableViewDragDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiTableViewDragDelegate {
    /// An object that conforms to `UIKit.UITableViewDragDelegate` by `value`'s impl of `UiTableViewDragDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiTableViewDragDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiTableViewDragDelegate {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UITableViewDragDelegate`, which a type conforms to through an adapter: `AnyUiTableViewDragDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UITableViewDragDelegate")
)]
pub trait UiTableViewDragDelegate: Sized + 'static {
    /// `UIKit.UITableViewDragDelegate.tableView(_:dragPreviewParametersForRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:dragPreviewParametersForRowAt:)")
    )]
    fn table_view_drag_preview_parameters_for_row_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        index_path: IndexPath,
    ) -> Option<UiDragPreviewParameters> {
        let _ = (table_view, index_path);
        main.never()
    }

    /// `UIKit.UITableViewDragDelegate.tableView(_:dragSessionAllowsMoveOperation:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:dragSessionAllowsMoveOperation:)")
    )]
    fn table_view_drag_session_allows_move_operation(
        &self,
        main: MainThread,
        table_view: UiTableView,
        session: AnyUiDragSession,
    ) -> bool {
        let _ = (table_view, session);
        main.never()
    }

    /// `UIKit.UITableViewDragDelegate.tableView(_:dragSessionDidEnd:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:dragSessionDidEnd:)")
    )]
    fn table_view_drag_session_did_end(
        &self,
        main: MainThread,
        table_view: UiTableView,
        session: AnyUiDragSession,
    ) {
        let _ = (table_view, session);
        main.never()
    }

    /// `UIKit.UITableViewDragDelegate.tableView(_:dragSessionIsRestrictedToDraggingApplication:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "tableView(_:dragSessionIsRestrictedToDraggingApplication:)"
        )
    )]
    fn table_view_drag_session_is_restricted_to_dragging_application(
        &self,
        main: MainThread,
        table_view: UiTableView,
        session: AnyUiDragSession,
    ) -> bool {
        let _ = (table_view, session);
        main.never()
    }

    /// `UIKit.UITableViewDragDelegate.tableView(_:dragSessionWillBegin:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:dragSessionWillBegin:)")
    )]
    fn table_view_drag_session_will_begin(
        &self,
        main: MainThread,
        table_view: UiTableView,
        session: AnyUiDragSession,
    ) {
        let _ = (table_view, session);
        main.never()
    }

    /// `UIKit.UITableViewDragDelegate.tableView(_:itemsForAddingTo:at:point:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:itemsForAddingTo:at:point:)")
    )]
    fn table_view_items_for_adding_to_at_point(
        &self,
        main: MainThread,
        table_view: UiTableView,
        session: AnyUiDragSession,
        index_path: IndexPath,
        point: CgPoint,
    ) -> Vec<UiDragItem> {
        let _ = (table_view, session, index_path, point);
        main.never()
    }

    /// `UIKit.UITableViewDragDelegate.tableView(_:itemsForBeginning:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:itemsForBeginning:at:)")
    )]
    fn table_view_items_for_beginning_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        session: AnyUiDragSession,
        index_path: IndexPath,
    ) -> Vec<UiDragItem>;
}

/// `any UIKit.UITableViewDropCoordinator`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITableViewDropCoordinator", main_actor)
)]
pub struct AnyUiTableViewDropCoordinator {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTableViewDropCoordinator {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTableViewDropCoordinator {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTableViewDropCoordinator) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `any UIKit.UITableViewDropDelegate`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITableViewDropDelegate", main_actor)
)]
pub struct AnyUiTableViewDropDelegate {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTableViewDropDelegate {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTableViewDropDelegate {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTableViewDropDelegate) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiTableViewDropDelegate {
    /// An object that conforms to `UIKit.UITableViewDropDelegate` by `value`'s impl of `UiTableViewDropDelegate`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiTableViewDropDelegate>(
        main: MainThread,
        value: T,
    ) -> AnyUiTableViewDropDelegate {
        let _ = value;
        main.never()
    }
}
