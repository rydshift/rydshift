// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTableViewDiffableDataSourceReference {
    /// `UIKit.UITableViewDiffableDataSourceReference.numberOfSections(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "numberOfSections(in:)"))]
    pub fn number_of_sections(&self, table_view: &UiTableView) -> isize {
        let _ = table_view;
        match self.absent {}
    }

    /// `UIKit.UITableViewDiffableDataSourceReference.tableView(_:titleForHeaderInSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:titleForHeaderInSection:)")
    )]
    pub fn table_view_title_for_header_in_section(
        &self,
        table_view: &UiTableView,
        section: isize,
    ) -> Option<String> {
        let _ = (table_view, section);
        match self.absent {}
    }

    /// `UIKit.UITableViewDiffableDataSourceReference.tableView(_:titleForFooterInSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:titleForFooterInSection:)")
    )]
    pub fn table_view_title_for_footer_in_section(
        &self,
        table_view: &UiTableView,
        section: isize,
    ) -> Option<String> {
        let _ = (table_view, section);
        match self.absent {}
    }

    /// `UIKit.UITableViewDiffableDataSourceReference.tableView(_:canEditRowAt:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tableView(_:canEditRowAt:)"))]
    pub fn table_view_can_edit_row_at(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) -> bool {
        let _ = (table_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewDiffableDataSourceReference.tableView(_:canMoveRowAt:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tableView(_:canMoveRowAt:)"))]
    pub fn table_view_can_move_row_at(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) -> bool {
        let _ = (table_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewDiffableDataSourceReference.sectionIndexTitles(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sectionIndexTitles(for:)"))]
    pub fn section_index_titles(&self, table_view: &UiTableView) -> Option<Vec<String>> {
        let _ = table_view;
        match self.absent {}
    }

    /// `UIKit.UITableViewDiffableDataSourceReference.tableView(_:sectionForSectionIndexTitle:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:sectionForSectionIndexTitle:at:)")
    )]
    pub fn table_view_section_for_section_index_title_at(
        &self,
        table_view: &UiTableView,
        title: &str,
        index: isize,
    ) -> isize {
        let _ = (table_view, title, index);
        match self.absent {}
    }

    /// `UIKit.UITableViewDiffableDataSourceReference.tableView(_:commit:forRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:commit:forRowAt:)")
    )]
    pub fn table_view_commit_for_row_at(
        &self,
        table_view: &UiTableView,
        editing_style: UiTableViewCellEditingStyle,
        index_path: &IndexPath,
    ) {
        let _ = (table_view, editing_style, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewDiffableDataSourceReference.tableView(_:moveRowAt:to:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tableView(_:moveRowAt:to:)"))]
    pub fn table_view_move_row_at_to(
        &self,
        table_view: &UiTableView,
        source_index_path: &IndexPath,
        destination_index_path: &IndexPath,
    ) {
        let _ = (table_view, source_index_path, destination_index_path);
        match self.absent {}
    }
}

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
    optional_requirement!("tableView(_:dragPreviewParametersForRowAt:)" fn table_view_drag_preview_parameters_for_row_at(&self, main: MainThread, table_view: UiTableView, index_path: IndexPath) -> Option<UiDragPreviewParameters>);
    optional_requirement!("tableView(_:dragSessionAllowsMoveOperation:)" fn table_view_drag_session_allows_move_operation(&self, main: MainThread, table_view: UiTableView, session: AnyUiDragSession) -> bool);
    optional_requirement!("tableView(_:dragSessionDidEnd:)" fn table_view_drag_session_did_end(&self, main: MainThread, table_view: UiTableView, session: AnyUiDragSession));
    optional_requirement!("tableView(_:dragSessionIsRestrictedToDraggingApplication:)" fn table_view_drag_session_is_restricted_to_dragging_application(&self, main: MainThread, table_view: UiTableView, session: AnyUiDragSession) -> bool);
    optional_requirement!("tableView(_:dragSessionWillBegin:)" fn table_view_drag_session_will_begin(&self, main: MainThread, table_view: UiTableView, session: AnyUiDragSession));
    optional_requirement!("tableView(_:itemsForAddingTo:at:point:)" fn table_view_items_for_adding_to_at_point(&self, main: MainThread, table_view: UiTableView, session: AnyUiDragSession, index_path: IndexPath, point: CgPoint) -> Vec<UiDragItem>);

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
