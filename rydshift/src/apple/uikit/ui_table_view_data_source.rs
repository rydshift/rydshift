// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

/// `UIKit.UITableViewDataSource`, which a type conforms to through an adapter: `AnyUiTableViewDataSource::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UITableViewDataSource")
)]
pub trait UiTableViewDataSource: Sized + 'static {
    /// `UIKit.UITableViewDataSource.numberOfSections(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(requirement = "numberOfSections(in:)"))]
    fn number_of_sections(&self, main: MainThread, table_view: UiTableView) -> isize {
        let _ = table_view;
        main.never()
    }

    /// `UIKit.UITableViewDataSource.sectionIndexTitles(for:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "sectionIndexTitles(for:)")
    )]
    fn section_index_titles(
        &self,
        main: MainThread,
        table_view: UiTableView,
    ) -> Option<Vec<String>> {
        let _ = table_view;
        main.never()
    }

    /// `UIKit.UITableViewDataSource.tableView(_:canEditRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:canEditRowAt:)")
    )]
    fn table_view_can_edit_row_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        index_path: IndexPath,
    ) -> bool {
        let _ = (table_view, index_path);
        main.never()
    }

    /// `UIKit.UITableViewDataSource.tableView(_:canMoveRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:canMoveRowAt:)")
    )]
    fn table_view_can_move_row_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        index_path: IndexPath,
    ) -> bool {
        let _ = (table_view, index_path);
        main.never()
    }

    /// `UIKit.UITableViewDataSource.tableView(_:cellForRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:cellForRowAt:)")
    )]
    fn table_view_cell_for_row_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        index_path: IndexPath,
    ) -> UiTableViewCell;

    /// `UIKit.UITableViewDataSource.tableView(_:commit:forRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:commit:forRowAt:)")
    )]
    fn table_view_commit_for_row_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        editing_style: UiTableViewCellEditingStyle,
        index_path: IndexPath,
    ) {
        let _ = (table_view, editing_style, index_path);
        main.never()
    }

    /// `UIKit.UITableViewDataSource.tableView(_:moveRowAt:to:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:moveRowAt:to:)")
    )]
    fn table_view_move_row_at_to(
        &self,
        main: MainThread,
        table_view: UiTableView,
        source_index_path: IndexPath,
        destination_index_path: IndexPath,
    ) {
        let _ = (table_view, source_index_path, destination_index_path);
        main.never()
    }

    /// `UIKit.UITableViewDataSource.tableView(_:numberOfRowsInSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:numberOfRowsInSection:)")
    )]
    fn table_view_number_of_rows_in_section(
        &self,
        main: MainThread,
        table_view: UiTableView,
        section: isize,
    ) -> isize;

    /// `UIKit.UITableViewDataSource.tableView(_:sectionForSectionIndexTitle:at:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:sectionForSectionIndexTitle:at:)")
    )]
    fn table_view_section_for_section_index_title_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        title: String,
        index: isize,
    ) -> isize {
        let _ = (table_view, title, index);
        main.never()
    }

    /// `UIKit.UITableViewDataSource.tableView(_:titleForFooterInSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:titleForFooterInSection:)")
    )]
    fn table_view_title_for_footer_in_section(
        &self,
        main: MainThread,
        table_view: UiTableView,
        section: isize,
    ) -> Option<String> {
        let _ = (table_view, section);
        main.never()
    }

    /// `UIKit.UITableViewDataSource.tableView(_:titleForHeaderInSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:titleForHeaderInSection:)")
    )]
    fn table_view_title_for_header_in_section(
        &self,
        main: MainThread,
        table_view: UiTableView,
        section: isize,
    ) -> Option<String> {
        let _ = (table_view, section);
        main.never()
    }
}

/// `any UIKit.UITableViewDataSourcePrefetching`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(protocol = "UIKit.UITableViewDataSourcePrefetching", main_actor)
)]
pub struct AnyUiTableViewDataSourcePrefetching {
    pub(crate) absent: Absent,
    /// Keeps the value on the main thread, which made it.
    local: PhantomData<*const ()>,
}

impl Clone for AnyUiTableViewDataSourcePrefetching {
    #[cfg_attr(rydshift, rydshift_tool::apple(identity))]
    fn clone(&self) -> Self {
        let _ = self.local;
        match self.absent {}
    }
}

impl AnyUiTableViewDataSourcePrefetching {
    /// Whether `other` is the same object.
    #[cfg_attr(rydshift, rydshift_tool::apple(identical))]
    pub fn identical(&self, other: &AnyUiTableViewDataSourcePrefetching) -> bool {
        let _ = other;
        match self.absent {}
    }
}

impl AnyUiTableViewDataSourcePrefetching {
    /// An object that conforms to `UIKit.UITableViewDataSourcePrefetching` by `value`'s impl of `UiTableViewDataSourcePrefetching`, holding `value` until
    /// the platform and Rust let go of it.
    #[cfg_attr(rydshift, rydshift_tool::apple(adapt))]
    pub fn new<T: UiTableViewDataSourcePrefetching>(
        main: MainThread,
        value: T,
    ) -> AnyUiTableViewDataSourcePrefetching {
        let _ = value;
        main.never()
    }
}

/// `UIKit.UITableViewDataSourcePrefetching`, which a type conforms to through an adapter: `AnyUiTableViewDataSourcePrefetching::new`.
#[cfg_attr(
    rydshift,
    rydshift_tool::apple(adapter = "UIKit.UITableViewDataSourcePrefetching")
)]
pub trait UiTableViewDataSourcePrefetching: Sized + 'static {
    /// `UIKit.UITableViewDataSourcePrefetching.tableView(_:cancelPrefetchingForRowsAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:cancelPrefetchingForRowsAt:)")
    )]
    fn table_view_cancel_prefetching_for_rows_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        index_paths: Vec<IndexPath>,
    ) {
        let _ = (table_view, index_paths);
        main.never()
    }

    /// `UIKit.UITableViewDataSourcePrefetching.tableView(_:prefetchRowsAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(requirement = "tableView(_:prefetchRowsAt:)")
    )]
    fn table_view_prefetch_rows_at(
        &self,
        main: MainThread,
        table_view: UiTableView,
        index_paths: Vec<IndexPath>,
    );
}
