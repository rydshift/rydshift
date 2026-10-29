// UIKit, the interface of iOS and Mac Catalyst.
//
// Written by `tooling/apple/` from the symbol graphs of Xcode build 17F42's SDKs:
// `pixi run generate:apple` writes it again; never edit it.

impl UiTableViewController {
    /// `UIKit.UITableViewController.tableView(_:heightForRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:heightForRowAt:)")
    )]
    pub fn table_view_height_for_row_at(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) -> f64 {
        let _ = (table_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:heightForHeaderInSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:heightForHeaderInSection:)")
    )]
    pub fn table_view_height_for_header_in_section(
        &self,
        table_view: &UiTableView,
        section: isize,
    ) -> f64 {
        let _ = (table_view, section);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:heightForFooterInSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:heightForFooterInSection:)")
    )]
    pub fn table_view_height_for_footer_in_section(
        &self,
        table_view: &UiTableView,
        section: isize,
    ) -> f64 {
        let _ = (table_view, section);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:estimatedHeightForRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:estimatedHeightForRowAt:)")
    )]
    pub fn table_view_estimated_height_for_row_at(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) -> f64 {
        let _ = (table_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:estimatedHeightForHeaderInSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:estimatedHeightForHeaderInSection:)")
    )]
    pub fn table_view_estimated_height_for_header_in_section(
        &self,
        table_view: &UiTableView,
        section: isize,
    ) -> f64 {
        let _ = (table_view, section);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:estimatedHeightForFooterInSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:estimatedHeightForFooterInSection:)")
    )]
    pub fn table_view_estimated_height_for_footer_in_section(
        &self,
        table_view: &UiTableView,
        section: isize,
    ) -> f64 {
        let _ = (table_view, section);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:viewForHeaderInSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:viewForHeaderInSection:)")
    )]
    pub fn table_view_view_for_header_in_section(
        &self,
        table_view: &UiTableView,
        section: isize,
    ) -> Option<UiView> {
        let _ = (table_view, section);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:viewForFooterInSection:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:viewForFooterInSection:)")
    )]
    pub fn table_view_view_for_footer_in_section(
        &self,
        table_view: &UiTableView,
        section: isize,
    ) -> Option<UiView> {
        let _ = (table_view, section);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:accessoryButtonTappedForRowWith:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:accessoryButtonTappedForRowWith:)")
    )]
    pub fn table_view_accessory_button_tapped_for_row_with(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) {
        let _ = (table_view, index_path);
        match self.absent {}
    }

    /// `UIKit.UITableViewController.tableView(_:shouldHighlightRowAt:)`.
    #[cfg_attr(
        rydshift,
        rydshift_tool::apple(method = "tableView(_:shouldHighlightRowAt:)")
    )]
    pub fn table_view_should_highlight_row_at(
        &self,
        table_view: &UiTableView,
        index_path: &IndexPath,
    ) -> bool {
        let _ = (table_view, index_path);
        match self.absent {}
    }
}
