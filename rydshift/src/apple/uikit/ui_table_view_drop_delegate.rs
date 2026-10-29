// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UITableViewDropDelegate`, which a type conforms to through an adapter: `AnyUiTableViewDropDelegate::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UITableViewDropDelegate")
)]
pub trait UiTableViewDropDelegate: Sized + 'static {
    /// `UIKit.UITableViewDropDelegate.tableView(_:canHandle:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:canHandle:)")
    )]
    fn table_view_can_handle(
        &self,
        main: MainThread,
        table_view: UiTableView,
        session: AnyUiDropSession,
    ) -> bool {
        let _ = (table_view, session);
        main.never()
    }

    /// `UIKit.UITableViewDropDelegate.tableView(_:dropPreviewParametersForRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:dropPreviewParametersForRowAt:)")
    )]
    fn table_view_drop_preview_parameters_for_row_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        index_path: IndexPath,
    ) -> Option<UiDragPreviewParameters> {
        let _ = (table_view, index_path);
        main.never()
    }

    /// `UIKit.UITableViewDropDelegate.tableView(_:dropSessionDidEnd:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:dropSessionDidEnd:)")
    )]
    fn table_view_drop_session_did_end(
        &self,
        main: MainThread,
        table_view: UiTableView,
        session: AnyUiDropSession,
    ) {
        let _ = (table_view, session);
        main.never()
    }

    /// `UIKit.UITableViewDropDelegate.tableView(_:dropSessionDidEnter:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:dropSessionDidEnter:)")
    )]
    fn table_view_drop_session_did_enter(
        &self,
        main: MainThread,
        table_view: UiTableView,
        session: AnyUiDropSession,
    ) {
        let _ = (table_view, session);
        main.never()
    }

    /// `UIKit.UITableViewDropDelegate.tableView(_:dropSessionDidExit:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:dropSessionDidExit:)")
    )]
    fn table_view_drop_session_did_exit(
        &self,
        main: MainThread,
        table_view: UiTableView,
        session: AnyUiDropSession,
    ) {
        let _ = (table_view, session);
        main.never()
    }

    /// `UIKit.UITableViewDropDelegate.tableView(_:dropSessionDidUpdate:withDestinationIndexPath:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(
            requirement = "tableView(_:dropSessionDidUpdate:withDestinationIndexPath:)"
        )
    )]
    fn table_view_drop_session_did_update_with_destination_index_path(
        &self,
        main: MainThread,
        table_view: UiTableView,
        session: AnyUiDropSession,
        destination_index_path: Option<IndexPath>,
    ) -> UiTableViewDropProposal {
        let _ = (table_view, session, destination_index_path);
        main.never()
    }

    /// `UIKit.UITableViewDropDelegate.tableView(_:performDropWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:performDropWith:)")
    )]
    fn table_view_perform_drop_with(
        &self,
        main: MainThread,
        table_view: UiTableView,
        coordinator: AnyUiTableViewDropCoordinator,
    );
}

/// `any UIKit.UITableViewDropItem`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITableViewDropItem", main_actor)
)]
pub struct AnyUiTableViewDropItem {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTableViewDropItem {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTableViewDropItem {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTableViewDropItem) -> bool {
        let _ = other;
        match self.absent {}
    }
}

/// `UIKit.UITableViewDropPlaceholder`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(class = "UIKit.UITableViewDropPlaceholder", main_actor)
)]
pub struct UiTableViewDropPlaceholder {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for UiTableViewDropPlaceholder {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl UiTableViewDropPlaceholder {
    /// The value as a `UIKit.UITableViewPlaceholder`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ui_table_view_placeholder(&self) -> UiTableViewPlaceholder {
        match self.absent {}
    }

    /// The value as a `ObjectiveC.NSObject`, a class it descends from.
    #[cfg_attr(rydshift, rydshift_tool::apple(upcast))]
    pub fn as_ns_object(&self) -> NsObject {
        match self.absent {}
    }

    /// The value, where `object` is a `UIKit.UITableViewDropPlaceholder`.
    #[cfg_attr(rydshift, rydshift_tool::apple(downcast))]
    pub fn downcast(object: &NsObject) -> Option<UiTableViewDropPlaceholder> {
        let _ = object;
        None
    }

    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &UiTableViewDropPlaceholder) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl UiTableViewDropPlaceholder {
    /// `UIKit.UITableViewDropPlaceholder.init(insertionIndexPath:reuseIdentifier:rowHeight:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(init = "init(insertionIndexPath:reuseIdentifier:rowHeight:)")
    )]
    pub fn with_insertion_index_path_reuse_identifier_row_height(
        main: MainThread,
        insertion_index_path: &IndexPath,
        reuse_identifier: &str,
        row_height: f64,
    ) -> UiTableViewDropPlaceholder {
        let _ = (insertion_index_path, reuse_identifier, row_height);
        main.never()
    }

    /// `UIKit.UITableViewDropPlaceholder.init()`.
    #[cfg_attr(rydshift, rydshift_tool::apple(init = "init()"))]
    pub fn new(main: MainThread) -> UiTableViewDropPlaceholder {
        main.never()
    }
}

/// `any UIKit.UITableViewDropPlaceholderContext`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITableViewDropPlaceholderContext", main_actor)
)]
pub struct AnyUiTableViewDropPlaceholderContext {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTableViewDropPlaceholderContext {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTableViewDropPlaceholderContext {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTableViewDropPlaceholderContext) -> bool {
        let _ = other;
        match self.absent {}
    }
}
