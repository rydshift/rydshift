// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTableViewController {
    /// `UIKit.UITableViewController.sectionIndexTitles(for:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "sectionIndexTitles(for:)"))]
    pub fn section_index_titles(&self, table_view: &UiTableView) -> Option<Vec<String>> {
        let _ = table_view;
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:sectionForSectionIndexTitle:at:)`.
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

    /// `UIKit.UITableViewController.tableView(_:commit:forRowAt:)`.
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

    /// `UIKit.UITableViewController.tableView(_:moveRowAt:to:)`.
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

    /// `UIKit.UITableViewController.tableView(_:willDisplay:forRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:willDisplay:forRowAt:)")
    )]
    pub fn table_view_will_display_for_row_at(
        &self,
        table_view: &UiTableView,
        cell: &UiTableViewCell,
        index_path: &IndexPath,
    ) {
        let _ = (table_view, cell, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:willDisplayHeaderView:forSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:willDisplayHeaderView:forSection:)")
    )]
    pub fn table_view_will_display_header_view_for_section(
        &self,
        table_view: &UiTableView,
        view: &UiView,
        section: isize,
    ) {
        let _ = (table_view, view, section);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:willDisplayFooterView:forSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:willDisplayFooterView:forSection:)")
    )]
    pub fn table_view_will_display_footer_view_for_section(
        &self,
        table_view: &UiTableView,
        view: &UiView,
        section: isize,
    ) {
        let _ = (table_view, view, section);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:didEndDisplaying:forRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:didEndDisplaying:forRowAt:)")
    )]
    pub fn table_view_did_end_displaying_for_row_at(
        &self,
        table_view: &UiTableView,
        cell: &UiTableViewCell,
        index_path: &IndexPath,
    ) {
        let _ = (table_view, cell, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:didEndDisplayingHeaderView:forSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:didEndDisplayingHeaderView:forSection:)")
    )]
    pub fn table_view_did_end_displaying_header_view_for_section(
        &self,
        table_view: &UiTableView,
        view: &UiView,
        section: isize,
    ) {
        let _ = (table_view, view, section);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:didEndDisplayingFooterView:forSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:didEndDisplayingFooterView:forSection:)")
    )]
    pub fn table_view_did_end_displaying_footer_view_for_section(
        &self,
        table_view: &UiTableView,
        view: &UiView,
        section: isize,
    ) {
        let _ = (table_view, view, section);
        match self.absent {}
    }
}
