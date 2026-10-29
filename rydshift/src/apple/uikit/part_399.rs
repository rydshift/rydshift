// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTableViewController {
    /// `UIKit.UITableViewController.scrollViewShouldScrollToTop(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollViewShouldScrollToTop(_:)")
    )]
    pub fn scroll_view_should_scroll_to_top(&self, scroll_view: &UiScrollView) -> bool {
        let _ = scroll_view;
        match self.absent {}
    }

    /// `UIKit.UITableViewController.scrollViewDidScrollToTop(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollViewDidScrollToTop(_:)")
    )]
    pub fn scroll_view_did_scroll_to_top(&self, scroll_view: &UiScrollView) {
        let _ = scroll_view;
        match self.absent {}
    }

    /// `UIKit.UITableViewController.scrollViewDidChangeAdjustedContentInset(_:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "scrollViewDidChangeAdjustedContentInset(_:)")
    )]
    pub fn scroll_view_did_change_adjusted_content_inset(&self, scroll_view: &UiScrollView) {
        let _ = scroll_view;
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:numberOfRowsInSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:numberOfRowsInSection:)")
    )]
    pub fn table_view_number_of_rows_in_section(
        &self,
        table_view: &UiTableView,
        section: isize,
    ) -> isize {
        let _ = (table_view, section);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:cellForRowAt:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tableView(_:cellForRowAt:)"))]
    pub fn table_view_cell_for_row_at(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) -> UiTableViewCell {
        let _ = (table_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.numberOfSections(in:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "numberOfSections(in:)"))]
    pub fn number_of_sections(&self, table_view: &UiTableView) -> isize {
        let _ = table_view;
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:titleForHeaderInSection:)`.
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

    /// `UIKit.UITableViewController.tableView(_:titleForFooterInSection:)`.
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

    /// `UIKit.UITableViewController.tableView(_:canEditRowAt:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tableView(_:canEditRowAt:)"))]
    pub fn table_view_can_edit_row_at(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) -> bool {
        let _ = (table_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:canMoveRowAt:)`.
    #[cfg_attr(rydshift, rydshift_tool::apple(method = "tableView(_:canMoveRowAt:)"))]
    pub fn table_view_can_move_row_at(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) -> bool {
        let _ = (table_view, index_path);
        match self.absent {}
    }
}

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
